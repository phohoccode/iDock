use super::icons::{paint_icon, IosIcon};
use super::theme::{brighten, lerp_color, IosPalette};
use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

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
        [
            Pos2::new(rect.left() + inset_left, y),
            Pos2::new(rect.right(), y),
        ],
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
    ui.painter()
        .rect_filled(rect, CornerRadius::same(r as u8), bg);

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
    let fill = if resp.hovered() { brighten(bg, 14) } else { bg };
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
    p.circle_stroke(
        rect.center(),
        size * 0.5,
        Stroke::new(0.8_f32, pal.card_border),
    );
    paint_icon(p, rect.shrink(size * 0.24), icon, icon_col);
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
            if hovered {
                pal.accent_hover
            } else {
                pal.accent
            },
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
            if hovered {
                pal.shell_border
            } else {
                pal.card_border
            },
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
