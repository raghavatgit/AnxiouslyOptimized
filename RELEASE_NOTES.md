# Release Notes — Optimizer by Raghav

## v2.3.0 — Functional Top Bar Fix, 6 Live Themes & Real-Time Win32 Kernel Sensors

### Highlights
- **Top Bar & Borderless Chrome Fixed**:
  - Fixed `egui` hit-test layering bug where `titlebar_drag_zone` (and `setup_drag` in Setup Wizard) intercepted pointer clicks over all top-bar buttons; registered background drag before child controls so every top-bar button (`SidebarToggle`, `Search / Ctrl+K`, `⚡ RAM %`, `Check Updates`, `Console`, `Minimize`, `Maximize/Restore`, `Close`) is 100% responsive.
  - Replaced Unicode caption glyphs (`—`, `□`, `✕`) with crisp vector geometry (`window_caption_button`), fixed non-overlapping 8-way resize edges/corners, and added responsive width guards so controls never collide.
- **6 Instant Live Themes (`Settings → Theme`)**:
  - Added `Obsidian Cyan`, `Midnight Cobalt`, `Emerald Matrix`, `Crimson Vanguard`, `Solaris Gold`, and `Arctic Daylight` (light mode) with instant zero-restart switching and persistent config.
- **500ms Real-Time Kernel Sensor Engine (`src/system/telemetry.rs`)**:
  - Exact `GetSystemTimes` delta CPU load + per-logical-thread load bars, live CPU boost clocks via `CallNtPowerInformation(ProcessorInformation)`, live GPU VRAM usage/budget via `IDXGIAdapter3::QueryVideoMemoryInfo`, physical NIC RX/TX throughput via `GetIfTable2`, process/thread counts, uptime, active power scheme, and live volume free space updates.

---

## v2.2.0 — Futuristic Minimalist UI/UX Overhaul, Borderless Shell, Radial Gauges & Command Palette

### Highlights
- **Frameless Borderless Shell & `Ctrl+K` Command Palette**:
  - Replaced native OS window chrome with a custom borderless obsidian header featuring window drag, double-click maximize, edge/corner resize handles, custom window controls, a live `⚡ RAM %` purge pill, and an instant `Ctrl+K` **Command Palette** to search tweaks, jump to pages, or trigger presets.
- **Minimalist, Decluttered & Scalable Interface**:
  - **Radial 270° Arc Telemetry Gauges**: Live glowing radial rings for CPU load, physical memory, commit charge, cache, and active optimization score on the **Home** and **Clean** workspaces.
  - **Custom Vector Iconography & Windows Variable Fonts**: Geometric vector icon system (`NavIcon`) + automatic Windows `Segoe UI Variable` / `Cascadia Mono` font loading (zero binary bloat, razor-sharp at all DPIs).
  - **Collapsible Adaptive Navigation Rail & Smooth UI Scaling**: Auto-collapses to a `62px` icon rail on compact viewports (or manually via the top-left toggle) and supports live UI zoom (`90%`, `100%`, `110%`, `125%` or `Ctrl +` / `Ctrl -`).
  - **Animated Pill Toggle Switches & Segmented Workspaces**: Replaced square checkboxes and verbose descriptions with instant pill switches (`action_switch` / `toggle_switch`), unified **Applications** (`Installed | OS Debloat`) with a clean `•••` overflow menu, and organized **Clean** (`Memory | Storage | Repair`) and **Gaming** (`Game Mode | VALORANT | Emulators`) into zero-clutter segmented views.
- **Borderless Setup Wizard (`OptimizerByRaghav-Setup.exe`)**:
  - Redesigned the standalone installer to match the new frameless obsidian & electric-cyan aesthetic with pill toggles and one-click upgrade/uninstall.

---

## v2.1.0 — Native Windows Setup Installer, GitHub Update Checker, 240 FPS UI/UX & Emulator Engine Hardening

