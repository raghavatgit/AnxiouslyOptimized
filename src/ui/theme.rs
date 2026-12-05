use crate::models::ThemePreset;
use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, Visuals,
};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

static ACTIVE_THEME_ID: AtomicU8 = AtomicU8::new(0);

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub bg_void: Color32,
    pub bg_canvas: Color32,
    pub bg_rail: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,

    pub border_hairline: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    pub accent_primary: Color32,
    pub accent_primary_dim: Color32,
    pub accent_on_primary: Color32,

    pub accent_secondary: Color32,
    pub accent_emerald: Color32,
    pub accent_emerald_dim: Color32,
    pub accent_amber: Color32,
    pub accent_amber_dim: Color32,
    pub accent_rose: Color32,
    pub accent_rose_dim: Color32,
}

pub fn palette_for(preset: ThemePreset) -> ThemePalette {
    match preset {
        ThemePreset::ObsidianCyan => ThemePalette {
            is_dark: true,
            bg_void: Color32::from_rgb(6, 8, 13),
            bg_canvas: Color32::from_rgb(9, 12, 18),
            bg_rail: Color32::from_rgb(11, 15, 23),
            bg_surface: Color32::from_rgb(14, 19, 29),
            bg_elevated: Color32::from_rgb(20, 27, 40),
            bg_hover: Color32::from_rgb(27, 36, 53),
            bg_active: Color32::from_rgb(15, 38, 56),
            border_hairline: Color32::from_rgb(27, 37, 53),
            border_subtle: Color32::from_rgb(36, 49, 70),
            border_strong: Color32::from_rgb(56, 76, 108),
            text_primary: Color32::from_rgb(244, 247, 252),
            text_secondary: Color32::from_rgb(158, 173, 196),
            text_muted: Color32::from_rgb(98, 113, 138),
            accent_primary: Color32::from_rgb(56, 189, 248),
            accent_primary_dim: Color32::from_rgb(14, 42, 62),
            accent_on_primary: Color32::from_rgb(5, 12, 20),
            accent_secondary: Color32::from_rgb(96, 165, 250),
            accent_emerald: Color32::from_rgb(16, 185, 129),
            accent_emerald_dim: Color32::from_rgb(11, 48, 38),
            accent_amber: Color32::from_rgb(245, 158, 11),
            accent_amber_dim: Color32::from_rgb(58, 39, 11),
            accent_rose: Color32::from_rgb(244, 63, 94),
            accent_rose_dim: Color32::from_rgb(62, 18, 30),
        },
        ThemePreset::MidnightCobalt => ThemePalette {
            is_dark: true,
            bg_void: Color32::from_rgb(7, 10, 19),
            bg_canvas: Color32::from_rgb(10, 15, 28),
            bg_rail: Color32::from_rgb(13, 19, 35),
            bg_surface: Color32::from_rgb(17, 25, 45),
            bg_elevated: Color32::from_rgb(24, 35, 62),
            bg_hover: Color32::from_rgb(32, 46, 80),
            bg_active: Color32::from_rgb(24, 48, 96),
            border_hairline: Color32::from_rgb(30, 44, 76),
            border_subtle: Color32::from_rgb(42, 60, 102),
            border_strong: Color32::from_rgb(66, 92, 150),
            text_primary: Color32::from_rgb(241, 246, 255),
            text_secondary: Color32::from_rgb(164, 181, 214),
            text_muted: Color32::from_rgb(104, 122, 160),
            accent_primary: Color32::from_rgb(79, 146, 255),
            accent_primary_dim: Color32::from_rgb(20, 42, 86),
            accent_on_primary: Color32::from_rgb(250, 252, 255),
            accent_secondary: Color32::from_rgb(56, 189, 248),
            accent_emerald: Color32::from_rgb(34, 197, 142),
            accent_emerald_dim: Color32::from_rgb(12, 52, 42),
            accent_amber: Color32::from_rgb(251, 176, 36),
            accent_amber_dim: Color32::from_rgb(64, 44, 12),
            accent_rose: Color32::from_rgb(248, 82, 106),
            accent_rose_dim: Color32::from_rgb(68, 20, 34),
        },
        ThemePreset::EmeraldMatrix => ThemePalette {
            is_dark: true,
            bg_void: Color32::from_rgb(5, 9, 8),
            bg_canvas: Color32::from_rgb(8, 13, 11),
            bg_rail: Color32::from_rgb(10, 17, 14),
            bg_surface: Color32::from_rgb(13, 22, 18),
            bg_elevated: Color32::from_rgb(18, 31, 25),
            bg_hover: Color32::from_rgb(25, 42, 34),
            bg_active: Color32::from_rgb(14, 48, 35),
            border_hairline: Color32::from_rgb(24, 42, 34),
            border_subtle: Color32::from_rgb(34, 58, 47),
            border_strong: Color32::from_rgb(52, 88, 72),
            text_primary: Color32::from_rgb(236, 252, 244),
            text_secondary: Color32::from_rgb(154, 186, 171),
            text_muted: Color32::from_rgb(94, 126, 112),
            accent_primary: Color32::from_rgb(16, 215, 142),
            accent_primary_dim: Color32::from_rgb(11, 50, 36),
            accent_on_primary: Color32::from_rgb(4, 18, 12),
            accent_secondary: Color32::from_rgb(45, 212, 191),
            accent_emerald: Color32::from_rgb(16, 215, 142),
            accent_emerald_dim: Color32::from_rgb(11, 50, 36),
            accent_amber: Color32::from_rgb(245, 172, 28),
            accent_amber_dim: Color32::from_rgb(58, 40, 10),
            accent_rose: Color32::from_rgb(244, 68, 96),
            accent_rose_dim: Color32::from_rgb(62, 18, 28),
        },
        ThemePreset::CrimsonVanguard => ThemePalette {
            is_dark: true,
            bg_void: Color32::from_rgb(9, 8, 11),
            bg_canvas: Color32::from_rgb(13, 12, 16),
            bg_rail: Color32::from_rgb(17, 15, 21),
            bg_surface: Color32::from_rgb(22, 20, 27),
            bg_elevated: Color32::from_rgb(30, 27, 37),
            bg_hover: Color32::from_rgb(40, 36, 49),
            bg_active: Color32::from_rgb(54, 20, 30),
            border_hairline: Color32::from_rgb(38, 34, 46),
            border_subtle: Color32::from_rgb(52, 46, 63),
            border_strong: Color32::from_rgb(82, 68, 92),
            text_primary: Color32::from_rgb(248, 245, 249),
            text_secondary: Color32::from_rgb(178, 170, 186),
            text_muted: Color32::from_rgb(118, 110, 128),
            accent_primary: Color32::from_rgb(255, 70, 85),
            accent_primary_dim: Color32::from_rgb(66, 20, 28),
            accent_on_primary: Color32::from_rgb(255, 250, 250),
            accent_secondary: Color32::from_rgb(251, 146, 60),
            accent_emerald: Color32::from_rgb(20, 196, 138),
            accent_emerald_dim: Color32::from_rgb(12, 48, 38),
            accent_amber: Color32::from_rgb(245, 165, 36),
            accent_amber_dim: Color32::from_rgb(60, 40, 12),
            accent_rose: Color32::from_rgb(255, 70, 85),
            accent_rose_dim: Color32::from_rgb(66, 20, 28),
        },
        ThemePreset::SolarisGold => ThemePalette {
            is_dark: true,
            bg_void: Color32::from_rgb(10, 9, 8),
            bg_canvas: Color32::from_rgb(15, 14, 12),
            bg_rail: Color32::from_rgb(19, 17, 15),
            bg_surface: Color32::from_rgb(25, 22, 19),
            bg_elevated: Color32::from_rgb(34, 30, 26),
            bg_hover: Color32::from_rgb(45, 40, 34),
            bg_active: Color32::from_rgb(58, 42, 16),
            border_hairline: Color32::from_rgb(42, 37, 31),
            border_subtle: Color32::from_rgb(58, 51, 42),
            border_strong: Color32::from_rgb(88, 76, 60),
            text_primary: Color32::from_rgb(250, 247, 240),
            text_secondary: Color32::from_rgb(186, 176, 162),
            text_muted: Color32::from_rgb(126, 116, 102),
            accent_primary: Color32::from_rgb(245, 168, 28),
            accent_primary_dim: Color32::from_rgb(62, 42, 12),
            accent_on_primary: Color32::from_rgb(18, 12, 4),
            accent_secondary: Color32::from_rgb(251, 191, 36),
            accent_emerald: Color32::from_rgb(34, 197, 128),
            accent_emerald_dim: Color32::from_rgb(14, 48, 34),
            accent_amber: Color32::from_rgb(245, 168, 28),
            accent_amber_dim: Color32::from_rgb(62, 42, 12),
            accent_rose: Color32::from_rgb(244, 72, 92),
            accent_rose_dim: Color32::from_rgb(64, 20, 28),
        },
        ThemePreset::NordicDaylight => ThemePalette {
            is_dark: false,
            bg_void: Color32::from_rgb(233, 238, 245),
            bg_canvas: Color32::from_rgb(242, 245, 250),
            bg_rail: Color32::from_rgb(236, 241, 248),
            bg_surface: Color32::from_rgb(255, 255, 255),
            bg_elevated: Color32::from_rgb(234, 240, 248),
            bg_hover: Color32::from_rgb(222, 231, 244),
            bg_active: Color32::from_rgb(214, 232, 255),
            border_hairline: Color32::from_rgb(214, 222, 234),
            border_subtle: Color32::from_rgb(194, 206, 222),
            border_strong: Color32::from_rgb(156, 172, 196),
            text_primary: Color32::from_rgb(15, 23, 42),
            text_secondary: Color32::from_rgb(71, 85, 105),
            text_muted: Color32::from_rgb(116, 130, 152),
            accent_primary: Color32::from_rgb(2, 132, 199),
            accent_primary_dim: Color32::from_rgb(224, 242, 254),
            accent_on_primary: Color32::from_rgb(255, 255, 255),
            accent_secondary: Color32::from_rgb(37, 99, 235),
            accent_emerald: Color32::from_rgb(5, 150, 105),
            accent_emerald_dim: Color32::from_rgb(209, 250, 229),
            accent_amber: Color32::from_rgb(217, 119, 6),
            accent_amber_dim: Color32::from_rgb(254, 243, 199),
            accent_rose: Color32::from_rgb(225, 29, 72),
            accent_rose_dim: Color32::from_rgb(255, 228, 234),
        },
    }
}

