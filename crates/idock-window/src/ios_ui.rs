use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Painter, Pos2, Rect, Response, RichText,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use idock_core::config::UiThemeMode;
use std::f32::consts::PI;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IosIcon {
    Home,
    AppSwitcher,
    Lock,
    Camera,
    Pin,
    ZoomOut,
    ZoomIn,
    Rotate,
    Disconnect,
    Phone,
    ShieldCheck,
    Sliders,
    Refresh,
    Wifi,
    Usb,
    Minimize,
    Expand,
    Close,
}

/// Applies iOS-calibrated visuals to the `egui::Context`.
pub fn apply_ios_visuals(ctx: &egui::Context, pal: IosPalette) {
    let mut visuals = if pal.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.window_fill = Color32::TRANSPARENT;
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.widgets.noninteractive.bg_fill = pal.card_bg;
    visuals.widgets.inactive.bg_fill = pal.tile_bg;
    visuals.widgets.hovered.bg_fill = pal.tile_hover;
    visuals.widgets.active.bg_fill = pal.accent;
    visuals.selection.bg_fill = pal.accent;
    ctx.set_visuals(visuals);
}

/// Rounded iOS card container (`20px` radius, hairline border).
pub fn glass_card(pal: IosPalette) -> Frame {
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(16, 14))
}

/// Full-width rounded iOS card container — always stretches 100% to `ui.available_width()`
/// so every card aligns pixel-perfectly edge-to-edge regardless of text length inside.
pub fn glass_card_full<R>(
    ui: &mut Ui,
    pal: IosPalette,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let full_w = ui.available_width();
    glass_card(pal).show(ui, |ui| {
        ui.set_min_width((full_w - 32.0).max(100.0));
        add_contents(ui)
    })
}

/// Strict 2-column iOS row with guaranteed horizontal separation (`gap >= 14px`) between
/// wrapping left text/badges and a fixed-width right control so text can NEVER overlap buttons.
pub fn ios_split_row(
    ui: &mut Ui,
    right_w: f32,
    gap: f32,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) {
    let total_w = ui.available_width();
    let left_w = (total_w - right_w - gap).max(100.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(left_w);
                ui.set_max_width(left_w);
                left(ui);
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            egui::Layout::top_down(egui::Align::RIGHT),
            |ui| {
                ui.set_min_width(right_w);
                ui.set_max_width(right_w);
                right(ui);
            },
        );
    });
}

/// Hairline horizontal inset separator (authentic iOS Settings row divider).
pub fn ios_hairline(ui: &mut Ui, pal: IosPalette, inset_left: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 11.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [Pos2::new(rect.left() + inset_left, y), Pos2::new(rect.right(), y)],
        Stroke::new(0.85_f32, pal.hairline),
    );
}

/// Authentic iOS pill toggle switch (`#30D158` green when ON, sliding white thumb).
pub fn ios_switch(ui: &mut Ui, on: &mut bool, pal: IosPalette) -> Response {
    let desired = Vec2::new(46.0, 26.0);
    let (rect, mut response) = ui.allocate_exact_size(desired, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
    let off_col = if pal.is_dark {
        Color32::from_rgb(56, 60, 74)
    } else {
        Color32::from_rgb(206, 210, 220)
    };
    let bg = lerp_color(off_col, pal.green, how_on);
    let r = rect.height() * 0.5;
    ui.painter().rect_filled(rect, CornerRadius::same(r as u8), bg);

    let thumb_r = r - 2.5;
    let cx = egui::lerp((rect.left() + r)..=(rect.right() - r), how_on);
    let center = Pos2::new(cx, rect.center().y);
    ui.painter().circle_filled(
        Pos2::new(center.x, center.y + 1.0),
        thumb_r,
        Color32::from_rgba_unmultiplied(0, 0, 0, 38),
    );
    ui.painter().circle_filled(center, thumb_r, Color32::WHITE);
    response
}

/// Custom-painted iOS Pill Button — guarantees mathematically dead-centered label text
/// regardless of parent layout direction (`left_to_right` or `right_to_left`).
pub fn ios_pill_button(
    ui: &mut Ui,
    text: &str,
    bg: Color32,
    fg: Color32,
    width: f32,
    height: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let fill = if resp.hovered() {
        brighten(bg, 14)
    } else {
        bg
    };
    let r = (height * 0.5).round() as u8;
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(r), fill);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.0),
        fg,
    );
    resp
}

