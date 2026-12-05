use crate::engine::{format_bytes, to_wide_null};
use crate::models::{LiveTelemetrySnapshot, VolumeInfo};
use crate::system::platform::get_active_power_scheme;
use std::time::Instant;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIAdapter3, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::{IfOperStatusUp, MediaConnectStateConnected};
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW};
use windows::Win32::System::Power::{
    CallNtPowerInformation, GetSystemPowerStatus, ProcessorInformation, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::GetSystemTimes;

const DRIVE_FIXED: u32 = 3;
const IF_TYPE_LOOPBACK: u32 = 24;
const IF_TYPE_TUNNEL: u32 = 131;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPowerInformation {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

/// Zero-overhead Win32 kernel telemetry sampler (500ms cadence).
/// Uses `GetSystemTimes` delta for exact Task-Manager CPU %, `CallNtPowerInformation` for real-time MHz,
/// `IDXGIAdapter3::QueryVideoMemoryInfo` for live VRAM usage, and `GetIfTable2` delta for RX/TX throughput.
pub struct RealtimeSensorEngine {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    prev_rx_bytes: u64,
    prev_tx_bytes: u64,
    prev_net_instant: Option<Instant>,
    tick_counter: u64,
    cached_power_scheme: String,
    cached_volumes: Vec<(String, u64, u64, f32)>,
    logical_cpus: usize,
    dxgi_factory: Option<IDXGIFactory1>,
}

impl RealtimeSensorEngine {
    pub fn new() -> Self {
        let logical_cpus = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8)
            .max(1);
        let dxgi_factory = unsafe { CreateDXGIFactory1().ok() };
        let (idle, kernel, user) = read_system_times();
        let (rx, tx) = read_physical_net_octets();

        let cached_power_scheme = get_active_power_scheme()
            .map(|(_, name)| name)
            .unwrap_or_else(|| "Balanced".to_string());

        Self {
            prev_idle: idle,
            prev_kernel: kernel,
            prev_user: user,
            prev_rx_bytes: rx,
            prev_tx_bytes: tx,
            prev_net_instant: Some(Instant::now()),
            tick_counter: 0,
            cached_power_scheme,
            cached_volumes: sample_volume_space(),
            logical_cpus,
            dxgi_factory,
        }
    }

    pub fn sample(&mut self, fallback_cpu_pct: f32, per_core_pct: Vec<f32>) -> LiveTelemetrySnapshot {
        self.tick_counter = self.tick_counter.wrapping_add(1);

        // 1. Exact Kernel + User CPU % via GetSystemTimes delta
        let (idle, kernel, user) = read_system_times();
        let idle_delta = idle.saturating_sub(self.prev_idle);
        let kernel_delta = kernel.saturating_sub(self.prev_kernel);
        let user_delta = user.saturating_sub(self.prev_user);
        self.prev_idle = idle;
        self.prev_kernel = kernel;
        self.prev_user = user;

        let total_sys = kernel_delta.saturating_add(user_delta);
        let cpu_pct = if total_sys > 0 {
            let busy = total_sys.saturating_sub(idle_delta);
            ((busy as f64 / total_sys as f64) * 100.0).clamp(0.0, 100.0) as f32
        } else {
            fallback_cpu_pct.clamp(0.0, 100.0)
        };

        // 2. Live CPU Clock Frequency (MHz) across cores via CallNtPowerInformation
        let (cpu_freq_mhz, cpu_max_mhz) = read_cpu_frequencies(self.logical_cpus);

        // 3. Live Process, Thread & Handle Counts via GetPerformanceInfo
        let (process_count, thread_count, handle_count) = read_perf_counts();

        // 4. Live Dedicated GPU VRAM Usage & Budget via IDXGIAdapter3::QueryVideoMemoryInfo
        let (gpu_vram_used_bytes, gpu_vram_budget_bytes) =
            read_live_vram(self.dxgi_factory.as_ref());

        // 5. Live Network Download / Upload Throughput via GetIfTable2 octet deltas
        let now = Instant::now();
        let (rx_now, tx_now) = read_physical_net_octets();
        let (mut net_down_bps, mut net_up_bps) = (0u64, 0u64);
        if let Some(prev_t) = self.prev_net_instant {
            let dt = now.duration_since(prev_t).as_secs_f64();
            if dt > 0.05 && rx_now >= self.prev_rx_bytes && tx_now >= self.prev_tx_bytes {
                net_down_bps = ((rx_now - self.prev_rx_bytes) as f64 / dt) as u64;
                net_up_bps = ((tx_now - self.prev_tx_bytes) as f64 / dt) as u64;
            }
        }
        self.prev_rx_bytes = rx_now;
        self.prev_tx_bytes = tx_now;
        self.prev_net_instant = Some(now);

        // 6. Live Uptime + Battery Status
        let uptime_secs = unsafe { GetTickCount64() / 1000 };
        let (battery_pct, ac_online) = read_battery_live();

        // 7. Refresh Power Scheme & Drive Free Space every ~4 ticks (2 seconds)
        if self.tick_counter % 4 == 0 {
            if let Some((_, scheme)) = get_active_power_scheme() {
                self.cached_power_scheme = scheme;
            }
            self.cached_volumes = sample_volume_space();
        }

        LiveTelemetrySnapshot {
            cpu_pct,
            per_core_pct,
            cpu_freq_mhz,
            cpu_max_mhz,
            process_count,
            thread_count,
            handle_count,
            gpu_vram_used_bytes,
            gpu_vram_budget_bytes,
            net_down_bps,
            net_up_bps,
            net_total_rx_bytes: rx_now,
            net_total_tx_bytes: tx_now,
            uptime_secs,
            battery_pct,
            ac_online,
            active_power_scheme: self.cached_power_scheme.clone(),
            volume_space: self.cached_volumes.clone(),
        }
    }
}

pub fn apply_volume_space_updates(volumes: &mut [VolumeInfo], updates: &[(String, u64, u64, f32)]) {
    for vol in volumes.iter_mut() {
        if let Some((_, free_b, total_b, used_pct)) =
            updates.iter().find(|(m, _, _, _)| m.eq_ignore_ascii_case(&vol.mount))
        {
            vol.free_bytes = *free_b;
            vol.total_bytes = *total_b;
            vol.used_bytes = total_b.saturating_sub(*free_b);
            vol.used_pct = *used_pct;
        }
    }
}

pub fn format_rate_bps(bytes_per_sec: u64) -> String {
    if bytes_per_sec < 1024 {
        format!("{bytes_per_sec} B/s")
    } else {
        format!("{}/s", format_bytes(bytes_per_sec))
    }
}

pub fn format_uptime_compact(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    let s = secs % 60;
    if days > 0 {
        format!("{days}d {hours:02}h {mins:02}m")
    } else {
        format!("{hours:02}:{mins:02}:{s:02}")
    }
}

fn filetime_to_u64(ft: windows::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn read_system_times() -> (u64, u64, u64) {
    unsafe {
        let mut idle = Default::default();
        let mut kernel = Default::default();
        let mut user = Default::default();
        if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
            (
                filetime_to_u64(idle),
                filetime_to_u64(kernel),
                filetime_to_u64(user),
            )
        } else {
            (0, 0, 0)
        }
    }
}

fn read_cpu_frequencies(logical_cpus: usize) -> (u32, u32) {
    let count = logical_cpus.clamp(1, 256);
    let mut buf = vec![ProcessorPowerInformation::default(); count];
    let byte_len = (count * std::mem::size_of::<ProcessorPowerInformation>()) as u32;
    unsafe {
        let status = CallNtPowerInformation(
            ProcessorInformation,
            None,
            0,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            byte_len,
        );
        if status.0 == 0 {
            // Report peak active core clock (accurate boost indicator on hybrid P/E CPUs)
            let peak_cur = buf.iter().map(|c| c.current_mhz).max().unwrap_or(0);
            let peak_max = buf.iter().map(|c| c.max_mhz).max().unwrap_or(0);
            return (peak_cur, peak_max);
        }
    }
    (0, 0)
}

fn read_perf_counts() -> (u32, u32, u32) {
    unsafe {
        let mut perf = PERFORMANCE_INFORMATION {
            cb: std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32,
            ..Default::default()
        };
        if GetPerformanceInfo(&mut perf, perf.cb).is_ok() {
            return (perf.ProcessCount, perf.ThreadCount, perf.HandleCount);
        }
    }
    (0, 0, 0)
}

fn read_live_vram(factory: Option<&IDXGIFactory1>) -> (u64, u64) {
    let Some(factory) = factory else {
        return (0, 0);
    };
    unsafe {
        let mut best_used = 0u64;
        let mut best_budget = 0u64;
        let mut best_dedicated = 0u64;

        let mut idx = 0u32;
        while let Ok(adapter1) = factory.EnumAdapters1(idx) {
            idx += 1;
            let a1: IDXGIAdapter1 = adapter1;
            let Ok(desc) = a1.GetDesc1() else {
                continue;
            };
            if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                continue;
            }
            let ded = desc.DedicatedVideoMemory as u64;
            if let Ok(a3) = a1.cast::<IDXGIAdapter3>() {
                let mut mem_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                if a3
                    .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut mem_info)
                    .is_ok()
                {
                    // Prefer discrete GPU (largest dedicated VRAM), falling back to primary iGPU
                    if ded >= best_dedicated && (mem_info.Budget > 0 || ded > 0) {
                        best_dedicated = ded;
                        best_used = mem_info.CurrentUsage;
                        best_budget = if mem_info.Budget > 0 {
                            mem_info.Budget
                        } else {
                            ded
                        };
                    }
                }
            }
        }
        (best_used, best_budget)
    }
}