fn preset_to_u8(p: ThemePreset) -> u8 {
    match p {
        ThemePreset::ObsidianCyan => 0,
        ThemePreset::MidnightCobalt => 1,
        ThemePreset::EmeraldMatrix => 2,
        ThemePreset::CrimsonVanguard => 3,
        ThemePreset::SolarisGold => 4,
        ThemePreset::NordicDaylight => 5,
    }
}

fn preset_from_u8(v: u8) -> ThemePreset {
    match v {
        1 => ThemePreset::MidnightCobalt,
        2 => ThemePreset::EmeraldMatrix,
        3 => ThemePreset::CrimsonVanguard,
        4 => ThemePreset::SolarisGold,
        5 => ThemePreset::NordicDaylight,
        _ => ThemePreset::ObsidianCyan,
    }
}

pub fn active_palette() -> ThemePalette {
    palette_for(preset_from_u8(ACTIVE_THEME_ID.load(Ordering::Relaxed)))
}

// Dynamic accessors so all tabs automatically respond to live theme switching
pub fn bg_void() -> Color32 { active_palette().bg_void }
pub fn bg_canvas() -> Color32 { active_palette().bg_canvas }
pub fn bg_rail() -> Color32 { active_palette().bg_rail }
pub fn bg_surface() -> Color32 { active_palette().bg_surface }
pub fn bg_elevated() -> Color32 { active_palette().bg_elevated }
pub fn bg_hover() -> Color32 { active_palette().bg_hover }
#[allow(dead_code)]
pub fn bg_active() -> Color32 { active_palette().bg_active }
pub fn border_hairline() -> Color32 { active_palette().border_hairline }
pub fn border_subtle() -> Color32 { active_palette().border_subtle }
pub fn border_strong() -> Color32 { active_palette().border_strong }
pub fn text_primary() -> Color32 { active_palette().text_primary }
pub fn text_secondary() -> Color32 { active_palette().text_secondary }
pub fn text_muted() -> Color32 { active_palette().text_muted }
pub fn accent_cyan() -> Color32 { active_palette().accent_primary }
pub fn accent_cyan_dim() -> Color32 { active_palette().accent_primary_dim }
pub fn accent_on_primary() -> Color32 { active_palette().accent_on_primary }
pub fn accent_cobalt() -> Color32 { active_palette().accent_secondary }
pub fn accent_emerald() -> Color32 { active_palette().accent_emerald }
pub fn accent_emerald_dim() -> Color32 { active_palette().accent_emerald_dim }
pub fn accent_gold() -> Color32 { active_palette().accent_amber }
pub fn accent_amber() -> Color32 { active_palette().accent_amber }
pub fn accent_amber_dim() -> Color32 { active_palette().accent_amber_dim }
pub fn accent_rose() -> Color32 { active_palette().accent_rose }
pub fn accent_rose_dim() -> Color32 { active_palette().accent_rose_dim }

