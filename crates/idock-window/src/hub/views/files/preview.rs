use crate::hub::model::{FileBridgeUiState, UiIntent};
use crate::i18n::strings;
use crate::ios_ui::{glass_card_full, ios_badge, ios_button, IosButtonStyle, IosIcon, IosPalette};
use egui::{Align, Color32, CornerRadius, Frame, Layout, RichText, Stroke, Vec2};
use idock_core::{format_bytes_human, MediaKind, ResolvedLanguage};

pub(super) fn draw_media_preview_card(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    state: &mut FileBridgeUiState,
    transferring: bool,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    let Some(preview) = state.preview.as_mut() else {
        return;
    };

    // Upload freshly decoded RGBA bytes into an egui GPU texture once
    if let Some((w, h, rgba)) = preview.pending_rgba.take() {
        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        let tex = ui.ctx().load_texture(
            format!("idock_preview_{}", preview.item.remote_path),
            img,
            egui::TextureOptions::LINEAR,
        );
        preview.texture = Some(tex);
    }

    let item = preview.item.clone();
    let loading = preview.loading;
    let opening_ext = preview.opening_external;
    let err_text = preview.error.clone();
    let tex_info = preview.texture.as_ref().map(|t| (t.id(), t.size_vec2()));

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            let (ic, col) = match item.kind {
                MediaKind::Photo => (IosIcon::Image, pal.accent),
                MediaKind::Video => (IosIcon::Film, Color32::from_rgb(191, 90, 242)),
            };
            ios_badge(ui, Some(ic), item.kind.label(lang), col);
            ui.label(
                RichText::new(&item.name)
                    .size(12.6)
                    .strong()
                    .color(pal.text_primary),
            );
            let meta_line = if item.size_bytes > 0 && !item.modified_label.is_empty() {
                format!(
                    "{} · {}",
                    format_bytes_human(item.size_bytes),
                    item.modified_label
                )
            } else if item.size_bytes > 0 {
                format_bytes_human(item.size_bytes)
            } else {
                String::new()
            };
            if !meta_line.is_empty() {
                ui.label(RichText::new(meta_line).size(11.2).color(pal.text_tertiary));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_button(
                    ui,
                    s.btn_close,
                    None,
                    IosButtonStyle::Subtle,
                    None,
                    22.0,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::ClosePreview);
                }
            });
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            // Left: Preview Thumbnail Box
            let box_size = Vec2::new(176.0, 128.0);
            Frame::new()
                .fill(if pal.is_dark {
                    Color32::from_rgb(14, 16, 22)
                } else {
                    Color32::from_rgb(236, 239, 246)
                })
                .stroke(Stroke::new(1.0_f32, pal.card_border))
                .corner_radius(CornerRadius::same(12))
                .show(ui, |ui| {
                    ui.set_min_size(box_size);
                    ui.set_max_size(box_size);
                    ui.centered_and_justified(|ui| {
                        if loading {
                            ui.add(egui::Spinner::new().size(20.0).color(pal.accent));
                        } else if let Some((tid, orig_sz)) = tex_info {
                            let scale = (box_size.x / orig_sz.x)
                                .min(box_size.y / orig_sz.y)
                                .min(1.0);
                            let draw_sz = orig_sz * scale;
                            ui.add(
                                egui::Image::new(egui::load::SizedTexture::new(tid, draw_sz))
                                    .corner_radius(CornerRadius::same(10)),
                            );
                        } else {
                            ui.label(
                                RichText::new(s.preview_open_with_windows)
                                    .size(11.2)
                                    .color(pal.text_tertiary),
                            );
                        }
                    });
                });

            ui.add_space(10.0);

            // Right: Info & Actions
            ui.vertical(|ui| {
                if let Some(ref err) = err_text {
                    ui.label(RichText::new(err).size(11.4).color(pal.amber));
                    ui.add_space(6.0);
                } else if item.kind == MediaKind::Video {
                    ui.label(
                        RichText::new(s.preview_video_note)
                            .size(11.4)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(6.0);
                } else {
                    ui.label(
                        RichText::new(s.preview_photo_note)
                            .size(11.4)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(6.0);
                }

                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!transferring, |ui| {
                        if ios_button(
                            ui,
                            s.btn_download,
                            Some(IosIcon::Download),
                            IosButtonStyle::Primary,
                            None,
                            28.0,
                            pal,
                        )
                        .clicked()
                        {
                            intents.push(UiIntent::ExportSelectedMedia {
                                items: vec![item.clone()],
                                skip_existing: false,
                            });
                        }
                    });
                    ui.add_space(6.0);
                    if opening_ext {
                        ui.add(egui::Spinner::new().size(15.0).color(pal.accent));
                        ui.label(
                            RichText::new(s.preview_opening)
                                .size(11.5)
                                .color(pal.text_secondary),
                        );
                    } else if ios_button(
                        ui,
                        s.btn_open_external,
                        Some(IosIcon::ExternalLink),
                        IosButtonStyle::Secondary,
                        None,
                        28.0,
                        pal,
                    )
                    .on_hover_text(s.tooltip_open_external)
                    .clicked()
                    {
                        intents.push(UiIntent::OpenMediaExternal(item));
                    }
                });
            });
        });
    });
}
