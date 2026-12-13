use crate::hub::model::UiIntent;
use crate::ios_ui::{
    glass_card_full, ios_hairline, ios_pill_button, ios_split_row, ios_switch, IosPalette,
};
use egui::{Align, Color32, FontData, FontDefinitions, FontFamily, Layout, RichText, Sense};
use idock_core::config::{RightClickAction, UiThemeMode, VietnameseInputMode};
use idock_core::IdockConfig;
use std::sync::Arc;
use tracing::info;

pub(super) fn draw_ios_settings_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    audio_devices: &[String],
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    ui.label(
        RichText::new("ÂM THANH")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Phát âm thanh iPhone ra loa PC")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });
        if !ffmpeg_available {
            ui.add_space(3.0);
            ui.label(
                RichText::new("Cần cài FFmpeg để phát âm thanh (video & điều khiển vẫn hoạt động bình thường)")
                    .size(11.4)
                    .color(pal.amber),
            );
        }

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            let label_color = if config.enable_audio {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            ui.label(
                RichText::new("Tự động tắt loa iPhone khi kết nối")
                    .size(13.5)
                    .color(label_color),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.auto_mute_iphone_on_connect, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "Hạ loa iPhone về 0% khi phát ra loa PC để tránh vọng tiếng (giữ yên tĩnh khi ngắt kết nối; tự mở lại nếu tắt loa PC).",
            )
            .size(11.2)
            .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(RichText::new("Âm lượng").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mute_bg = if config.audio_muted {
                    pal.red.linear_multiply(0.22)
                } else {
                    pal.tile_bg
                };
                let mute_fg = if config.audio_muted {
                    pal.red
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(
                    ui,
                    if config.audio_muted {
                        "Đang tắt tiếng"
                    } else {
                        "Tắt tiếng"
                    },
                    mute_bg,
                    mute_fg,
                    92.0,
                    24.0,
                )
                .clicked()
                {
                    config.audio_muted = !config.audio_muted;
                    intents.push(UiIntent::SaveConfig);
                }
                ui.label(
                    RichText::new(format!("{}%", (config.audio_volume * 100.0).round() as u32))
                        .size(12.6)
                        .color(pal.accent)
                        .strong(),
                );
            });
        });
        ui.add_space(6.0);
        let mut vol_pct = (config.audio_volume * 100.0).round() as u32;
        let vol_track_w = (ui.available_width() - 8.0).max(140.0);
        let vol_resp = ui
            .scope(|ui| {
                ui.spacing_mut().slider_width = vol_track_w;
                ui.add(
                    egui::Slider::new(&mut vol_pct, 0..=100)
                        .show_value(false)
                        .trailing_fill(true),
                )
            })
            .inner;
        if vol_resp.changed() {
            config.audio_volume = (vol_pct as f32 / 100.0).clamp(0.0, 1.0);
            if config.audio_volume > 0.0 && config.audio_muted {
                config.audio_muted = false;
            }
        }
        if vol_resp.drag_stopped() {
            intents.push(UiIntent::SaveConfig);
        }

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Loa đầu ra")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_pill_button(ui, "Làm mới", pal.tile_bg, pal.text_secondary, 66.0, 24.0)
                    .clicked()
                {
                    intents.push(UiIntent::RefreshAudioDevices);
                }
            });
        });
        ui.add_space(6.0);
        let current_dev_label = config
            .audio_output_device
            .as_deref()
            .unwrap_or("Mặc định hệ thống");
        egui::ComboBox::from_id_salt("idock_audio_output_device")
            .width(ui.available_width())
            .selected_text(current_dev_label)
            .show_ui(ui, |ui| {
                let is_def = config.audio_output_device.is_none();
                if ui.selectable_label(is_def, "Mặc định hệ thống").clicked() {
                    config.audio_output_device = None;
                    intents.push(UiIntent::SaveConfig);
                }
                for dev in audio_devices {
                    let selected = config.audio_output_device.as_deref() == Some(dev.as_str());
                    if ui.selectable_label(selected, dev).clicked() {
                        config.audio_output_device = Some(dev.clone());
                        intents.push(UiIntent::SaveConfig);
                    }
                }
            });
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("GIAO DIỆN & HIỂN THỊ")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        // Theme segmented pill (iOS Dark Liquid Glass / iOS Light)
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Giao diện")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let light_bg = if config.ui_theme == UiThemeMode::Light {
                    pal.accent
                } else {
                    pal.tile_bg
                };
                let light_fg = if config.ui_theme == UiThemeMode::Light {
                    Color32::WHITE
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(ui, "Sáng", light_bg, light_fg, 66.0, 26.0).clicked() {
                    config.ui_theme = UiThemeMode::Light;
                    intents.push(UiIntent::SaveConfig);
                }

                let dark_bg = if config.ui_theme == UiThemeMode::Dark {
                    pal.accent
                } else {
                    pal.tile_bg
                };
                let dark_fg = if config.ui_theme == UiThemeMode::Dark {
                    Color32::WHITE
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(ui, "Tối", dark_bg, dark_fg, 66.0, 26.0).clicked() {
                    config.ui_theme = UiThemeMode::Dark;
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Always on top iOS Switch
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Ghim iPhone luôn nổi trên cùng")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.default_always_on_top, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Clipboard sync iOS Switch
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Đồng bộ Clipboard Ctrl+C / V")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_clipboard_sync, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Default iPhone Height Slider
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Chiều cao khung iPhone mặc định")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} px", config.default_phone_height as u32))
                        .size(12.8)
                        .color(pal.accent)
                        .strong(),
                );
            });
        });
        ui.add_space(6.0);
        let height_track_w = (ui.available_width() - 8.0).max(140.0);
        if ui
            .scope(|ui| {
                ui.spacing_mut().slider_width = height_track_w;
                ui.add(
                    egui::Slider::new(&mut config.default_phone_height, 560.0..=1100.0)
                        .step_by(10.0)
                        .show_value(false)
                        .trailing_fill(true),
                )
            })
            .inner
            .drag_stopped()
        {
            intents.push(UiIntent::SaveConfig);
        }
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("ĐIỀU KHIỂN & HIỆU NĂNG")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.label(
            RichText::new("Kiểu gõ tiếng Việt (bàn phím iPhone)")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (val, lbl) in [
                (VietnameseInputMode::Vni, "VNI"),
                (VietnameseInputMode::Telex, "Telex"),
                (VietnameseInputMode::Pasteboard, "Pasteboard"),
            ] {
                let active = config.vietnamese_input_mode == val;
                if ios_pill_button(
                    ui,
                    lbl,
                    if active { pal.accent } else { pal.tile_bg },
                    if active {
                        Color32::WHITE
                    } else {
                        pal.text_secondary
                    },
                    86.0,
                    28.0,
                )
                .clicked()
                {
                    config.vietnamese_input_mode = val;
                    intents.push(UiIntent::SaveConfig);
                }
            }
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(
                "VNI (mặc định) khớp bàn phím cứng Tiếng Việt trên iOS, không hiện hộp thoại dán. Đổi sang Telex nếu iPhone cài bàn phím Telex.",
            )
            .size(11.2)
            .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.label(
            RichText::new("Hành động khi bấm Chuột phải")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (val, lbl) in [
                (RightClickAction::EdgeSwipeBack, "Quay lại"),
                (RightClickAction::Home, "Home"),
                (RightClickAction::None, "Tắt"),
            ] {
                let active = config.right_click_action == val;
                if ios_pill_button(
                    ui,
                    lbl,
                    if active { pal.accent } else { pal.tile_bg },
                    if active {
                        Color32::WHITE
                    } else {
                        pal.text_secondary
                    },
                    82.0,
                    28.0,
                )
                .clicked()
                {
                    config.right_click_action = val;
                    intents.push(UiIntent::SaveConfig);
                }
            }
        });

        ios_hairline(ui, pal, 0.0);

        ui.label(
            RichText::new("Chế độ hiển thị")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for prof in [
                idock_core::StreamingProfile::Auto,
                idock_core::StreamingProfile::LowLatency,
                idock_core::StreamingProfile::Balanced,
                idock_core::StreamingProfile::HighQuality,
            ] {
                let active = config.streaming_profile == prof;
                if ios_pill_button(
                    ui,
                    prof.label_vi(),
                    if active { pal.accent } else { pal.tile_bg },
                    if active {
                        Color32::WHITE
                    } else {
                        pal.text_secondary
                    },
                    84.0,
                    26.0,
                )
                .clicked()
                {
                    config.streaming_profile = prof;
                    intents.push(UiIntent::SaveConfig);
                }
            }
        });
        ui.add_space(4.0);
        let profile_desc = match config.streaming_profile {
            idock_core::StreamingProfile::Auto => {
                "Mặc định thông minh: tự thích nghi mạng, GPU, bộ đệm và nhận diện Game / Xem phim / Nhập chữ."
            }
            idock_core::StreamingProfile::LowLatency => {
                "Ưu tiên phản hồi nhanh nhất khi thao tác chuột và phím."
            }
            idock_core::StreamingProfile::Balanced => {
                "Cân bằng giữa hình ảnh mượt mà và độ trễ thấp."
            }
            idock_core::StreamingProfile::HighQuality => "Ưu tiên độ nét và độ ổn định hình ảnh.",
        };
        ui.label(
            RichText::new(profile_desc)
                .size(11.4)
                .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Tốc độ khung hình")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Capability-gated 90 FPS indicator (honest read-only state: iOS caps CoreDevice & AirPlay at 60 FPS)
                let _ = ios_pill_button(
                    ui,
                    "90 FPS (Khóa iOS)",
                    pal.tile_bg.linear_multiply(0.55),
                    pal.text_tertiary,
                    112.0,
                    26.0,
                )
                .on_hover_text(
                    "iOS khóa luồng nguồn CoreDevice & AirPlay tối đa 60 FPS ngay cả trên iPhone ProMotion 120 Hz. Dùng CLI --fps 90 để kiểm chứng fallback.",
                );
                for (fps, lbl) in [(60u32, "60 FPS"), (30u32, "30 FPS")] {
                    let active = config.target_fps == fps;
                    if ios_pill_button(
                        ui,
                        lbl,
                        if active { pal.accent } else { pal.tile_bg },
                        if active {
                            Color32::WHITE
                        } else {
                            pal.text_secondary
                        },
                        66.0,
                        26.0,
                    )
                    .clicked()
                    {
                        config.target_fps = fps;
                        intents.push(UiIntent::SaveConfig);
                    }
                }
            });
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(
                "60 FPS (Ổn định) là mức tối đa iOS hỗ trợ qua CoreDevice & AirPlay; không giả lập 90 FPS bằng nội suy khung hình. Bấm Ctrl+Shift+F trên cửa sổ iPhone để bật/tắt HUD FPS.",
            )
            .size(11.1)
            .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Khôi phục cấu hình gốc")
                    .size(13.2)
                    .color(pal.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_pill_button(ui, "Đặt lại", pal.tile_bg, pal.red, 76.0, 26.0).clicked() {
                    intents.push(UiIntent::ResetConfig);
                }
            });
        });
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("GIỚI THIỆU")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ứng dụng").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(concat!("iDock v", env!("CARGO_PKG_VERSION")))
                        .size(13.0)
                        .color(pal.text_secondary),
                );
            });
        });
        ios_hairline(ui, pal, 0.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tác giả").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let resp = ui
                    .add(
                        egui::Label::new(
                            RichText::new("phohoccode")
                                .size(13.4)
                                .strong()
                                .color(pal.accent),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text("Mở GitHub của phohoccode");
                if resp.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/phohoccode/iDock",
                    ));
                }
            });
        });
        ios_hairline(ui, pal, 0.0);
        ios_split_row(
            ui,
            82.0,
            14.0,
            |ui| {
                ui.label(
                    RichText::new("Mã nguồn mở")
                        .size(13.5)
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new("github.com/phohoccode/iDock · MIT / Apache-2.0")
                        .size(11.6)
                        .color(pal.text_secondary),
                );
            },
            |ui| {
                ui.add_space(4.0);
                if ios_pill_button(ui, "GitHub", pal.tile_bg, pal.accent, 78.0, 26.0).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/phohoccode/iDock",
                    ));
                }
            },
        );
    });
}

/// Loads native Windows Segoe UI font (for Vietnamese glyphs) AND the bundled official
/// Lucide Icons v1.89 TTF font into a dedicated `"lucide"` FontFamily.
pub(crate) fn configure_vietnamese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Register official Lucide Icons font family (always embedded — zero external files)
    fonts.font_data.insert(
        "lucide_icons".to_owned(),
        Arc::new(FontData::from_static(lucide_icons::LUCIDE_FONT_BYTES)),
    );
    fonts
        .families
        .entry(FontFamily::Name("lucide".into()))
        .or_default()
        .insert(0, "lucide_icons".to_owned());

    let fonts_dir = idock_core::platform_paths::system_fonts_dir();
    let candidates = [
        fonts_dir.join("segoeui.ttf"),
        fonts_dir.join("arial.ttf"),
        fonts_dir.join("tahoma.ttf"),
        fonts_dir.join("DejaVuSans.ttf"),
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(&path) {
            fonts.font_data.insert(
                "vietnamese_ui".to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "vietnamese_ui".to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push("vietnamese_ui".to_owned());
            info!(
                "Loaded native Vietnamese UI font from {} + bundled Lucide Icons TTF",
                path.display()
            );
            break;
        }
    }
    ctx.set_fonts(fonts);
}
