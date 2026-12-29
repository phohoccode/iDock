use super::media::compact_tile_name;
use crate::hub::model::{FileBridgeUiState, UiIntent};
use crate::i18n::strings;
use crate::ios_ui::{paint_icon, IosIcon, IosPalette};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use idock_core::{format_bytes_human, MediaItem, MediaKind, ResolvedLanguage};
use std::time::{Duration, Instant};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_media_grid(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    state: &mut FileBridgeUiState,
    all_media: &[MediaItem],
    filtered_len: usize,
    list_h: f32,
    active_preview_path: Option<&str>,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    state.upload_pending_thumbs(ui.ctx());
    state.thumb_wanted.clear();

    const COLS: usize = 4;
    const GAP: f32 = 8.0;
    let avail_w = (ui.available_width() - 10.0).max(200.0);
    let tile_size = ((avail_w - GAP * (COLS as f32 - 1.0)) / COLS as f32)
        .floor()
        .clamp(84.0, 124.0);
    let row_h = tile_size + GAP;
    let total_rows = filtered_len.div_ceil(COLS);
    let any_selected = !state.selected_media.is_empty();

    let mut any_in_flight_visible = false;
    let mut visible_range = state.thumb_visible_range;

    egui::ScrollArea::vertical()
        .id_salt("media_grid_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show_rows(ui, row_h, total_rows, |ui, row_range| {
            visible_range = (row_range.start, row_range.end);
            for grid_row in row_range {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for col in 0..COLS {
                        let flat_idx = grid_row * COLS + col;
                        let Some(&media_idx) = state.filtered_media_indices.get(flat_idx) else {
                            break;
                        };
                        let Some(item) = all_media.get(media_idx) else {
                            continue;
                        };

                        if state.thumb_in_flight.contains(&item.remote_path) {
                            any_in_flight_visible = true;
                        } else if !state.thumb_textures.contains_key(&item.remote_path)
                            && state.thumb_wanted.len() < 20
                        {
                            // Queue visible uncached tiles for lazy background loading
                            state.thumb_wanted.push(item.remote_path.clone());
                        }

                        let checked = state.selected_media.contains(&item.remote_path);
                        let already_local = state
                            .local_exported_files
                            .get(&item.name)
                            .map(|&sz| {
                                if item.size_bytes > 0 {
                                    sz == item.size_bytes
                                } else {
                                    sz > 0
                                }
                            })
                            .unwrap_or(false);
                        let is_previewing = active_preview_path == Some(item.remote_path.as_str());

                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(tile_size), Sense::click());
                        let hovered = resp.hovered();
                        if hovered {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }

                        let tile_r = CornerRadius::same(12);
                        let tile_bg = if pal.is_dark {
                            Color32::from_rgb(24, 27, 36)
                        } else {
                            Color32::from_rgb(236, 239, 246)
                        };
                        ui.painter().rect_filled(rect, tile_r, tile_bg);

                        // Paint decoded square thumbnail (touching LRU recency) OR clean placeholder/fallback
                        let tex_state = state
                            .thumb_textures
                            .get(&item.remote_path)
                            .map(|opt| opt.as_ref().map(|t| t.id()));
                        match tex_state {
                            Some(Some(tid)) => {
                                state.touch_thumb_lru(&item.remote_path);
                                egui::Image::new(egui::load::SizedTexture::new(
                                    tid,
                                    Vec2::splat(tile_size),
                                ))
                                .corner_radius(tile_r)
                                .paint_at(ui, rect);
                            }
                            Some(None) => {
                                // Confirmed no pre-generated thumbnail on iPhone -> clean icon + short name
                                let (ic, ic_col) = match item.kind {
                                    MediaKind::Photo => (IosIcon::Image, pal.accent),
                                    MediaKind::Video => {
                                        (IosIcon::Film, Color32::from_rgb(191, 90, 242))
                                    }
                                };
                                let ic_rect = Rect::from_center_size(
                                    Pos2::new(rect.center().x, rect.center().y - 10.0),
                                    Vec2::splat(24.0),
                                );
                                paint_icon(ui.painter(), ic_rect, ic, ic_col);
                                let short = compact_tile_name(&item.name);
                                ui.painter().text(
                                    Pos2::new(rect.center().x, rect.center().y + 14.0),
                                    Align2::CENTER_CENTER,
                                    short,
                                    FontId::proportional(10.0),
                                    pal.text_secondary,
                                );
                            }
                            None => {
                                // Loading shimmer placeholder
                                let ic = match item.kind {
                                    MediaKind::Photo => IosIcon::Image,
                                    MediaKind::Video => IosIcon::Film,
                                };
                                let ic_rect =
                                    Rect::from_center_size(rect.center(), Vec2::splat(22.0));
                                paint_icon(
                                    ui.painter(),
                                    ic_rect,
                                    ic,
                                    Color32::from_rgba_unmultiplied(
                                        pal.text_tertiary.r(),
                                        pal.text_tertiary.g(),
                                        pal.text_tertiary.b(),
                                        120,
                                    ),
                                );
                            }
                        }

                        // Subtle bottom metadata pill (Video icon + file size)
                        if item.kind == MediaKind::Video || item.size_bytes > 0 {
                            let strip = Rect::from_min_max(
                                Pos2::new(rect.left() + 4.0, rect.bottom() - 21.0),
                                Pos2::new(rect.right() - 4.0, rect.bottom() - 4.0),
                            );
                            ui.painter().rect_filled(
                                strip,
                                CornerRadius::same(7),
                                Color32::from_rgba_unmultiplied(10, 12, 18, 155),
                            );
                            if item.kind == MediaKind::Video {
                                let v_rect = Rect::from_center_size(
                                    Pos2::new(strip.left() + 10.0, strip.center().y),
                                    Vec2::splat(11.0),
                                );
                                paint_icon(ui.painter(), v_rect, IosIcon::Film, Color32::WHITE);
                            }
                            if item.size_bytes > 0 {
                                ui.painter().text(
                                    Pos2::new(strip.right() - 5.0, strip.center().y),
                                    Align2::RIGHT_CENTER,
                                    format_bytes_human(item.size_bytes),
                                    FontId::proportional(9.8),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 235),
                                );
                            }
                        }

                        // Top-right green dot when already exported locally
                        if already_local {
                            let dot_center = Pos2::new(rect.right() - 10.0, rect.top() + 10.0);
                            ui.painter().circle_filled(dot_center, 5.2, Color32::WHITE);
                            ui.painter().circle_filled(dot_center, 3.8, pal.green);
                        }

                        // Top-left Apple Photos selection ring / checkmark
                        let check_hit = Rect::from_min_size(rect.left_top(), Vec2::splat(28.0));
                        let check_center = Pos2::new(rect.left() + 13.0, rect.top() + 13.0);
                        if checked {
                            ui.painter().circle_filled(check_center, 9.0, pal.accent);
                            ui.painter().circle_stroke(
                                check_center,
                                9.0,
                                Stroke::new(1.2_f32, Color32::WHITE),
                            );
                            paint_icon(
                                ui.painter(),
                                Rect::from_center_size(check_center, Vec2::splat(11.0)),
                                IosIcon::Check,
                                Color32::WHITE,
                            );
                        } else if hovered || any_selected {
                            ui.painter().circle_filled(
                                check_center,
                                8.5,
                                Color32::from_rgba_unmultiplied(15, 18, 26, 110),
                            );
                            ui.painter().circle_stroke(
                                check_center,
                                8.5,
                                Stroke::new(
                                    1.2_f32,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 220),
                                ),
                            );
                        }

                        // Border stroke (vivid blue when selected/previewing)
                        let (stroke_w, stroke_col) = if checked || is_previewing {
                            (2.2_f32, pal.accent)
                        } else if hovered {
                            (1.2_f32, pal.shell_border)
                        } else {
                            (0.8_f32, pal.card_border)
                        };
                        ui.painter().rect_stroke(
                            rect,
                            tile_r,
                            Stroke::new(stroke_w, stroke_col),
                            StrokeKind::Inside,
                        );

                        // Click handling: top-left circle toggles multi-select; center opens preview
                        if resp.clicked() {
                            let clicked_check = resp
                                .interact_pointer_pos()
                                .map(|pos| check_hit.contains(pos))
                                .unwrap_or(false);
                            if clicked_check {
                                if checked {
                                    state.deselect_media_path(&item.remote_path);
                                } else {
                                    state.select_media_path(item.remote_path.clone());
                                }
                            } else {
                                intents.push(UiIntent::PreviewMedia(item.clone()));
                            }
                        }

                        let mut tip = item.name.clone();
                        if !item.modified_label.is_empty() {
                            tip.push_str(" · ");
                            tip.push_str(&item.modified_label);
                        }
                        if item.size_bytes > 0 {
                            tip.push_str(" · ");
                            tip.push_str(&format_bytes_human(item.size_bytes));
                        }
                        if already_local {
                            tip.push_str(&format!(" ({})", s.files_saved_badge));
                        }
                        tip.push_str(s.files_grid_tip_hint);
                        resp.on_hover_text(tip);
                    }
                });
                ui.add_space(GAP * 0.5);
            }
        });

    if visible_range != state.thumb_visible_range {
        state.thumb_visible_range = visible_range;
        state.thumb_last_scroll_at = Some(Instant::now());
    }
    if state.thumb_worker_busy && !any_in_flight_visible && !state.thumb_wanted.is_empty() {
        state.thumb_viewport_stale = true;
    }
    if !state.thumb_wanted.is_empty() {
        if let Some(last_scroll) = state.thumb_last_scroll_at {
            if last_scroll.elapsed() < Duration::from_millis(100) {
                ui.ctx().request_repaint_after(Duration::from_millis(20));
            }
        }
    }
}