/// Circular glass icon button (used for top window controls & refresh).
pub fn ios_circle_icon_button(
    ui: &mut Ui,
    icon: IosIcon,
    size: f32,
    pal: IosPalette,
    danger_hover: bool,
    tooltip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let bg = if resp.hovered() {
        if danger_hover {
            pal.red
        } else {
            pal.tile_hover
        }
    } else {
        pal.tile_bg
    };
    let icon_col = if resp.hovered() && danger_hover {
        Color32::WHITE
    } else {
        pal.text_primary
    };
    let p = ui.painter();
    p.circle_filled(rect.center(), size * 0.5, bg);
    p.circle_stroke(rect.center(), size * 0.5, Stroke::new(0.8_f32, pal.card_border));
    paint_icon(p, rect.shrink(size * 0.27), icon, icon_col);
    resp.on_hover_text(tooltip)
}

/// Authentic iOS Control Center squircle tile with centered vector icon + clean label.
pub fn ios_control_tile(
    ui: &mut Ui,
    width: f32,
    height: f32,
    icon: IosIcon,
    label: &str,
    active: bool,
    danger: bool,
    pal: IosPalette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = resp.hovered();

    let (fill, stroke_col, icon_col, text_col) = if active {
        (
            if hovered { pal.accent_hover } else { pal.accent },
            Color32::from_rgba_unmultiplied(255, 255, 255, 70),
            Color32::WHITE,
            Color32::WHITE,
        )
    } else if danger {
        let base_a = if hovered { 68 } else { 36 };
        (
            Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), base_a),
            Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 110),
            pal.red,
            if pal.is_dark {
                Color32::from_rgb(255, 130, 124)
            } else {
                pal.red
            },
        )
    } else {
        (
            if hovered { pal.tile_hover } else { pal.tile_bg },
            if hovered { pal.shell_border } else { pal.card_border },
            pal.text_primary,
            pal.text_secondary,
        )
    };

    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(18),
        fill,
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Inside,
    );

    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + height * 0.37),
        Vec2::splat(20.0),
    );
    paint_icon(p, icon_rect, icon, icon_col);

    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 15.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.8),
        text_col,
    );

    resp
}

/// Draws the sleek Titanium iPhone Pro Hero vector thumbnail with a smooth multi-band iOS wallpaper gradient.
pub fn paint_iphone_hero_widget(ui: &mut Ui, size: Vec2, active: bool) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();

    // Outer Titanium body
    let body = rect.shrink2(Vec2::new(2.0, 1.0));
    p.rect(
        body,
        CornerRadius::same(11),
        Color32::from_rgb(20, 22, 28),
        Stroke::new(1.8_f32, Color32::from_rgb(138, 145, 160)),
        StrokeKind::Inside,
    );

    // Smooth vertical gradient inside OLED screen (10 seamless bands, zero sharp mid-step!)
    let scr = body.shrink(3.2);
    let top_col = if active {
        Color32::from_rgb(38, 198, 255)
    } else {
        Color32::from_rgb(48, 140, 255)
    };
    let bot_col = if active {
        Color32::from_rgb(28, 108, 225)
    } else {
        Color32::from_rgb(26, 46, 128)
    };

    let bands = 10;
    let band_h = scr.height() / bands as f32;
    for i in 0..bands {
        let t = i as f32 / (bands - 1) as f32;
        let col = lerp_color(top_col, bot_col, t);
        let y0 = scr.top() + i as f32 * band_h;
        let y1 = if i + 1 == bands {
            scr.bottom()
        } else {
            y0 + band_h + 0.6
        };
        let band_rect = Rect::from_min_max(Pos2::new(scr.left(), y0), Pos2::new(scr.right(), y1));
        let cr = if i == 0 {
            CornerRadius {
                nw: 8,
                ne: 8,
                sw: 0,
                se: 0,
            }
        } else if i + 1 == bands {
            CornerRadius {
                nw: 0,
                ne: 0,
                sw: 8,
                se: 8,
            }
        } else {
            CornerRadius::ZERO
        };
        p.rect_filled(band_rect, cr, col);
    }

    // Dynamic Island pill
    let di = Rect::from_center_size(
        Pos2::new(scr.center().x, scr.top() + 5.5),
        Vec2::new(scr.width() * 0.42, 3.8),
    );
    p.rect_filled(di, CornerRadius::same(2), Color32::from_rgb(8, 10, 14));

    // Crisp Home indicator
    let hb = Rect::from_center_size(
        Pos2::new(scr.center().x, scr.bottom() - 4.0),
        Vec2::new(scr.width() * 0.45, 2.0),
    );
    p.rect_filled(
        hb,
        CornerRadius::same(1),
        Color32::from_rgba_unmultiplied(255, 255, 255, 220),
    );
}

