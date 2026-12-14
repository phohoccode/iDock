use egui::Color32;
use idock_core::config::UiThemeMode;

/// iOS 26/27 design tokens supporting crisp opaque Dark OLED & iOS Light Mode
/// (outer corners outside the 28px rounded shell remain 100% transparent via DWM).
#[derive(Debug, Clone, Copy)]
pub struct IosPalette {
    pub is_dark: bool,
    pub shell_bg: Color32,
    pub shell_border: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub hairline: Color32,
    pub tile_bg: Color32,
    pub tile_hover: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub tab_dock_bg: Color32,
    pub tab_active_pill: Color32,
}

impl IosPalette {
    pub fn for_mode(mode: UiThemeMode) -> Self {
        match mode {
            UiThemeMode::Dark => Self {
                is_dark: true,
                shell_bg: Color32::from_rgb(13, 14, 20),
                shell_border: Color32::from_rgb(44, 48, 62),
                card_bg: Color32::from_rgb(24, 26, 35),
                card_border: Color32::from_rgb(42, 46, 60),
                hairline: Color32::from_rgb(38, 42, 54),
                tile_bg: Color32::from_rgb(36, 40, 54),
                tile_hover: Color32::from_rgb(50, 56, 74),
                text_primary: Color32::from_rgb(248, 249, 252),
                text_secondary: Color32::from_rgb(154, 162, 178),
                text_tertiary: Color32::from_rgb(112, 120, 138),
                accent: Color32::from_rgb(10, 132, 255),
                accent_hover: Color32::from_rgb(42, 152, 255),
                green: Color32::from_rgb(48, 209, 88),
                amber: Color32::from_rgb(255, 159, 10),
                red: Color32::from_rgb(255, 69, 58),
                tab_dock_bg: Color32::from_rgb(24, 27, 37),
                tab_active_pill: Color32::from_rgb(42, 48, 66),
            },
            UiThemeMode::Light => Self {
                is_dark: false,
                shell_bg: Color32::from_rgb(242, 243, 247),
                shell_border: Color32::from_rgb(210, 214, 224),
                card_bg: Color32::from_rgb(255, 255, 255),
                card_border: Color32::from_rgb(228, 231, 238),
                hairline: Color32::from_rgb(232, 235, 241),
                tile_bg: Color32::from_rgb(236, 239, 246),
                tile_hover: Color32::from_rgb(224, 229, 240),
                text_primary: Color32::from_rgb(18, 20, 26),
                text_secondary: Color32::from_rgb(98, 106, 122),
                text_tertiary: Color32::from_rgb(138, 145, 160),
                accent: Color32::from_rgb(0, 122, 255),
                accent_hover: Color32::from_rgb(26, 138, 255),
                green: Color32::from_rgb(24, 154, 58),
                amber: Color32::from_rgb(196, 112, 0),
                red: Color32::from_rgb(220, 46, 38),
                tab_dock_bg: Color32::from_rgb(255, 255, 255),
                tab_active_pill: Color32::from_rgb(230, 242, 255),
            },
        }
    }
}

/// Applies iOS-calibrated visuals to the `egui::Context`.
pub fn apply_ios_visuals(ctx: &egui::Context, pal: IosPalette) {
    let mut visuals = if pal.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    // Keep outer CentralPanel transparent for the 28px rounded DWM shell, while giving
    // popups (`ComboBox` menus, tooltips) a crisp 100% opaque elevated iOS card surface!
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.card_bg;
    visuals.window_stroke = egui::Stroke::new(1.0_f32, pal.card_border);
    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.extreme_bg_color = if pal.is_dark {
        Color32::from_rgb(16, 18, 25)
    } else {
        Color32::from_rgb(245, 247, 251)
    };
    visuals.override_text_color = None;

    let ctrl_radius = egui::CornerRadius::same(10);
    let border_stroke = egui::Stroke::new(1.0_f32, pal.card_border);
    let hover_stroke = egui::Stroke::new(1.0_f32, pal.shell_border);

    visuals.widgets.noninteractive.bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.bg_stroke = border_stroke;
    visuals.widgets.noninteractive.fg_stroke.color = pal.text_primary;

    visuals.widgets.inactive.bg_fill = pal.tile_bg;
    visuals.widgets.inactive.weak_bg_fill = pal.tile_bg;
    visuals.widgets.inactive.bg_stroke = border_stroke;
    visuals.widgets.inactive.fg_stroke.color = pal.text_primary;
    visuals.widgets.inactive.corner_radius = ctrl_radius;

    visuals.widgets.hovered.bg_fill = pal.tile_hover;
    visuals.widgets.hovered.weak_bg_fill = pal.tile_hover;
    visuals.widgets.hovered.bg_stroke = hover_stroke;
    visuals.widgets.hovered.fg_stroke.color = pal.text_primary;
    visuals.widgets.hovered.corner_radius = ctrl_radius;

    visuals.widgets.open.bg_fill = pal.tile_hover;
    visuals.widgets.open.weak_bg_fill = pal.tile_hover;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.2_f32, pal.accent);
    visuals.widgets.open.fg_stroke.color = pal.text_primary;
    visuals.widgets.open.corner_radius = ctrl_radius;

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.weak_bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.active.fg_stroke.color = Color32::WHITE;
    visuals.widgets.active.corner_radius = ctrl_radius;

    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    ctx.set_visuals(visuals);
}

pub(super) fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        255,
    )
}

pub(super) fn darken(c: Color32, delta: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r().saturating_sub(delta),
        c.g().saturating_sub(delta),
        c.b().saturating_sub(delta),
        c.a(),
    )
}

pub(super) fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}
