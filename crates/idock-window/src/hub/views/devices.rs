use crate::hub::model::{HubMirrorRequest, MergedDevice, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_control_tile, ios_hairline, ios_pill_button, ios_split_row,
    ios_switch, is_transient_backend, paint_ios_battery, paint_ios_settings_icon,
    paint_iphone_hero_widget, IosIcon, IosPalette,
};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Vec2};
use idock_core::{ConnectionType, HardwareButton, IdockConfig};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_ios_devices_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    devices: &[MergedDevice],
    is_busy: bool,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    live_snap: Option<&idock_core::TelemetrySnapshot>,
    recovery_note: Option<&str>,
    connect_error: Option<&idock_core::LocalizedError>,
    can_retry_wifi: bool,
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    // 1. Hero Device Card(s) — cleanly merged by UDID (no duplicate Phở USB + Wi-Fi cards!)
    if devices.is_empty() {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                paint_iphone_hero_widget(ui, Vec2::new(46.0, 84.0), false);
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Chưa tìm thấy iPhone")
                        .size(16.5)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("Cắm cáp USB hoặc dùng chung Wi-Fi để kết nối tự động")
                        .size(12.5)
                        .color(pal.text_secondary),
                );
                ui.add_space(10.0);
                let airplay_live = phone_live
                    .map(|(_, _, _, _, backend, _, _)| backend.contains("AirPlay"))
                    .unwrap_or(false);
                if airplay_live {
                    if ios_pill_button(
                        ui,
                        "Đang mở AirPlay · Ngắt",
                        Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 46),
                        pal.red,
                        186.0,
                        34.0,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::StopMirror);
                    }
                } else if ios_pill_button(
                    ui,
                    "Chỉ xem (AirPlay)",
                    pal.accent,
                    Color32::WHITE,
                    168.0,
                    34.0,
                )
                .on_hover_text("Chiếu màn hình qua AirPlay — KHÔNG cần bật Chế độ nhà phát triển")
                .clicked()
                {
                    intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                }
                ui.add_space(4.0);
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new("HƯỚNG DẪN LẦN ĐẦU")
                .size(11.5)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new("Chỉ xem màn hình (không cần Chế độ nhà phát triển):")
                    .size(12.6)
                    .strong()
                    .color(pal.green),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new("Bấm Chỉ xem (AirPlay) ở trên → mở Trung tâm điều khiển trên iPhone → Phản chiếu màn hình → chọn iDock Desktop.")
                    .size(12.2)
                    .color(pal.text_secondary),
            );
            ios_hairline(ui, pal, 0.0);
            ui.label(
                RichText::new("Điều khiển bằng chuột & bàn phím (chỉ lúc này mới cần bật Chế độ nhà phát triển):")
                    .size(12.6)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("1. Cài Apple Devices (Microsoft Store), cắm cáp USB & bấm Tin cậy trên iPhone.")
                    .size(12.2)
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("2. Bật Chế độ nhà phát triển (1 lần duy nhất): Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển → Bật rồi khởi động lại iPhone.")
                    .size(12.2)
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Mẹo khi iPhone bị ẩn mục này: Apple ẩn mặc định trên máy mới — cắm cáp USB rồi bấm Hiện mục bị ẩn ở bên dưới (không cần cài Xcode).")
                    .size(12.0)
                    .color(pal.amber),
            );
        });
        ui.add_space(12.0);
    } else {
        for dev in devices {
            let is_live = phone_live.is_some();
            let live_backend = phone_live
                .map(|(_, _, _, _, backend, _, _)| backend.as_str())
                .unwrap_or("");
            let live_transient = is_transient_backend(live_backend);
            let live_is_usb = is_live && !live_transient && live_backend.contains("USB");
            let live_is_wifi = is_live && !live_transient && live_backend.contains("Wi-Fi");
            let live_is_airplay = is_live && !live_transient && live_backend.contains("AirPlay");

            // Compact 2-row iOS Hero Device Card (~58px content height, live-synced transport badge)
            let full_w = ui.available_width();
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0_f32, pal.card_border))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_min_width((full_w - 28.0).max(100.0));
                    let card_w = ui.available_width();
                    let hero_w = 34.0;
                    let card_h = 58.0;
                    let right_w = 84.0;
                    let gap = 11.0;
                    let mid_w = (card_w - hero_w - right_w - gap * 2.0).max(120.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;

                        // Left: Compact Titanium iPhone Pro thumbnail
                        paint_iphone_hero_widget(ui, Vec2::new(hero_w, card_h), is_live);

                        // Middle: Clean 2-row layout (Row 1: Name + Battery + Live Transport Badge; Row 2: Model · iOS · Hot-Swap)
                        ui.allocate_ui(Vec2::new(mid_w, card_h), |ui| {
                            ui.set_min_width(mid_w);
                            ui.vertical(|ui| {
                                ui.add_space(5.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(
                                        RichText::new(&dev.name)
                                            .size(16.8)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    if let Some(bat) = dev.battery_percent {
                                        paint_ios_battery(ui, bat, pal);
                                    }
                                    // Live-synced active transport badge (always matches Dynamic Island & active stream!)
                                    if is_live {
                                        if live_is_usb {
                                            ios_badge(ui, Some(IosIcon::Usb), "USB", pal.accent);
                                        } else if live_is_wifi {
                                            ios_badge(ui, Some(IosIcon::Wifi), "Wi-Fi", pal.green);
                                        } else if live_is_airplay {
                                            ios_badge(
                                                ui,
                                                Some(IosIcon::AirPlay),
                                                "AirPlay",
                                                pal.accent,
                                            );
                                        }
                                    } else {
                                        if dev.has_usb {
                                            ios_badge(ui, Some(IosIcon::Usb), "USB", pal.accent);
                                        }
                                        if dev.has_wifi {
                                            ios_badge(ui, Some(IosIcon::Wifi), "Wi-Fi", pal.green);
                                        }
                                    }
                                });
                                ui.add_space(4.0);
                                let subtitle = if (dev.has_usb && dev.has_wifi)
                                    || (live_is_usb && dev.wifi_paired)
                                    || (live_is_wifi && dev.has_usb)
                                {
                                    format!("{} · iOS {} · Hot-Swap", dev.model, dev.ios_version)
                                } else {
                                    format!("{} · iOS {}", dev.model, dev.ios_version)
                                };
                                ui.label(
                                    RichText::new(subtitle).size(12.2).color(pal.text_secondary),
                                );
                            });
                        });

                        // Right: Compact vertically centered Connect / Disconnect CTA
                        ui.allocate_ui(Vec2::new(right_w, card_h), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_enabled_ui(!is_busy, |ui| {
                                    if is_live {
                                        ui.add_space(13.0);
                                        if ios_pill_button(
                                            ui,
                                            "Ngắt",
                                            Color32::from_rgba_unmultiplied(
                                                pal.red.r(),
                                                pal.red.g(),
                                                pal.red.b(),
                                                46,
                                            ),
                                            pal.red,
                                            right_w,
                                            32.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StopMirror);
                                        }
                                    } else if dev.has_usb && dev.has_wifi {
                                        ui.add_space(2.0);
                                        if ios_pill_button(
                                            ui,
                                            "Kết nối",
                                            pal.accent,
                                            Color32::WHITE,
                                            right_w,
                                            28.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: ConnectionType::Usb,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                        ui.add_space(4.0);
                                        if ios_pill_button(
                                            ui,
                                            "Qua Wi-Fi",
                                            pal.tile_bg,
                                            pal.text_secondary,
                                            right_w,
                                            22.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: ConnectionType::Wifi,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                    } else {
                                        ui.add_space(13.0);
                                        if ios_pill_button(
                                            ui,
                                            "Kết nối",
                                            pal.accent,
                                            Color32::WHITE,
                                            right_w,
                                            32.0,
                                        )
                                        .clicked()
                                        {
                                            let pref_conn = if dev.has_usb {
                                                ConnectionType::Usb
                                            } else {
                                                ConnectionType::Wifi
                                            };
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: pref_conn,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                    }
                                });
                            });
                        });
                    });
                });
            ui.add_space(10.0);

            // Contextual Vietnamese guide when Developer Mode is OFF on the connected iPhone
            if dev.developer_mode == Some(false) {
                glass_card_full(ui, pal, |ui| {
                    ios_split_row(
                        ui,
                        116.0,
                        14.0,
                        |ui| {
                            ui.label(
                                RichText::new("Cần bật Chế độ nhà phát triển để điều khiển từ PC")
                                    .size(13.3)
                                    .strong()
                                    .color(pal.amber),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new("Nếu chỉ muốn xem màn hình, dùng Chỉ xem (AirPlay) bên dưới mà không cần bật. Để điều khiển chuột/phím: bấm Hiện trên iPhone (nếu mục này đang bị Apple ẩn), rồi vào Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển → Bật.")
                                    .size(11.9)
                                    .color(pal.text_secondary),
                            );
                        },
                        |ui| {
                            ui.add_space(6.0);
                            ui.add_enabled_ui(!is_busy, |ui| {
                                if ios_pill_button(
                                    ui,
                                    "Hiện trên iPhone",
                                    pal.accent,
                                    Color32::WHITE,
                                    114.0,
                                    30.0,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::RevealDeveloperMode);
                                }
                            });
                        },
                    );
                });
                ui.add_space(12.0);
            }
        }
    }

    // 2. iOS Control Center Grid (4x2 glass squircle tiles with crisp vector icons when live)
    if let Some((_, fps, dec_ms, _kbps, backend, on_top, is_land)) = phone_live {
        let is_recovering = is_transient_backend(backend);
        if is_recovering || recovery_note.is_some() {
            glass_card_full(ui, pal, |ui| {
                ios_split_row(
                    ui,
                    122.0,
                    10.0,
                    |ui| {
                        ui.label(RichText::new(backend).size(13.0).strong().color(pal.amber));
                        if let Some(note) = recovery_note {
                            ui.add_space(2.0);
                            ui.label(RichText::new(note).size(11.6).color(pal.text_secondary));
                        }
                    },
                    |ui| {
                        if can_retry_wifi {
                            if ios_pill_button(
                                ui,
                                "Thử lại Wi-Fi",
                                pal.accent,
                                Color32::WHITE,
                                118.0,
                                30.0,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RetryWifiNow);
                            }
                        }
                    },
                );
            });
            ui.add_space(10.0);
        }

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("TRUNG TÂM ĐIỀU KHIỂN")
                    .size(11.5)
                    .strong()
                    .color(pal.text_tertiary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let adaptive_badge = live_snap
                    .map(|s| s.adaptive_status_vi.as_str())
                    .filter(|s| !s.is_empty());
                let (stats_text, stats_color) = if is_recovering {
                    (backend.clone(), pal.amber)
                } else if let Some(adp) = adaptive_badge {
                    let is_warn = adp.contains("Mạng yếu") || adp.contains("khôi phục");
                    (
                        adp.to_string(),
                        if is_warn {
                            pal.amber
                        } else {
                            pal.text_secondary
                        },
                    )
                } else {
                    (format!("{fps:.0} FPS · {dec_ms:.0} ms"), pal.text_secondary)
                };
                ui.label(RichText::new(stats_text).size(11.5).color(stats_color));
            });
        });
        ui.add_space(6.0);

        let gap = 8.0;
        let tile_w = ((ui.available_width() - gap * 3.0) / 4.0).max(74.0);
        let tile_h = 60.0;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if ios_control_tile(ui, tile_w, tile_h, IosIcon::Home, "Home", false, false, pal)
                .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Home));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::AppSwitcher,
                "Đa nhiệm",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::AppSwitcher));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Lock,
                "Khóa máy",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Lock));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Camera,
                "Chụp ảnh",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScreenshot);
            }
        });
        ui.add_space(gap);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Pin,
                "Ghim nổi",
                *on_top,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneToggleTop);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::ZoomOut,
                "Thu nhỏ",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScale(-65.0));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::ZoomIn,
                "Phóng to",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScale(65.0));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Rotate,
                "Xoay 90°",
                *is_land,
                false,
                pal,
            )
            .on_hover_text("Xoay khung iPhone 90° (Ctrl+Shift+R)")
            .clicked()
            {
                intents.push(UiIntent::PhoneRotate);
            }
        });
        ui.add_space(8.0);

        // Live Native System Audio bar (Phase 3: Toggle + Mute + Volume)
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let status_lbl = if !config.enable_audio {
                    "Âm thanh: Tắt"
                } else if !ffmpeg_available {
                    "Âm thanh: Thiếu FFmpeg"
                } else if config.audio_muted {
                    "Âm thanh: Đã tắt tiếng"
                } else {
                    "Âm thanh iPhone"
                };
                ui.label(RichText::new(status_lbl).size(12.2).strong().color(
                    if config.enable_audio && !ffmpeg_available {
                        pal.amber
                    } else {
                        pal.text_primary
                    },
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                        intents.push(UiIntent::SaveConfig);
                    }
                    if config.enable_audio {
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
                                "Bật tiếng"
                            } else {
                                "Tắt tiếng"
                            },
                            mute_bg,
                            mute_fg,
                            72.0,
                            24.0,
                        )
                        .clicked()
                        {
                            config.audio_muted = !config.audio_muted;
                            intents.push(UiIntent::SaveConfig);
                        }
                    }
                });
            });
            if config.enable_audio && ffmpeg_available {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let mut pct = (config.audio_volume * 100.0).round() as u32;
                    let track_w = (ui.available_width() - 48.0).max(120.0);
                    let resp = ui
                        .scope(|ui| {
                            ui.spacing_mut().slider_width = track_w;
                            ui.add(
                                egui::Slider::new(&mut pct, 0..=100)
                                    .show_value(false)
                                    .trailing_fill(true),
                            )
                        })
                        .inner;
                    if resp.changed() {
                        config.audio_volume = (pct as f32 / 100.0).clamp(0.0, 1.0);
                        if config.audio_volume > 0.0 && config.audio_muted {
                            config.audio_muted = false;
                        }
                    }
                    if resp.drag_stopped() {
                        intents.push(UiIntent::SaveConfig);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{pct}%"))
                                .size(12.0)
                                .strong()
                                .color(pal.accent),
                        );
                    });
                });
            }
        });
        ui.add_space(12.0);
    }

    // Inline readable Vietnamese error card with error code + 1-click quick action
    if phone_live.is_none() {
        if let Some(loc_err) = connect_error {
            glass_card_full(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(loc_err.short_title)
                            .size(13.2)
                            .strong()
                            .color(pal.red),
                    );
                    ios_badge(ui, None, loc_err.code, pal.red);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ios_pill_button(ui, "Đóng", pal.tile_bg, pal.text_secondary, 54.0, 22.0)
                            .clicked()
                        {
                            intents.push(UiIntent::DismissConnectError);
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&loc_err.message_vi)
                        .size(11.9)
                        .color(pal.text_secondary),
                );
                if let Some(btn_label) = loc_err.action.button_label_vi() {
                    ui.add_space(8.0);
                    let btn_w =
                        ((btn_label.chars().count() as f32) * 7.6 + 24.0).clamp(112.0, 196.0);
                    ui.horizontal(|ui| {
                        if ios_pill_button(ui, btn_label, pal.accent, Color32::WHITE, btn_w, 28.0)
                            .clicked()
                        {
                            intents.push(UiIntent::DismissConnectError);
                            match loc_err.action {
                                idock_core::ErrorAction::OpenAirPlay => {
                                    intents.push(UiIntent::StartMirror(
                                        HubMirrorRequest::AirPlayViewOnly,
                                    ));
                                }
                                idock_core::ErrorAction::OpenDoctor => {
                                    intents.push(UiIntent::OpenDoctorTab);
                                }
                                idock_core::ErrorAction::RevealDeveloperMode => {
                                    intents.push(UiIntent::RevealDeveloperMode);
                                }
                                idock_core::ErrorAction::MountDdi => {
                                    intents.push(UiIntent::MountDdi);
                                }
                                idock_core::ErrorAction::WifiPair => {
                                    intents.push(UiIntent::WifiPair);
                                }
                                idock_core::ErrorAction::RescanDevices => {
                                    intents.push(UiIntent::RescanDevices);
                                }
                                idock_core::ErrorAction::None => {}
                            }
                        }
                    });
                }
            });
            ui.add_space(10.0);
        }
    }

    // 3. iOS Grouped Inset Settings Card (Dev Mode / DDI / Wi-Fi Pair / Demo)
    ui.label(
        RichText::new("THIẾT LẬP NHANH")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    let primary = devices.first();
    let is_airplay_live = phone_live
        .map(|(_, _, _, _, backend, _, _)| {
            !is_transient_backend(backend) && backend.contains("AirPlay")
        })
        .unwrap_or(false);
    let is_wifi_live = phone_live
        .map(|(_, _, _, _, backend, _, _)| {
            !is_transient_backend(backend) && backend.contains("Wi-Fi")
        })
        .unwrap_or(false);
    let dev_mode_state = primary.and_then(|d| d.developer_mode);
    let is_ddi_mounted = primary.map(|d| d.ddi_mounted).unwrap_or(false);
    let is_wifi_paired = primary.map(|d| d.wifi_paired).unwrap_or(false);

    glass_card_full(ui, pal, |ui| {
        ui.add_enabled_ui(!is_busy, |ui| {
            // Row 1: Developer Mode status + 1-click Reveal when hidden/off
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::DeveloperMode,
                                Color32::from_rgb(94, 92, 230),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Chế độ nhà phát triển")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = match dev_mode_state {
                                Some(true) => "Đã bật — sẵn sàng điều khiển chuột & bàn phím từ PC",
                                _ => "Chỉ cần bật để điều khiển từ PC · Bị ẩn? Cắm USB bấm nút bên phải",
                            };
                            ui.label(RichText::new(sub).size(11.6).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    match dev_mode_state {
                        Some(true) => {
                            ios_badge(ui, None, "Đã bật", pal.green);
                        }
                        _ => {
                            if ios_pill_button(
                                ui,
                                "Hiện mục bị ẩn",
                                pal.tile_bg,
                                pal.accent,
                                112.0,
                                28.0,
                            )
                            .on_hover_text("Gửi tín hiệu AMFI qua USB để hiện mục Chế độ nhà phát triển bị Apple ẩn trong Cài đặt iPhone (không cần Xcode)")
                            .clicked()
                            {
                                intents.push(UiIntent::RevealDeveloperMode);
                            }
                        }
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 2: AirPlay View-Only (No Developer Mode required)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::AirPlay,
                                Color32::from_rgb(10, 132, 255),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Chỉ xem màn hình (AirPlay)")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let (sub, sub_col) = if is_airplay_live {
                                (
                                    "Đang mở — chọn iDock Desktop trong Phản chiếu màn hình trên iPhone",
                                    pal.green,
                                )
                            } else {
                                (
                                    "Không cần bật Chế độ nhà phát triển · Chọn iDock Desktop trên iPhone",
                                    pal.text_secondary,
                                )
                            };
                            ui.label(RichText::new(sub).size(11.6).color(sub_col));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    if is_airplay_live {
                        if ios_pill_button(
                            ui,
                            "Đang mở · Ngắt",
                            Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 44),
                            pal.red,
                            112.0,
                            28.0,
                        )
                        .clicked()
                        {
                            intents.push(UiIntent::StopMirror);
                        }
                    } else if ios_pill_button(ui, "Mở AirPlay", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 3: DDI Mount (synced badge when already mounted)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::DiskImage,
                                Color32::from_rgb(255, 159, 10),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Developer Disk Image")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = if is_ddi_mounted {
                                "Đã mount — sẵn sàng Zero-WDA 60fps"
                            } else {
                                "Cần mount 1 lần sau khi khởi động lại iPhone"
                            };
                            ui.label(RichText::new(sub).size(11.8).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    if is_ddi_mounted {
                        ios_badge(ui, None, "Đã mount", pal.green);
                    } else if ios_pill_button(ui, "Mount DDI", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::MountDdi);
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 4: Wireless Pairing (synced live/paired badge vs action button)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::Wifi,
                                Color32::from_rgb(48, 209, 88),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Ghép đôi Wi-Fi không dây")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = if is_wifi_live {
                                "Đang kết nối & điều khiển trực tiếp qua Wi-Fi 60fps"
                            } else if is_wifi_paired {
                                "Đã ghép đôi — rút cáp tự chuyển sang Wi-Fi 60fps"
                            } else {
                                "Cắm cáp USB 1 lần để mở khóa Auto Hot-Swap"
                            };
                            ui.label(RichText::new(sub).size(11.8).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    let has_usb_link = primary.map(|d| d.has_usb).unwrap_or(false);
                    if is_wifi_live {
                        ios_badge(ui, Some(IosIcon::Wifi), "Đang kết nối", pal.green);
                    } else if is_wifi_paired {
                        ui.vertical_centered(|ui| {
                            ios_badge(ui, Some(IosIcon::Wifi), "Đã ghép đôi", pal.green);
                            if has_usb_link {
                                ui.add_space(4.0);
                                if ios_pill_button(
                                    ui,
                                    "Ghép lại",
                                    pal.tile_bg,
                                    pal.text_secondary,
                                    88.0,
                                    22.0,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::WifiPair);
                                }
                            }
                        });
                    } else if ios_pill_button(ui, "Ghép đôi", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::WifiPair);
                    }
                },
            );
        });
    });
}
