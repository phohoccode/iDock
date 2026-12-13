use crate::hub::model::{HubMirrorRequest, MergedDevice, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_control_tile, ios_hairline, ios_split_row,
    ios_switch, is_transient_backend, paint_icon, paint_ios_battery, paint_ios_settings_icon,
    paint_iphone_hero_widget, IosButtonStyle, IosIcon, IosPalette,
};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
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
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    let is_live = phone_live.is_some();
    let live_backend = phone_live
        .map(|(_, _, _, _, backend, _, _)| backend.as_str())
        .unwrap_or("");
    let live_transient = is_transient_backend(live_backend);
    let live_is_usb = is_live && !live_transient && live_backend.contains("USB");
    let live_is_wifi = is_live && !live_transient && live_backend.contains("Wi-Fi");
    let live_is_airplay = is_live && !live_transient && live_backend.contains("AirPlay");

    // 1. Hero Device Card(s)
    if devices.is_empty() {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                paint_iphone_hero_widget(ui, Vec2::new(44.0, 80.0), false);
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Chưa tìm thấy iPhone")
                        .size(16.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("Cắm cáp USB hoặc kết nối chung Wi-Fi để bắt đầu")
                        .size(12.4)
                        .color(pal.text_secondary),
                );
                ui.add_space(12.0);
                if live_is_airplay {
                    if ios_button(
                        ui,
                        "Ngắt AirPlay",
                        Some(IosIcon::Disconnect),
                        IosButtonStyle::Destructive,
                        None,
                        34.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::StopMirror);
                    }
                } else if ios_button(
                    ui,
                    "Chỉ xem qua AirPlay",
                    Some(IosIcon::AirPlay),
                    IosButtonStyle::Primary,
                    None,
                    34.0,
                    pal,
                )
                .on_hover_text("Chiếu màn hình nhanh qua AirPlay — không cần thiết lập thêm")
                .clicked()
                {
                    intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                }
                ui.add_space(4.0);
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new("BẮT ĐẦU NHANH")
                .size(11.2)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new("Chỉ xem màn hình")
                    .size(12.8)
                    .strong()
                    .color(pal.green),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new("Bấm Chỉ xem qua AirPlay ở trên → mở Trung tâm điều khiển trên iPhone → Phản chiếu màn hình → chọn iDock Desktop.")
                    .size(12.1)
                    .color(pal.text_secondary),
            );
            ios_hairline(ui, pal, 0.0);
            ui.label(
                RichText::new("Điều khiển bằng chuột & bàn phím")
                    .size(12.8)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new("1. Cài Apple Devices từ Microsoft Store, cắm cáp USB và bấm Tin cậy trên iPhone.")
                    .size(12.1)
                    .color(pal.text_secondary),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new("2. Bật Chế độ nhà phát triển trong Cài đặt → Quyền riêng tư & Bảo mật trên iPhone (chỉ làm 1 lần).")
                    .size(12.1)
                    .color(pal.text_secondary),
            );
        });
    } else {
        for dev in devices {
            let full_w = ui.available_width();
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0_f32, pal.card_border))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_min_width((full_w - 28.0).max(100.0));
                    let card_w = ui.available_width();
                    let hero_w = 34.0;
                    let card_h = 58.0;
                    let right_w = 96.0;
                    let gap = 12.0;
                    let mid_w = (card_w - hero_w - right_w - gap * 2.0).max(120.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;

                        paint_iphone_hero_widget(ui, Vec2::new(hero_w, card_h), is_live);

                        ui.allocate_ui(Vec2::new(mid_w, card_h), |ui| {
                            ui.set_min_width(mid_w);
                            ui.vertical(|ui| {
                                ui.add_space(5.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(
                                        RichText::new(&dev.name)
                                            .size(16.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    if let Some(bat) = dev.battery_percent {
                                        paint_ios_battery(ui, bat, pal);
                                    }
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
                                ui.label(
                                    RichText::new(format!(
                                        "{} · iOS {}",
                                        dev.model, dev.ios_version
                                    ))
                                    .size(12.2)
                                    .color(pal.text_secondary),
                                );
                            });
                        });

                        // Single clean primary CTA (auto USB when plugged, else Wi-Fi)
                        ui.allocate_ui(Vec2::new(right_w, card_h), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(12.0);
                                ui.add_enabled_ui(!is_busy, |ui| {
                                    if is_live {
                                        if ios_button(
                                            ui,
                                            "Ngắt",
                                            None,
                                            IosButtonStyle::Destructive,
                                            Some(right_w),
                                            34.0,
                                            pal,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StopMirror);
                                        }
                                    } else if ios_button(
                                        ui,
                                        "Kết nối",
                                        None,
                                        IosButtonStyle::Primary,
                                        Some(right_w),
                                        34.0,
                                        pal,
                                    )
                                    .on_hover_text(if dev.has_usb {
                                        "Kết nối nhanh qua cáp USB"
                                    } else {
                                        "Kết nối không dây qua Wi-Fi"
                                    })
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
                                });
                            });
                        });
                    });
                });
            ui.add_space(10.0);
        }
    }

    // 2. Live Control Center + Audio Card (shown while streaming)
    if let Some((_, _fps, _dec_ms, _kbps, backend, on_top, is_land)) = phone_live {
        let is_recovering = is_transient_backend(backend);
        if is_recovering || recovery_note.is_some() {
            glass_card_full(ui, pal, |ui| {
                ios_split_row(
                    ui,
                    118.0,
                    12.0,
                    |ui| {
                        ui.label(
                            RichText::new("Đang khôi phục kết nối...")
                                .size(13.0)
                                .strong()
                                .color(pal.amber),
                        );
                        if let Some(note) = recovery_note {
                            ui.add_space(2.0);
                            ui.label(RichText::new(note).size(11.6).color(pal.text_secondary));
                        }
                    },
                    |ui| {
                        if can_retry_wifi {
                            if ios_button(
                                ui,
                                "Thử lại Wi-Fi",
                                None,
                                IosButtonStyle::Primary,
                                Some(116.0),
                                30.0,
                                pal,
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
                RichText::new("ĐIỀU KHIỂN NHANH")
                    .size(11.2)
                    .strong()
                    .color(pal.text_tertiary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let adaptive_badge = live_snap
                    .map(|s| s.adaptive_status_vi.as_str())
                    .filter(|s| !s.is_empty());
                if is_recovering {
                    ui.label(
                        RichText::new("Đang kết nối lại...")
                            .size(11.5)
                            .color(pal.amber),
                    );
                } else if let Some(adp) = adaptive_badge {
                    let is_warn = adp.contains("Mạng yếu") || adp.contains("khôi phục");
                    ui.label(RichText::new(adp).size(11.5).color(if is_warn {
                        pal.amber
                    } else {
                        pal.text_secondary
                    }));
                }
            });
        });
        ui.add_space(6.0);

        let gap = 8.0;
        let tile_w = ((ui.available_width() - gap * 3.0) / 4.0).max(74.0);
        let tile_h = 62.0;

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
            .on_hover_text("Xoay ngang / dọc (Ctrl+Shift+R)")
            .clicked()
            {
                intents.push(UiIntent::PhoneRotate);
            }
        });
        ui.add_space(10.0);

        // Live Audio Card (clean, zero technical jargon)
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let vol_icon = if !config.enable_audio || config.audio_muted {
                    IosIcon::VolumeOff
                } else {
                    IosIcon::VolumeOn
                };
                let (ic_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    ic_rect,
                    vol_icon,
                    if config.enable_audio && !config.audio_muted {
                        pal.accent
                    } else {
                        pal.text_tertiary
                    },
                );
                ui.add_space(2.0);
                let status_lbl = if !config.enable_audio {
                    "Âm thanh: Đang tắt"
                } else if config.audio_muted {
                    "Âm thanh: Đã tắt tiếng"
                } else {
                    "Âm thanh iPhone"
                };
                ui.label(
                    RichText::new(status_lbl)
                        .size(13.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                        intents.push(UiIntent::SaveConfig);
                    }
                    if config.enable_audio {
                        ui.add_space(4.0);
                        let style = if config.audio_muted {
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
                            None,
                            style,
                            None,
                            26.0,
                            pal,
                        )
                        .clicked()
                        {
                            config.audio_muted = !config.audio_muted;
                            intents.push(UiIntent::SaveConfig);
                        }
                    }
                });
            });
            if config.enable_audio {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let mut pct = (config.audio_volume * 100.0).round() as u32;
                    let track_w = (ui.available_width() - 46.0).max(120.0);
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
                                .size(12.2)
                                .strong()
                                .color(pal.accent),
                        );
                    });
                });
            }
        });
        return;
    }

    // 3. Inline readable Vietnamese error card (only when disconnected)
    if let Some(loc_err) = connect_error {
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(loc_err.short_title)
                        .size(13.2)
                        .strong()
                        .color(pal.red),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_button(ui, "Đóng", None, IosButtonStyle::Subtle, None, 24.0, pal)
                        .clicked()
                    {
                        intents.push(UiIntent::DismissConnectError);
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(&loc_err.message_vi)
                    .size(12.0)
                    .color(pal.text_secondary),
            );
            if let Some(btn_label) = loc_err.action.button_label_vi() {
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    if ios_button(
                        ui,
                        btn_label,
                        None,
                        IosButtonStyle::Primary,
                        None,
                        30.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::DismissConnectError);
                        match loc_err.action {
                            idock_core::ErrorAction::OpenAirPlay => {
                                intents
                                    .push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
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

    // 4. Contextual Setup — ONLY shown for steps that are NOT done yet!
    if let Some(primary) = devices.first() {
        let need_dev_mode = primary.developer_mode == Some(false);
        let need_activate = primary.has_usb && !primary.ddi_mounted;
        let need_wifi_pair = primary.has_usb && !primary.wifi_paired;

        if need_dev_mode || need_activate || need_wifi_pair {
            ui.label(
                RichText::new("CẦN HOÀN TẤT")
                    .size(11.2)
                    .strong()
                    .color(pal.text_tertiary),
            );
            ui.add_space(6.0);

            glass_card_full(ui, pal, |ui| {
                ui.add_enabled_ui(!is_busy, |ui| {
                    let mut drew_any = false;

                    if need_dev_mode {
                        drew_any = true;
                        ios_split_row(
                            ui,
                            116.0,
                            12.0,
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
                                                .size(13.5)
                                                .strong()
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Bật 1 lần trên iPhone để điều khiển bằng chuột & phím")
                                                .size(11.6)
                                                .color(pal.text_secondary),
                                        );
                                    });
                                });
                            },
                            |ui| {
                                ui.add_space(4.0);
                                if ios_button(
                                    ui,
                                    "Hiện trên iPhone",
                                    None,
                                    IosButtonStyle::Secondary,
                                    Some(114.0),
                                    30.0,
                                    pal,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::RevealDeveloperMode);
                                }
                            },
                        );
                    }

                    if need_activate {
                        if drew_any {
                            ios_hairline(ui, pal, 38.0);
                        }
                        drew_any = true;
                        ios_split_row(
                            ui,
                            104.0,
                            12.0,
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
                                            RichText::new("Kích hoạt điều khiển")
                                                .size(13.5)
                                                .strong()
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Cần kích hoạt lại sau khi khởi động lại iPhone")
                                                .size(11.6)
                                                .color(pal.text_secondary),
                                        );
                                    });
                                });
                            },
                            |ui| {
                                ui.add_space(4.0);
                                if ios_button(
                                    ui,
                                    "Kích hoạt",
                                    None,
                                    IosButtonStyle::Secondary,
                                    Some(100.0),
                                    30.0,
                                    pal,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::MountDdi);
                                }
                            },
                        );
                    }

                    if need_wifi_pair {
                        if drew_any {
                            ios_hairline(ui, pal, 38.0);
                        }
                        ios_split_row(
                            ui,
                            104.0,
                            12.0,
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
                                            RichText::new("Dùng không dây qua Wi-Fi")
                                                .size(13.5)
                                                .strong()
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Ghép 1 lần qua cáp để lần sau không cần dây")
                                                .size(11.6)
                                                .color(pal.text_secondary),
                                        );
                                    });
                                });
                            },
                            |ui| {
                                ui.add_space(4.0);
                                if ios_button(
                                    ui,
                                    "Ghép Wi-Fi",
                                    None,
                                    IosButtonStyle::Secondary,
                                    Some(100.0),
                                    30.0,
                                    pal,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::WifiPair);
                                }
                            },
                        );
                    }
                });
            });
            ui.add_space(10.0);
        }

        // 5. Subtle secondary AirPlay row when disconnected
        glass_card_full(ui, pal, |ui| {
            ui.add_enabled_ui(!is_busy, |ui| {
                ios_split_row(
                    ui,
                    108.0,
                    12.0,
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
                                    RichText::new("Chỉ xem qua AirPlay")
                                        .size(13.5)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new("Chiếu nhanh không cần điều khiển chuột & phím")
                                        .size(11.6)
                                        .color(pal.text_secondary),
                                );
                            });
                        });
                    },
                    |ui| {
                        ui.add_space(4.0);
                        if ios_button(
                            ui,
                            "Mở AirPlay",
                            None,
                            IosButtonStyle::Secondary,
                            Some(104.0),
                            30.0,
                            pal,
                        )
                        .clicked()
                        {
                            intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                        }
                    },
                );
            });
        });
    }
}