/// Draws an authentic iOS battery icon with live percentage fill bar.
pub fn paint_ios_battery(ui: &mut Ui, percent: u8, pal: IosPalette) {
    let pct = percent.min(100);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 13.0), Sense::hover());
        let p = ui.painter();
        let body = Rect::from_min_size(rect.min, Vec2::new(23.0, 13.0));
        let outline_col = if pal.is_dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 115)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 105)
        };
        p.rect_stroke(
            body,
            CornerRadius::same(4),
            Stroke::new(1.1_f32, outline_col),
            StrokeKind::Inside,
        );
        let nub = Rect::from_min_size(
            Pos2::new(body.right() + 0.8, body.center().y - 2.6),
            Vec2::new(2.0, 5.2),
        );
        p.rect_filled(nub, CornerRadius::same(1), outline_col);

        let inner = body.shrink(2.1);
        let fill_w = (inner.width() * (pct as f32 / 100.0)).max(2.0);
        let fill_rect = Rect::from_min_size(inner.min, Vec2::new(fill_w, inner.height()));
        let fill_col = if pct <= 20 {
            pal.red
        } else if pct <= 40 {
            pal.amber
        } else {
            pal.green
        };
        p.rect_filled(fill_rect, CornerRadius::same(2), fill_col);

        ui.label(
            RichText::new(format!("{pct}%"))
                .size(12.2)
                .strong()
                .color(pal.text_secondary),
        );
    });
}

/// Compact iOS translucent badge pill (e.g., USB, Wi-Fi, Hot-Swap, OK, CHÚ Ý).
pub fn ios_badge(ui: &mut Ui, icon: Option<IosIcon>, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(
            0.9_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 115),
        ))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if let Some(ic) = icon {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(11.5), Sense::hover());
                    paint_icon(ui.painter(), r, ic, color);
                }
                ui.label(RichText::new(text).color(color).size(11.3).strong());
            });
        });
}

