use crate::hub::model::UiIntent;
use crate::ios_ui::{
    glass_card_full, ios_button, ios_hairline, ios_segmented_control, ios_switch, IosButtonStyle,
    IosIcon, IosPalette,
};
use egui::{Align, FontData, FontDefinitions, FontFamily, Layout, RichText};
use idock_core::config::{RightClickAction, UiThemeMode, VietnameseInputMode};
use idock_core::{IdockConfig, StreamingProfile};
use std::sync::Arc;
use tracing::info;

pub(super) fn draw_ios_settings_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    audio_devices: &[String],
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    // 1. AUDIO
    ui.label(
        RichText::new("ÂM THANH")
            .size(11.2)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Phát âm thanh iPhone ra loa máy tính")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            let label_color = if config.enable_audio {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            ui.label(
                RichText::new("Tự tắt loa iPhone khi kết nối")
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
            RichText::new("Tránh vọng tiếng khi nghe âm thanh qua loa máy tính.")
                .size(11.4)
                .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(RichText::new("Âm lượng").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mute_style = if config.audio_muted {
                    IosButtonStyle::Destructive
                } else {
                    IosButtonStyle::Subtle
                };
                if ios_button(
                    ui,
                    if config.audio_muted {
                        "Bật tiếng"
                    } else {
                        "Tắt tiếng"
                    },
                    Some(if config.audio_muted {
                        IosIcon::VolumeOff
                    } else {
                        IosIcon::VolumeOn
                    }),
                    mute_style,
                    None,
                    26.0,
                    pal,
                )
                .clicked()
                {
                    config.audio_muted = !config.audio_muted;
                    intents.push(UiIntent::SaveConfig);
                }
                ui.add_space(4.0);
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
                if ios_button(
                    ui,
                    "Làm mới",
                    Some(IosIcon::Refresh),
                    IosButtonStyle::Subtle,
                    None,
                    26.0,
                    pal,
                )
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

    // 2. APPEARANCE & WINDOW
    ui.add_space(14.0);
    ui.label(
        RichText::new("GIAO DIỆN & CỬA SỔ")
            .size(11.2)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.label(
            RichText::new("Giao diện")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        if ios_segmented_control(
            ui,
            "seg_theme",
            &mut config.ui_theme,
            &[(UiThemeMode::Dark, "Tối"), (UiThemeMode::Light, "Sáng")],
            32.0,
            pal,
        ) {
            intents.push(UiIntent::SaveConfig);
        }

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Ghim iPhone luôn nổi trên cùng")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.default_always_on_top, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Sao chép & dán hai chiều (Ctrl+C / V)")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_clipboard_sync, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Kích thước cửa sổ mặc định")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} px", config.default_phone_height as u32))
                        .size(12.6)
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

    // 3. CONTROLS & DISPLAY MODE
    ui.add_space(14.0);
    ui.label(
        RichText::new("ĐIỀU KHIỂN & HIỂN THỊ")
            .size(11.2)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.label(
            RichText::new("Kiểu gõ tiếng Việt")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        // Normalize legacy Pasteboard setting visually to VNI/Telex choices while keeping saved value if untouched
        if ios_segmented_control(
            ui,
            "seg_vn_input",
            &mut config.vietnamese_input_mode,
            &[
                (VietnameseInputMode::Vni, "VNI"),
                (VietnameseInputMode::Telex, "Telex"),
            ],
            32.0,
            pal,
        ) {
            intents.push(UiIntent::SaveConfig);
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Chọn khớp với kiểu gõ tiếng Việt đang bật trên iPhone.")
                .size(11.4)
                .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.label(
            RichText::new("Khi bấm chuột phải")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        if ios_segmented_control(
            ui,
            "seg_right_click",
            &mut config.right_click_action,
            &[
                (RightClickAction::EdgeSwipeBack, "Quay lại"),
                (RightClickAction::Home, "Home"),
                (RightClickAction::None, "Tắt"),
            ],
            32.0,
            pal,
        ) {
            intents.push(UiIntent::SaveConfig);
        }

        ios_hairline(ui, pal, 0.0);

        ui.label(
            RichText::new("Chế độ hiển thị")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        if ios_segmented_control(
            ui,
            "seg_profile",
            &mut config.streaming_profile,
            &[
                (StreamingProfile::Auto, "Tự động"),
                (StreamingProfile::LowLatency, "Nhanh"),
                (StreamingProfile::Balanced, "Cân bằng"),
                (StreamingProfile::HighQuality, "Êm"),
            ],
            32.0,
            pal,
        ) {
            intents.push(UiIntent::SaveConfig);
        }
        ui.add_space(4.0);
        let profile_desc = match config.streaming_profile {
            StreamingProfile::Auto => {
                "Tự nhận diện Chơi game, Xem phim hay Nhập chữ và tự thích nghi khi mạng yếu."
            }
            StreamingProfile::LowLatency => {
                "Ưu tiên phản hồi nhanh nhất khi thao tác chuột và bàn phím."
            }
            StreamingProfile::Balanced => "Cân bằng giữa hình ảnh mượt mà và độ nhạy thao tác.",
            StreamingProfile::HighQuality => {
                "Ưu tiên hình ảnh và âm thanh êm ổn định khi xem phim hoặc nghe nhạc."
            }
        };
        ui.label(
            RichText::new(profile_desc)
                .size(11.4)
                .color(pal.text_tertiary),
        );

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Khôi phục cài đặt mặc định")
                    .size(13.2)
                    .color(pal.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_button(
                    ui,
                    "Đặt lại",
                    Some(IosIcon::RotateReset),
                    IosButtonStyle::Destructive,
                    None,
                    28.0,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::ResetConfig);
                }
            });
        });
    });

    // 4. Compact 1-line About footer card
    ui.add_space(12.0);
    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(concat!("iDock v", env!("CARGO_PKG_VERSION")))
                        .size(13.2)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new("Mã nguồn mở · bởi phohoccode")
                        .size(11.4)
                        .color(pal.text_tertiary),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_button(
                    ui,
                    "GitHub",
                    Some(IosIcon::ExternalLink),
                    IosButtonStyle::Subtle,
                    None,
                    28.0,
                    pal,
                )
                .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/phohoccode/iDock",
                    ));
                }
            });
        });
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