fn read_physical_net_octets() -> (u64, u64) {
    unsafe {
        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table_ptr).0 != 0 || table_ptr.is_null() {
            return (0, 0);
        }

        let num = (*table_ptr).NumEntries as usize;
        let rows_ptr = (*table_ptr).Table.as_ptr();
        let rows = std::slice::from_raw_parts(rows_ptr, num);

        let mut rx_total = 0u64;
        let mut tx_total = 0u64;

        for row in rows {
            if row.OperStatus != IfOperStatusUp {
                continue;
            }
            if row.MediaConnectState != MediaConnectStateConnected {
                continue;
            }
            if row.Type == IF_TYPE_LOOPBACK || row.Type == IF_TYPE_TUNNEL {
                continue;
            }
            // Hardware NICs have NDIS_PHYSICAL_MEDIUM != Unspecified(0) OR standard Ethernet(6)/Wi-Fi(71) without virtual markers
            let alias = wide_fixed_to_lower(&row.Alias);
            let desc = wide_fixed_to_lower(&row.Description);
            if is_virtual_or_filter(&alias, &desc) {
                continue;
            }
            rx_total = rx_total.saturating_add(row.InOctets);
            tx_total = tx_total.saturating_add(row.OutOctets);
        }

        FreeMibTable(table_ptr as *const core::ffi::c_void);
        (rx_total, tx_total)
    }
}