### Highlights
- **Native Windows Setup Installer (`dist\OptimizerByRaghav-Setup.exe`) & System Integration**:
  - Dedicated standalone GUI & CLI (`--silent`, `--uninstall`) Windows Setup Wizard that embeds `OptimizerByRaghav.exe`, installs into `%ProgramFiles%\Optimizer by Raghav`, generates Desktop & Start Menu shortcuts, and registers in Windows **Settings > Installed Apps** (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\OptimizerByRaghav`).
  - Also accessible directly inside the app via **Settings > Windows Desktop Installation** or via `OptimizerByRaghav.exe --install` / `--uninstall`.
- **Live GitHub Release Update Checker (`src/engine/updater.rs`)**:
  - Top-bar **Check Updates** button + modal dialog and Settings card that query the GitHub Releases API (`https://api.github.com/repos/raghavatgit/AnxiouslyOptimized/releases/latest`) with raw `version.json` fallback.
  - Compares semantic versions (`v2.1.0`), displays release notes, and provides one-click **Download & Install Update Now** or direct GitHub Release page opening.
- **Swifter 240 FPS UI/UX Architecture**:
  - **Virtualized Uninstaller Table**: Replaced O(N) per-row allocation in Geek Uninstaller with `egui::ScrollArea::vertical().show_rows(...)` viewport virtualization and index filtering (zero per-frame `InstalledApp` struct cloning).
  - **Zero Per-Frame Log Mutex Cloning**: Activity Log dock now reads directly under lock without cloning the entire `Vec<LogEntry>` on every frame, auto-scrolling only when new entries arrive.
  - **Refined Obsidian-Slate Theme & Grouped Sidebar**: Added section headers (`OVERVIEW`, `OPTIMIZE & CLEAN`, `GAMING & SAFETY`), glowing active accent bar indicator, 110ms ultra-responsive transitions, and keyboard shortcuts (`Ctrl+1..9` tab jump, `Ctrl+R` Quick Mem Reduct, `F5` Re-Scan Hardware).
- **7 Real-World Android Emulator Engine Fixes (`src/engine/emulator.rs`)**:
  - Fixed malformed `enable_ root_access` key stripping, recognized MSI/BlueStacks built-in `"rogt"` ROG 2 profile code, stopped `BstkSVC.exe` before patching `bluestacks.conf` to prevent overwrite on daemon exit, added real MSI 5.12 / BlueStacks 5 keys (`astc_decoding_mode="hardware"`, `bst.prefer_dedicated_gpu="1"`, `bst.enable_mem_dedup="1"`, `bst.enable_programmatic_ads="0"`, `bst.feature.bluestacksX="0"`), removed invalid user-mode `IoPriority=3` from IFEO `PerfOptions`, queried `HKLM\SOFTWARE\BlueStacks_msi5` for custom `InstallDir`/`UserDefinedDir`, and added `"basicSettings.highFp": true` for LDPlayer 9 240 FPS mode.

---

## v2.0.0 — Pure Rust Native System Identifier & Optimizer

Complete clean-slate rewrite from legacy C#/PowerShell prototypes to a single-binary **Rust** (`egui` / `eframe`) Windows desktop application named **Optimizer by Raghav**.

### Architectural Overhaul & Bug Fixes
- **Eliminated Legacy Fake/Stub Code**: Removed 79 duplicate stub files, committed personal `.reg` registry dumps, stale PowerShell prototypes, static hardcoded SVG sparklines, and fabricated UI labels.
- **Accurate Whole-System Discovery**:
  - Replaced buggy 32-bit WMI `AdapterRAM` (capped at 4 GB) and iGPU-first truncation with native **DXGI 1.6** enumeration across all adapters + WMI PNP/PCI matching.
  - Replaced integer `Convert.ToInt32(Win32_DiskDrive.MediaType)` crash with `MSFT_PhysicalDisk` `MediaType` / `BusType` / `HealthStatus`.
  - Added full SMBIOS DDR5/LPDDR3/4/5 per-DIMM slot identification, Win32 multi-monitor detection (`EnumDisplayDevicesW`), hybrid P-Core/E-Core & X3D CCD0 topology, TPM/SecureBoot/VBS, and primary physical NIC detection.
- **Safety & Transaction Integrity**:
  - Replaced lossy JSON registry rollback and `-1` DWORD sentinel collisions with strongly-typed `TypedRegValue` (`Dword`, `Qword`, `String`, `ExpandString`, `MultiString`, `Binary`) and strict LIFO rollback under `KEY_WOW64_64KEY`.
  - GPU MSI-mode now filters exclusively to Display adapter ClassGUID `{4d36e968-e325-11ce-bfc1-08002be10318}` instead of toggling all PCI devices.
  - NTFS last-access check masks bit-31 (`0x80000002` system-managed disabled) accurately.
  - Deep Cleaner enforces reparse-point skipping, strict wildcard filtering (`thumbcache_*.db`), and open browser skips.
  - Kernel memory cleaner now implements the full 6-region **Mem Reduct** architecture (`MemoryEmptyWorkingSets`, `SetSystemFileCacheSize`, `MemoryFlushModifiedList`, `MemoryPurgeStandbyList`, `MemoryPurgeLowPriorityStandbyList`, `SystemCombinePhysicalMemoryInformation`) with live Physical/Commit/Cache gauges and Auto-Reduct threshold/interval automation.
  - Added full **Geek.exe Uninstaller & Force-Cleaner** engine covering Win32 (64-bit, 32-bit WOW64, HKCU) and Store/UWP programs, automatic post-uninstall leftover scanning, Force Removal of orphaned folders/registry keys, and one-click Regedit jump.
  - Added **10 Extreme Windows 11 & eSports Tweaks** (Copilot/Recall off, Windowed Games DXGI Flip-Model + VRR, Widgets service block, Compact Explorer + Gallery removal, VBS/HVCI disable, `Win32PrioritySeparation=0x26`, `SvcHostSplitThresholdInKB` consolidation, `MenuShowDelay=0`, UWP background app block, CPU power throttling disable) + **Extreme Win11 & eSports** preset.
  - Expanded **Extreme Android Emulator Lab** (BlueStacks 5 / MSI App Player 5 / LDPlayer 9 240 FPS + ROG Phone 5 `ASUS_I005DA` + ASTC hardware decoding + 4GB+ RAM scaling + NowBux ad-block + Kernel IFEO `PerfOptions` permanent High CPU/IO priority lock + HVCI/Hypervisor toggle) and **14-category Extreme PC Cleaner** (including Prefetch, Opera GX/Vivaldi/Discord/Spotify/Steam/Epic caches, CBS/DISM logs, Font Cache, `SHEmptyRecycleBinW`, and `wevtutil` Event Log purge).
  - VALORANT GameUserSettings patching writes atomically via `MoveFileExW` without UTF-8 BOM and maintains 100% Vanguard process separation.
  - Concurrent Win32 `IcmpSendEcho` DNS benchmark treats `<1 ms` (`0 ms`) fiber links validly and fixes packet-loss precedence.
