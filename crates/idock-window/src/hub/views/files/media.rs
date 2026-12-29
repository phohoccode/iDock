use super::media_grid::draw_media_grid;
use super::preview::draw_media_preview_card;
use crate::hub::model::{FileBridgeUiState, UiIntent};
use crate::i18n::{fmt_download_selected, strings};
use crate::ios_ui::{
    ios_badge, ios_button, ios_segmented_control, paint_icon, IosButtonStyle, IosIcon, IosPalette,
};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2,
};
use idock_core::{
    format_bytes_human, MediaFilter, MediaItem, MediaKind, MediaViewMode, ResolvedLanguage,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_media_subview(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    state: &mut FileBridgeUiState,
    all_media: &[MediaItem],
    view_mode: MediaViewMode,
    transferring: bool,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    // Inline Preview Panel (shown when user clicks any photo or video row)
    if state.preview.is_some() {
        draw_media_preview_card(ui, pal, lang, state, transferring, intents);
        ui.add_space(8.0);
    }

    // Filter Segmented Control
    if ios_segmented_control(
        ui,
        "seg_media_filter",
        &mut state.media_filter,
        &[
            (MediaFilter::All, MediaFilter::All.label(lang)),
            (MediaFilter::Photos, MediaFilter::Photos.label(lang)),
            (MediaFilter::Videos, MediaFilter::Videos.label(lang)),
        ],
        28.0,
        pal,
    ) || state.filtered_media_filter != state.media_filter
        || (state.filtered_media_indices.is_empty()
            && !all_media.is_empty()
            && state.media_filter == MediaFilter::All)
    {
        state.rebuild_filtered_media();
    }
    ui.add_space(6.0);

    let filtered_len = state.filtered_media_indices.len();
    let selected_count = state.ensure_selected_filtered_count(all_media);

    // Action Toolbar — only display Download Selected (N) when 1+ items are checked
    ui.horizontal(|ui| {
        let all_selected = filtered_len > 0 && selected_count == filtered_len;
        if ios_button(
            ui,
            if all_selected {
                s.btn_deselect_all
            } else {
                s.btn_select_all
            },
            None,
            IosButtonStyle::Subtle,
            None,
            26.0,
            pal,
        )
        .clicked()
        {
            state.toggle_select_all_filtered(all_media, !all_selected);
        }

        ui.add_space(6.0);
        let mut cur_view = view_mode;
        ui.allocate_ui(Vec2::new(124.0, 26.0), |ui| {
            if ios_segmented_control(
                ui,
                "seg_media_view_mode",
                &mut cur_view,
                &[
                    (MediaViewMode::Grid, MediaViewMode::Grid.label(lang)),
                    (MediaViewMode::List, MediaViewMode::List.label(lang)),
                ],
                26.0,
                pal,
            ) {
                intents.push(UiIntent::SetMediaViewMode(cur_view));
            }
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_enabled_ui(!transferring && filtered_len > 0, |ui| {
                if ios_button(
                    ui,
                    s.btn_backup_new_photos,
                    Some(IosIcon::Download),
                    IosButtonStyle::Primary,
                    None,
                    26.0,
                    pal,
                )
                .on_hover_text(s.tooltip_backup_new_photos)
                .clicked()
                {
                    let items: Vec<MediaItem> = state
                        .filtered_media_indices
                        .iter()
                        .filter_map(|&i| all_media.get(i).cloned())
                        .collect();
                    intents.push(UiIntent::ExportSelectedMedia {
                        items,
                        skip_existing: true,
                    });
                }
            });
            if selected_count > 0 {
                ui.add_space(6.0);
                ui.add_enabled_ui(!transferring, |ui| {
                    let lbl = fmt_download_selected(lang, selected_count);
                    if ios_button(ui, &lbl, None, IosButtonStyle::Secondary, None, 26.0, pal)
                        .clicked()
                    {
                        let chosen: Vec<MediaItem> = state
                            .filtered_media_indices
                            .iter()
                            .filter_map(|&i| all_media.get(i))
                            .filter(|m| state.selected_media.contains(&m.remote_path))
                            .cloned()
                            .collect();
                        intents.push(UiIntent::ExportSelectedMedia {
                            items: chosen,
                            skip_existing: false,
                        });
                    }
                });
            }
        });
    });
    ui.add_space(6.0);

    // Tall Virtualized Media List Card (~9-11 rows visible when preview closed; ~5-6 when preview open)
    let full_w = ui.available_width();
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width((full_w - 28.0).max(100.0));
            if filtered_len == 0 {
                ui.vertical_centered(|ui| {
                    ui.add_space(22.0);
                    ui.label(
                        RichText::new(s.files_no_media_in_filter)
                            .size(12.6)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(22.0);
                });
                return;
            }

            let list_h = if state.preview.is_some() {
                (ui.available_height() - 10.0).clamp(150.0, 220.0)
            } else {
                (ui.available_height() - 10.0).clamp(240.0, 410.0)
            };
            let active_preview_path = state.preview.as_ref().map(|p| p.item.remote_path.clone());

            match view_mode {
                MediaViewMode::Grid => draw_media_grid(
                    ui,
                    pal,
                    lang,
                    state,
                    all_media,
                    filtered_len,
                    list_h,
                    active_preview_path.as_deref(),
                    intents,
                ),
                MediaViewMode::List => draw_media_list(
                    ui,
                    pal,
                    lang,
                    state,
                    all_media,
                    filtered_len,
                    list_h,
                    active_preview_path.as_deref(),
                    intents,
                ),
            }
        });
}