fn wide_fixed_to_lower(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end]).to_ascii_lowercase()
}

fn is_virtual_or_filter(alias: &str, desc: &str) -> bool {
    const SKIP: &[&str] = &[
        "filter",
        "lightweight",
        "qos packet",
        "npcap",
        "wan miniport",
        "vethernet",
        "hyper-v",
        "wsl",
        "vmware",
        "virtualbox",
        "loopback",
        "pseudo",
        "teredo",
        "isatap",
    ];
    SKIP.iter().any(|m| alias.contains(m) || desc.contains(m))
}

fn read_battery_live() -> (Option<u8>, Option<bool>) {
    unsafe {
        let mut sps = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut sps).is_ok() {
            let no_bat = (sps.BatteryFlag & 128) != 0 || sps.BatteryFlag == 255;
            if !no_bat {
                let pct = (sps.BatteryLifePercent <= 100).then_some(sps.BatteryLifePercent);
                let ac = (sps.ACLineStatus <= 1).then_some(sps.ACLineStatus == 1);
                return (pct, ac);
            }
        }
    }
    (None, None)
}

fn sample_volume_space() -> Vec<(String, u64, u64, f32)> {
    let mut out = Vec::new();
    unsafe {
        let needed = GetLogicalDriveStringsW(None);
        if needed == 0 {
            return out;
        }
        let mut buf = vec![0u16; needed as usize + 1];
        let written = GetLogicalDriveStringsW(Some(&mut buf));
        let mut start = 0usize;
        while start < written as usize {
            let Some(rel_end) = buf[start..].iter().position(|&c| c == 0) else {
                break;
            };
            if rel_end == 0 {
                break;
            }
            let mount = String::from_utf16_lossy(&buf[start..start + rel_end]);
            start += rel_end + 1;

            let wide = to_wide_null(&mount);
            if GetDriveTypeW(PCWSTR(wide.as_ptr())) != DRIVE_FIXED {
                continue;
            }
            let (mut free_b, mut total_b, mut tot_free) = (0u64, 0u64, 0u64);
            if GetDiskFreeSpaceExW(
                PCWSTR(wide.as_ptr()),
                Some(&mut free_b),
                Some(&mut total_b),
                Some(&mut tot_free),
            )
            .is_ok()
                && total_b > 0
            {
                let used = total_b.saturating_sub(free_b);
                let pct = (used as f64 / total_b as f64 * 100.0) as f32;
                out.push((mount, free_b, total_b, pct));
            }
        }
    }
    out
}