/// Paints the Dynamic Island pill **mathematically dead-centered** at `center_pos`
/// with auto-fitted width based on the measured text galley (never stretched or off-center!).
pub fn paint_dynamic_island_centered(
    painter: &Painter,
    center_pos: Pos2,
    busy_label: Option<&str>,
    toast: Option<(bool, &str)>,
    live_info: Option<(f32, &str)>,
    pal: IosPalette,
    time_sec: f64,
) {
    let (label, dot_col, is_spinning, border_col) = if let Some(busy) = busy_label {
        (
            truncate_chars(busy, 28),
            pal.accent,
            true,
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 175),
        )
    } else if let Some((is_err, msg)) = toast {
        let col = if is_err { pal.red } else { pal.green };
        (
            truncate_chars(msg, 30),
            col,
            false,
            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 165),
        )
    } else if let Some((fps, backend)) = live_info {
        let short_link = if backend.contains("AirPlay") {
            "AirPlay"
        } else if backend.contains("Wi-Fi") {
            "Wi-Fi"
        } else if backend.contains("USB") {
            "USB"
        } else {
            "Demo"
        };
        (
            format!("iDock · {short_link} · {fps:.0} FPS"),
            pal.green,
            false,
            Color32::from_rgba_unmultiplied(pal.green.r(), pal.green.g(), pal.green.b(), 125),
        )
    } else {
        (
            "iDock".to_string(),
            Color32::from_rgb(42, 82, 160),
            false,
            Color32::from_rgba_unmultiplied(255, 255, 255, 38),
        )
    };

    let galley = painter.layout_no_wrap(label, FontId::proportional(12.4), Color32::WHITE);
    let pad_x = 14.0;
    let icon_gap = 18.0;
    let pill_w = (galley.size().x + pad_x * 2.0 + icon_gap).clamp(112.0, 248.0);
    let pill_h = 28.0;
    let pill_rect = Rect::from_center_size(center_pos, Vec2::new(pill_w, pill_h));

    // Pitch-black OLED Dynamic Island capsule
    painter.rect(
        pill_rect,
        CornerRadius::same(14),
        Color32::from_rgb(9, 10, 14),
        Stroke::new(1.0_f32, border_col),
        StrokeKind::Inside,
    );

    // Leading status indicator (camera lens / live green dot / animated arc spinner)
    let dot_center = Pos2::new(pill_rect.left() + pad_x + 4.0, center_pos.y);
    if is_spinning {
        let base_a = (time_sec * 5.0) as f32;
        let pts: Vec<Pos2> = (0..=10)
            .map(|i| {
                let a = base_a + (i as f32 / 10.0) * (PI * 1.25);
                Pos2::new(dot_center.x + a.cos() * 4.5, dot_center.y + a.sin() * 4.5)
            })
            .collect();
        painter.add(Shape::line(pts, Stroke::new(1.6_f32, pal.accent)));
    } else if busy_label.is_none() && toast.is_none() && live_info.is_none() {
        // Subtle iPhone camera lens dot
        painter.circle_filled(dot_center, 4.4, Color32::from_rgb(20, 26, 40));
        painter.circle_filled(dot_center, 2.0, dot_col);
    } else {
        painter.circle_filled(dot_center, 3.8, dot_col);
    }

    // Crisp label centered vertically inside the remaining pill area
    let text_x = dot_center.x + 11.0;
    let text_pos = Pos2::new(text_x, center_pos.y - galley.size().y * 0.5);
    painter.galley(text_pos, galley, Color32::WHITE);
}

/// Mathematically centered Floating Pill Tab Bar docked at the bottom (iOS 26/27 style).
pub fn paint_floating_tab_bar<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: &mut T,
    items: &[(T, IosIcon, &str)],
    pal: IosPalette,
) -> bool {
    let mut changed = false;
    let item_w = 104.0;
    let item_h = 36.0;
    let gap = 4.0;
    let pad_x = 6.0;
    let pad_y = 5.0;
    let dock_w = items.len() as f32 * item_w
        + (items.len().saturating_sub(1) as f32) * gap
        + pad_x * 2.0;
    let dock_h = item_h + pad_y * 2.0;

    let (row_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), dock_h), Sense::hover());
    let dock_rect = Rect::from_center_size(row_rect.center(), Vec2::new(dock_w, dock_h));

    // Subtle elevation shadow under floating pill dock
    let shadow_rect = dock_rect.translate(Vec2::new(0.0, 2.0));
    ui.painter().rect_filled(
        shadow_rect,
        CornerRadius::same(24),
        Color32::from_rgba_unmultiplied(0, 0, 0, if pal.is_dark { 75 } else { 22 }),
    );
    ui.painter().rect(
        dock_rect,
        CornerRadius::same(24),
        pal.tab_dock_bg,
        Stroke::new(1.0_f32, pal.card_border),
        StrokeKind::Inside,
    );

    for (i, &(val, icon, label)) in items.iter().enumerate() {
        let active = *current == val;
        let x0 = dock_rect.left() + pad_x + i as f32 * (item_w + gap);
        let y0 = dock_rect.top() + pad_y;
        let btn_rect = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(item_w, item_h));
        let resp = ui.interact(btn_rect, ui.id().with(("ios_tab", i)), Sense::click());

        let p = ui.painter();
        if active {
            p.rect_filled(btn_rect, CornerRadius::same(18), pal.tab_active_pill);
        } else if resp.hovered() {
            p.rect_filled(
                btn_rect,
                CornerRadius::same(18),
                Color32::from_rgba_unmultiplied(
                    pal.text_primary.r(),
                    pal.text_primary.g(),
                    pal.text_primary.b(),
                    14,
                ),
            );
        }

        let icon_col = if active { pal.accent } else { pal.text_secondary };
        let text_col = if active {
            if pal.is_dark {
                Color32::WHITE
            } else {
                pal.accent
            }
        } else {
            pal.text_secondary
        };

        // Measure icon + text together so each tab item is centered inside its capsule!
        let galley = p.layout_no_wrap(label.to_string(), FontId::proportional(12.8), text_col);
        let ic_size = 14.5;
        let spacing = 6.0;
        let total_w = ic_size + spacing + galley.size().x;
        let start_x = btn_rect.center().x - total_w * 0.5;
        let ic_rect = Rect::from_center_size(
            Pos2::new(start_x + ic_size * 0.5, btn_rect.center().y),
            Vec2::splat(ic_size),
        );
        paint_icon(p, ic_rect, icon, icon_col);
        p.galley(
            Pos2::new(
                start_x + ic_size + spacing,
                btn_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_col,
        );

        if resp.clicked() && !active {
            *current = val;
            changed = true;
        }
    }

    changed
}