pub(super) fn compact_tile_name(name: &str) -> String {
    if name.chars().count() <= 13 {
        name.to_string()
    } else {
        let mut s: String = name.chars().take(10).collect();
        s.push('…');
        s
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_media_list(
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
    let row_h = 32.0;
    egui::ScrollArea::vertical()
        .id_salt("media_list_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show_rows(ui, row_h, filtered_len, |ui, row_range| {
            for row_idx in row_range {
                let Some(&media_idx) = state.filtered_media_indices.get(row_idx) else {
                    continue;
                };
                let Some(item) = all_media.get(media_idx) else {
                    continue;
                };
                let mut checked = state.selected_media.contains(&item.remote_path);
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

                ui.horizontal(|ui| {
                    ui.set_height(row_h - 4.0);
                    if ui.checkbox(&mut checked, "").changed() {
                        if checked {
                            state.select_media_path(item.remote_path.clone());
                        } else {
                            state.deselect_media_path(&item.remote_path);
                        }
                    }
                    let (ic_rect, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                    let (ic, ic_col) = match item.kind {
                        MediaKind::Photo => (IosIcon::Image, pal.accent),
                        MediaKind::Video => (IosIcon::Film, Color32::from_rgb(191, 90, 242)),
                    };
                    paint_icon(ui.painter(), ic_rect, ic, ic_col);

                    let name_col = if is_previewing {
                        pal.accent
                    } else {
                        pal.text_primary
                    };
                    let name_resp = ui
                        .add(
                            egui::Label::new(RichText::new(&item.name).size(12.5).color(name_col))
                                .sense(Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(s.files_click_to_preview);
                    if name_resp.clicked() {
                        intents.push(UiIntent::PreviewMedia(item.clone()));
                    }
                    if already_local {
                        ios_badge(ui, None, s.files_saved_badge, pal.green);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if item.size_bytes > 0 {
                            ui.label(
                                RichText::new(format_bytes_human(item.size_bytes))
                                    .size(11.4)
                                    .strong()
                                    .color(pal.text_secondary),
                            );
                        } else {
                            ui.label(RichText::new("—").size(11.4).color(pal.text_tertiary));
                        }
                        if !item.modified_label.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(&item.modified_label)
                                    .size(11.1)
                                    .color(pal.text_tertiary),
                            );
                        }
                    });
                });
            }
        });
}