pub fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let win_dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
    let font_dir = std::path::Path::new(&win_dir).join("Fonts");

    for file in ["SegUIVar.ttf", "segoeui.ttf"] {
        let p = font_dir.join(file);
        if let Ok(bytes) = std::fs::read(&p) {
            fonts
                .font_data
                .insert("sys_sans".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "sys_sans".to_owned());
            }
            break;
        }
    }

    for file in ["CascadiaMono.ttf", "CascadiaCode.ttf", "consola.ttf"] {
        let p = font_dir.join(file);
        if let Ok(bytes) = std::fs::read(&p) {
            fonts
                .font_data
                .insert("sys_mono".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
                fam.insert(0, "sys_mono".to_owned());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, preset: ThemePreset) {
    install_system_fonts(ctx);
    apply_palette(ctx, preset);
    apply_scale_metrics(ctx, 1.0);
}

pub fn apply_palette(ctx: &egui::Context, preset: ThemePreset) {
    ACTIVE_THEME_ID.store(preset_to_u8(preset), Ordering::Relaxed);
    let p = palette_for(preset);

    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = p.is_dark;
    visuals.panel_fill = p.bg_canvas;
    visuals.window_fill = p.bg_surface;
    visuals.extreme_bg_color = p.bg_void;
    visuals.faint_bg_color = p.bg_elevated;
    visuals.code_bg_color = p.bg_void;
    visuals.override_text_color = Some(p.text_primary);
    visuals.hyperlink_color = p.accent_primary;
    visuals.warn_fg_color = p.accent_amber;
    visuals.error_fg_color = p.accent_rose;

    visuals.selection.bg_fill = p.accent_primary_dim;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_primary);

    visuals.widgets.noninteractive.bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_rail;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = p.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.bg_surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = p.bg_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, p.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.widgets.open.bg_fill = p.bg_elevated;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent_primary);
    visuals.widgets.open.corner_radius = CornerRadius::same(8);

    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    let shadow_alpha = if p.is_dark { 150 } else { 42 };
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    visuals.window_shadow = egui::Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    ctx.set_visuals(visuals);
}

pub fn apply_scale_metrics(ctx: &egui::Context, ui_scale: f32) {
    ctx.set_zoom_factor(ui_scale.clamp(0.85, 1.35));

    let mut style = (*ctx.style()).clone();
    style.animation_time = 0.14;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(13.0, 6.5);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.scroll.bar_width = 5.0;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.floating = true;

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(20.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.2, FontFamily::Monospace),
    );
    ctx.set_style(style);
}