/// Crisp custom anti-aliased vector icon renderer using `egui::Painter`.
pub fn paint_icon(p: &Painter, r: Rect, kind: IosIcon, color: Color32) {
    let c = r.center();
    let w = r.width();
    let h = r.height();
    let sw = (w * 0.11).clamp(1.3_f32, 2.2_f32);
    let st = Stroke::new(sw, color);

    match kind {
        IosIcon::Home => {
            let top = Pos2::new(c.x, r.top() + h * 0.10);
            let left_eave = Pos2::new(r.left() + w * 0.10, c.y - h * 0.02);
            let right_eave = Pos2::new(r.right() - w * 0.10, c.y - h * 0.02);
            p.add(Shape::line(vec![left_eave, top, right_eave], st));
            let base = Rect::from_min_max(
                Pos2::new(r.left() + w * 0.22, c.y - h * 0.04),
                Pos2::new(r.right() - w * 0.22, r.bottom() - h * 0.12),
            );
            p.rect_stroke(base, CornerRadius::same(2), st, StrokeKind::Inside);
        }
        IosIcon::AppSwitcher => {
            let back = Rect::from_min_max(
                Pos2::new(r.left() + w * 0.08, r.top() + h * 0.14),
                Pos2::new(r.right() - w * 0.30, r.bottom() - h * 0.24),
            );
            let front = Rect::from_min_max(
                Pos2::new(r.left() + w * 0.30, r.top() + h * 0.26),
                Pos2::new(r.right() - w * 0.08, r.bottom() - h * 0.10),
            );
            p.rect_stroke(
                back,
                CornerRadius::same(3),
                Stroke::new(
                    sw * 0.9,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 150),
                ),
                StrokeKind::Inside,
            );
            p.rect_stroke(front, CornerRadius::same(3), st, StrokeKind::Inside);
        }
        IosIcon::Lock => {
            let body = Rect::from_min_max(
                Pos2::new(r.left() + w * 0.18, c.y - h * 0.02),
                Pos2::new(r.right() - w * 0.18, r.bottom() - h * 0.10),
            );
            p.rect_stroke(body, CornerRadius::same(3), st, StrokeKind::Inside);
            let shackle_r = w * 0.20;
            let sc = Pos2::new(c.x, body.top());
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = PI + (i as f32 / 10.0) * PI;
                    Pos2::new(sc.x + a.cos() * shackle_r, sc.y + a.sin() * shackle_r)
                })
                .collect();
            p.add(Shape::line(pts, st));
        }
        IosIcon::Camera => {
            let body = Rect::from_min_max(
                Pos2::new(r.left() + w * 0.10, r.top() + h * 0.24),
                Pos2::new(r.right() - w * 0.10, r.bottom() - h * 0.14),
            );
            p.rect_stroke(body, CornerRadius::same(3), st, StrokeKind::Inside);
            let top_bump = Rect::from_center_size(
                Pos2::new(c.x, body.top() - h * 0.04),
                Vec2::new(w * 0.30, h * 0.12),
            );
            p.rect_filled(top_bump, CornerRadius::same(2), color);
            p.circle_stroke(body.center(), h * 0.17, st);
        }
        IosIcon::Pin => {
            let head = Rect::from_center_size(
                Pos2::new(c.x, r.top() + h * 0.26),
                Vec2::new(w * 0.44, h * 0.28),
            );
            p.rect_stroke(head, CornerRadius::same(3), st, StrokeKind::Inside);
            p.line_segment(
                [
                    Pos2::new(r.left() + w * 0.20, c.y + h * 0.08),
                    Pos2::new(r.right() - w * 0.20, c.y + h * 0.08),
                ],
                st,
            );
            p.line_segment(
                [
                    Pos2::new(c.x, c.y + h * 0.08),
                    Pos2::new(c.x, r.bottom() - h * 0.08),
                ],
                st,
            );
        }
        IosIcon::ZoomOut => {
            p.circle_stroke(c, w * 0.42, st);
            p.line_segment(
                [Pos2::new(c.x - w * 0.20, c.y), Pos2::new(c.x + w * 0.20, c.y)],
                st,
            );
        }
        IosIcon::ZoomIn => {
            p.circle_stroke(c, w * 0.42, st);
            p.line_segment(
                [Pos2::new(c.x - w * 0.20, c.y), Pos2::new(c.x + w * 0.20, c.y)],
                st,
            );
            p.line_segment(
                [Pos2::new(c.x, c.y - h * 0.20), Pos2::new(c.x, c.y + h * 0.20)],
                st,
            );
        }
        IosIcon::Rotate => {
            // Crisp 90° phone-rotation arc with arrowhead
            let rad = w * 0.36;
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -PI * 0.72 + (i as f32 / 16.0) * (PI * 1.48);
                    Pos2::new(c.x + a.cos() * rad, c.y + a.sin() * rad)
                })
                .collect();
            p.add(Shape::line(pts, st));
            let end_a = -PI * 0.72 + PI * 1.48;
            let tip = Pos2::new(c.x + end_a.cos() * rad, c.y + end_a.sin() * rad);
            p.add(Shape::line(
                vec![
                    Pos2::new(tip.x - w * 0.04, tip.y - h * 0.22),
                    tip,
                    Pos2::new(tip.x + w * 0.20, tip.y - h * 0.04),
                ],
                st,
            ));
            // Inner tiny phone rectangle silhouette
            let inner = Rect::from_center_size(c, Vec2::new(w * 0.28, h * 0.40));
            p.rect_stroke(inner, CornerRadius::same(2), Stroke::new(sw * 0.85, color), StrokeKind::Inside);
        }
        IosIcon::Disconnect => {
            let rad = w * 0.36;
            let pts: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let a = -PI * 0.28 + (i as f32 / 18.0) * (PI * 1.56);
                    Pos2::new(c.x + a.cos() * rad, c.y + h * 0.04 + a.sin() * rad)
                })
                .collect();
            p.add(Shape::line(pts, st));
            p.line_segment(
                [
                    Pos2::new(c.x, r.top() + h * 0.08),
                    Pos2::new(c.x, c.y + h * 0.02),
                ],
                st,
            );
        }
        IosIcon::Phone => {
            let body = Rect::from_center_size(c, Vec2::new(w * 0.58, h * 0.86));
            p.rect_stroke(body, CornerRadius::same(3), st, StrokeKind::Inside);
            p.line_segment(
                [
                    Pos2::new(c.x - w * 0.12, body.bottom() - h * 0.12),
                    Pos2::new(c.x + w * 0.12, body.bottom() - h * 0.12),
                ],
                Stroke::new(sw * 0.9, color),
            );
        }
        IosIcon::ShieldCheck => {
            let pts = vec![
                Pos2::new(c.x, r.top() + h * 0.08),
                Pos2::new(r.right() - w * 0.16, r.top() + h * 0.22),
                Pos2::new(r.right() - w * 0.18, c.y + h * 0.12),
                Pos2::new(c.x, r.bottom() - h * 0.08),
                Pos2::new(r.left() + w * 0.18, c.y + h * 0.12),
                Pos2::new(r.left() + w * 0.16, r.top() + h * 0.22),
                Pos2::new(c.x, r.top() + h * 0.08),
            ];
            p.add(Shape::line(pts, st));
            p.add(Shape::line(
                vec![
                    Pos2::new(c.x - w * 0.14, c.y + h * 0.02),
                    Pos2::new(c.x - w * 0.02, c.y + h * 0.14),
                    Pos2::new(c.x + w * 0.18, c.y - h * 0.10),
                ],
                st,
            ));
        }
        IosIcon::Sliders => {
            for (idx, knob_x) in [(0.24_f32, 0.35_f32), (0.50, 0.68), (0.76, 0.42)] {
                let y = r.top() + h * idx;
                p.line_segment(
                    [
                        Pos2::new(r.left() + w * 0.12, y),
                        Pos2::new(r.right() - w * 0.12, y),
                    ],
                    st,
                );
                p.circle_filled(Pos2::new(r.left() + w * knob_x, y), sw * 1.45, color);
            }
        }
        IosIcon::Refresh => {
            let rad = w * 0.35;
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -PI * 0.15 + (i as f32 / 16.0) * (PI * 1.65);
                    Pos2::new(c.x + a.cos() * rad, c.y + a.sin() * rad)
                })
                .collect();
            p.add(Shape::line(pts, st));
            let tip = Pos2::new(
                c.x + rad * (-0.15_f32 * PI).cos(),
                c.y + rad * (-0.15_f32 * PI).sin(),
            );
            p.add(Shape::line(
                vec![
                    Pos2::new(tip.x - w * 0.18, tip.y - h * 0.04),
                    tip,
                    Pos2::new(tip.x + w * 0.02, tip.y - h * 0.20),
                ],
                st,
            ));
        }
        IosIcon::Wifi => {
            let base = Pos2::new(c.x, r.bottom() - h * 0.18);
            p.circle_filled(base, sw * 0.9, color);
            for frac in [0.30_f32, 0.56_f32] {
                let rad = w * frac;
                let pts: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let a = -PI * 0.76 + (i as f32 / 10.0) * (PI * 0.52);
                        Pos2::new(base.x + a.cos() * rad, base.y + a.sin() * rad)
                    })
                    .collect();
                p.add(Shape::line(pts, Stroke::new(sw * 0.9, color)));
            }
        }
        IosIcon::Usb => {
            p.add(Shape::line(
                vec![
                    Pos2::new(c.x + w * 0.06, r.top() + h * 0.10),
                    Pos2::new(c.x - w * 0.18, c.y + h * 0.02),
                    Pos2::new(c.x + w * 0.04, c.y + h * 0.02),
                    Pos2::new(c.x - w * 0.06, r.bottom() - h * 0.10),
                ],
                st,
            ));
        }
        IosIcon::Minimize => {
            p.line_segment(
                [
                    Pos2::new(r.left() + w * 0.16, c.y),
                    Pos2::new(r.right() - w * 0.16, c.y),
                ],
                st,
            );
        }
        IosIcon::Expand => {
            let b = r.shrink(w * 0.18);
            p.rect_stroke(b, CornerRadius::same(2), st, StrokeKind::Inside);
        }
        IosIcon::Close => {
            let d = w * 0.28;
            p.line_segment(
                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                st,
            );
            p.line_segment(
                [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                st,
            );
        }
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        255,
    )
}

fn brighten(c: Color32, delta: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r().saturating_add(delta),
        c.g().saturating_add(delta),
        c.b().saturating_add(delta),
        c.a(),
    )
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}
