use crate::hub::model::{HubMirrorRequest, LiveSessionSummary, MergedDevice, UiIntent};
use crate::i18n::{fmt_live_devices_count, strings};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_control_tile, ios_hairline, ios_split_row,
    ios_switch, is_transient_backend, paint_device_hero_widget, paint_icon, paint_ios_battery,
    paint_ios_settings_icon, paint_iphone_hero_widget, IosButtonStyle, IosIcon, IosPalette,
};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use idock_core::{
    AudioControlState, ConnectionType, DevicePlatform, HardwareButton, IdockConfig,
    ResolvedLanguage, SessionId,
};
use std::collections::HashSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_ios_devices_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    devices: &[MergedDevice],
    connecting_keys: &HashSet<String>,
    is_global_busy: bool,
    live_sessions: &[LiveSessionSummary],
    active_session_id: Option<SessionId>,
    connect_error: Option<&idock_core::LocalizedError>,
    _config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    let airplay_session = live_sessions
        .iter()
        .find(|sess| sess.backend.contains("AirPlay"));
    let active_live = active_session_id
        .and_then(|id| live_sessions.iter().find(|s| s.session_id == id))
        .or_else(|| live_sessions.first());

    // 1. Hero Device Card(s) — supports simultaneous N iPhones + N Androids
    if devices.is_empty() {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                paint_iphone_hero_widget(ui, Vec2::new(44.0, 80.0), airplay_session.is_some());
                ui.add_space(10.0);
                ui.label(
                    RichText::new(s.devices_none_title)
                        .size(16.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(s.devices_none_subtitle)
                        .size(12.4)
                        .color(pal.text_secondary),
                );
                ui.add_space(12.0);
                if let Some(ap) = airplay_session {
                    if ios_button(
                        ui,
                        s.btn_disconnect_airplay,
                        Some(IosIcon::Disconnect),
                        IosButtonStyle::Destructive,
                        None,
                        34.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::StopMirror(ap.session_id));
                    }
                } else if ios_button(
                    ui,
                    s.btn_airplay_view_only,
                    Some(IosIcon::AirPlay),
                    IosButtonStyle::Primary,
                    None,
                    34.0,
                    pal,
                )
                .on_hover_text(s.tooltip_airplay_view_only)
                .clicked()
                {
                    intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                }
                ui.add_space(4.0);
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new(s.section_quick_start)
                .size(11.2)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new(s.quick_view_only_title)
                    .size(12.8)
                    .strong()
                    .color(pal.green),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(s.quick_view_only_desc)
                    .size(12.1)
                    .color(pal.text_secondary),
            );
            ios_hairline(ui, pal, 0.0);
            ui.label(
                RichText::new(s.quick_control_title)
                    .size(12.8)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(s.quick_control_step1)
                    .size(12.1)
                    .color(pal.text_secondary),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(s.quick_control_step2)
                    .size(12.1)
                    .color(pal.text_secondary),
            );
        });
    } else {
        for dev in devices {
            let dev_live = live_sessions
                .iter()
                .find(|sess| sess.physical_id == dev.physical_id || sess.udid == dev.udid);
            let is_dev_live = dev_live.is_some();
            let is_dev_connecting = connecting_keys.contains(&dev.physical_id);
            let dev_backend = dev_live.map(|s| s.backend.as_str()).unwrap_or("");
            let dev_transient = is_transient_backend(dev_backend);
            let dev_live_usb = is_dev_live && !dev_transient && dev_backend.contains("USB");
            let dev_live_wifi = is_dev_live && !dev_transient && dev_backend.contains("Wi-Fi");
            let dev_live_airplay = is_dev_live && !dev_transient && dev_backend.contains("AirPlay");
            let is_selected_live = dev_live
                .zip(active_live)
                .map(|(a, b)| a.session_id == b.session_id)
                .unwrap_or(false);

            let full_w = ui.available_width();
            let card_stroke = if is_selected_live && live_sessions.len() > 1 {
                Stroke::new(1.3_f32, pal.accent)
            } else {
                Stroke::new(1.0_f32, pal.card_border)
            };
            Frame::new()
                .fill(pal.card_bg)
                .stroke(card_stroke)
                .corner_radius(CornerRadius::same(20))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    let inner_w = (full_w - 28.0).max(160.0);
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);
                    let hero_w = 34.0;
                    let card_h = 64.0;
                    let right_w = 92.0;
                    let gap = 12.0;
                    let mid_w = (inner_w - hero_w - right_w - gap * 2.0).max(110.0);

                    let (row_rect, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, card_h), Sense::hover());

                    // Left: Platform-accurate sleek vector phone icon
                    let hero_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(row_rect.left(), row_rect.top() + (card_h - 58.0) * 0.5),
                        Vec2::new(hero_w, 58.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(hero_rect), |ui| {
                        paint_device_hero_widget(
                            ui,
                            Vec2::new(hero_w, 58.0),
                            dev.platform,
                            is_dev_live,
                        );
                    });

                    // Middle: Strictly bounded text + wrapped badges (never overflows right CTA!)
                    let mid_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(hero_rect.right() + gap, row_rect.top()),
                        Vec2::new(mid_w, card_h),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(mid_rect), |ui| {
                        ui.set_max_width(mid_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.add_space(1.0);
                            // Row 1: Device name (left-aligned, truncated if long) + battery right next to it
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let bat_reserve = if dev.battery_percent.is_some() {
                                    72.0
                                } else {
                                    0.0
                                };
                                let name_max_w = (mid_w - bat_reserve).max(60.0);
                                let name_resp = ui
                                    .scope(|ui| {
                                        ui.set_max_width(name_max_w);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&dev.name)
                                                    .size(15.5)
                                                    .strong()
                                                    .color(pal.text_primary),
                                            )
                                            .truncate()
                                            .sense(Sense::click()),
                                        )
                                    })
                                    .inner;
                                if name_resp.clicked() {
                                    if let Some(sess) = dev_live {
                                        intents.push(UiIntent::FocusSession(sess.session_id));
                                    }
                                }
                                if let Some(bat) = dev.battery_percent {
                                    paint_ios_battery(ui, bat, pal);
                                }
                            });
                            // Row 2: Model · OS version
                            ui.add(
                                egui::Label::new(
                                    RichText::new(dev.os_subtitle())
                                        .size(11.8)
                                        .color(pal.text_secondary),
                                )
                                .truncate(),
                            );
                            // Row 3: Wrapped platform + transport badges
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                                let plat_col = match dev.platform {
                                    DevicePlatform::Ios => pal.accent,
                                    DevicePlatform::Android => pal.green,
                                };
                                ios_badge(ui, None, dev.platform.label(), plat_col);
                                if is_dev_live {
                                    if dev_live_usb {
                                        ios_badge(ui, Some(IosIcon::Usb), "USB", pal.accent);
                                    } else if dev_live_wifi {
                                        ios_badge(ui, Some(IosIcon::Wifi), "Wi-Fi", pal.green);
                                    } else if dev_live_airplay {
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
                        });
                    });

                    // Right: Fixed Connect / Disconnect CTA (guaranteed flush inside card border)
                    let right_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(
                            row_rect.right() - right_w,
                            row_rect.top() + (card_h - 34.0) * 0.5,
                        ),
                        Vec2::new(right_w, 34.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                        if is_dev_connecting {
                            ui.centered_and_justified(|ui| {
                                ui.add(egui::Spinner::new().size(20.0).color(pal.accent));
                            });
                        } else if let Some(sess) = dev_live {
                            if ios_button(
                                ui,
                                s.btn_disconnect,
                                None,
                                IosButtonStyle::Destructive,
                                Some(right_w),
                                34.0,
                                pal,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::StopMirror(sess.session_id));
                            }
                        } else {
                            let has_other_live = !live_sessions.is_empty();
                            let any_connecting = !connecting_keys.is_empty();
                            let cta_label = if has_other_live {
                                s.btn_switch
                            } else {
                                s.btn_connect
                            };
                            let cta_style = if has_other_live {
                                IosButtonStyle::Secondary
                            } else {
                                IosButtonStyle::Primary
                            };
                            ui.add_enabled_ui(
                                !is_global_busy && !any_connecting && !dev.android_unauthorized,
                                |ui| {
                                    if ios_button(
                                        ui,
                                        cta_label,
                                        None,
                                        cta_style,
                                        Some(right_w),
                                        34.0,
                                        pal,
                                    )
                                    .on_hover_text(if dev.has_usb {
                                        s.tooltip_connect_usb
                                    } else {
                                        s.tooltip_connect_wifi
                                    })
                                    .clicked()
                                    {
                                        let pref_conn = if dev.has_usb {
                                            ConnectionType::Usb
                                        } else {
                                            ConnectionType::Wifi
                                        };
                                        let transport_id = dev.preferred_transport_id(pref_conn);
                                        intents.push(UiIntent::StartMirror(
                                            HubMirrorRequest::Device {
                                                udid: dev.udid.clone(),
                                                platform: dev.platform,
                                                physical_id: dev.physical_id.clone(),
                                                transport_id: Some(transport_id),
                                                connection: pref_conn,
                                                ip: dev.wifi_ip.clone(),
                                            },
                                        ));
                                    }
                                },
                            );
                        }
                    });
                });
            ui.add_space(8.0);
        }
    }

    // 2. Live Control Center + Independent Per-Device Audio Card
    if let Some(live) = active_live {
        let is_recovering = is_transient_backend(&live.backend);
        if is_recovering || live.recovery_note.is_some() {
            glass_card_full(ui, pal, |ui| {
                ios_split_row(
                    ui,
                    118.0,
                    12.0,
                    |ui| {
                        ui.label(
                            RichText::new(s.recovering_title)
                                .size(13.0)
                                .strong()
                                .color(pal.amber),
                        );
                        if let Some(ref note) = live.recovery_note {
                            ui.add_space(2.0);
                            ui.label(RichText::new(note).size(11.6).color(pal.text_secondary));
                        }
                    },
                    |ui| {
                        if live.can_retry_wifi {
                            if ios_button(
                                ui,
                                s.btn_retry_wifi,
                                None,
                                IosButtonStyle::Primary,
                                Some(116.0),
                                30.0,
                                pal,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RetryWifiNow(live.session_id));
                            }
                        }
                    },
                );
            });
            ui.add_space(10.0);
        }

        // Multi-device quick selector bar when 2+ devices are mirroring simultaneously
        if live_sessions.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for sess in live_sessions {
                    let selected = sess.session_id == live.session_id;
                    let label = format!("{} · {:.0} FPS", sess.title, sess.fps);
                    let style = if selected {
                        IosButtonStyle::Primary
                    } else {
                        IosButtonStyle::Secondary
                    };
                    if ios_button(ui, &label, None, style, None, 26.0, pal).clicked() {
                        intents.push(UiIntent::SelectActiveControlSession(sess.session_id));
                        intents.push(UiIntent::FocusSession(sess.session_id));
                    }
                }
            });
            ui.add_space(8.0);
        }

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.section_quick_controls)
                    .size(11.2)
                    .strong()
                    .color(pal.text_tertiary),
            );
            if live_sessions.len() > 1 {
                ui.add_space(6.0);
                ios_badge(
                    ui,
                    None,
                    &fmt_live_devices_count(lang, live_sessions.len()),
                    pal.accent,
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let adaptive_badge =
                    Some(live.snap.adaptive_status(lang)).filter(|txt| !txt.is_empty());
                if is_recovering {
                    ui.label(
                        RichText::new(s.status_reconnecting)
                            .size(11.5)
                            .color(pal.amber),
                    );
                } else if let Some(adp) = adaptive_badge {
                    let is_warn = adp.contains("Mạng yếu")
                        || adp.contains("khôi phục")
                        || adp.contains("Weak network")
                        || adp.contains("Recovering");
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
        let sid = live.session_id;

        if live.platform == DevicePlatform::Android {
            // Android Quick Controls: Back, Home, Recents, Power + Vol-, Vol+, Screen Off, Screenshot + Pin, Zoom-, Zoom+, Rotate
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ArrowLeft,
                    s.tile_back,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::Back,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Home,
                    s.tile_home,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::Home,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::AppSwitcher,
                    s.tile_apps,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::AppSwitcher,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Lock,
                    s.tile_lock,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::Lock,
                    });
                }
            });
            ui.add_space(gap);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::VolumeDown,
                    s.tile_vol_down,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::VolumeDown,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::VolumeOn,
                    s.tile_vol_up,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::VolumeUp,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ScreenOff,
                    if live.display_power_on {
                        s.tile_screen_off
                    } else {
                        s.tile_screen_on
                    },
                    !live.display_power_on,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::ToggleDisplayPower,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Camera,
                    s.tile_shot,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScreenshot(sid));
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
                    s.tile_pin,
                    live.always_on_top,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneToggleTop(sid));
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ZoomOut,
                    s.tile_zoom_out,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScale {
                        session_id: sid,
                        delta: -65.0,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ZoomIn,
                    s.tile_zoom_in,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScale {
                        session_id: sid,
                        delta: 65.0,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Rotate,
                    s.tile_rotate,
                    live.is_landscape,
                    false,
                    pal,
                )
                .on_hover_text(s.tooltip_rotate)
                .clicked()
                {
                    intents.push(UiIntent::PhoneRotate(sid));
                }
            });
        } else {
            // iOS Quick Controls — preserved identically for zero iOS UX regression
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Home,
                    s.tile_home,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::Home,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::AppSwitcher,
                    s.tile_apps,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::AppSwitcher,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Lock,
                    s.tile_lock,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneButton {
                        session_id: sid,
                        button: HardwareButton::Lock,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Camera,
                    s.tile_shot,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScreenshot(sid));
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
                    s.tile_pin,
                    live.always_on_top,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneToggleTop(sid));
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ZoomOut,
                    s.tile_zoom_out,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScale {
                        session_id: sid,
                        delta: -65.0,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::ZoomIn,
                    s.tile_zoom_in,
                    false,
                    false,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PhoneScale {
                        session_id: sid,
                        delta: 65.0,
                    });
                }
                if ios_control_tile(
                    ui,
                    tile_w,
                    tile_h,
                    IosIcon::Rotate,
                    s.tile_rotate,
                    live.is_landscape,
                    false,
                    pal,
                )
                .on_hover_text(s.tooltip_rotate)
                .clicked()
                {
                    intents.push(UiIntent::PhoneRotate(sid));
                }
            });
        }
        ui.add_space(10.0);

        // Per-device Independent Live Audio Card
        let mut enabled = live.audio_enabled;
        let mut muted = live.audio_muted;
        let mut volume = live.audio_volume;
        let mut audio_dirty = false;
        let audio_title = match live.platform {
            DevicePlatform::Ios => s.audio_status_on,
            DevicePlatform::Android => s.audio_status_on_android,
        };
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let vol_icon = if !enabled || muted {
                    IosIcon::VolumeOff
                } else {
                    IosIcon::VolumeOn
                };
                let (ic_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    ic_rect,
                    vol_icon,
                    if enabled && !muted {
                        pal.accent
                    } else {
                        pal.text_tertiary
                    },
                );
                ui.add_space(2.0);
                let status_lbl = if !enabled {
                    s.audio_status_off
                } else if muted {
                    s.audio_status_muted
                } else {
                    audio_title
                };
                ui.label(
                    RichText::new(status_lbl)
                        .size(13.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_switch(ui, &mut enabled, pal).changed() {
                        audio_dirty = true;
                    }
                    if enabled {
                        ui.add_space(4.0);
                        let style = if muted {
                            IosButtonStyle::Destructive
                        } else {
                            IosButtonStyle::Subtle
                        };
                        if ios_button(
                            ui,
                            if muted { s.btn_unmute } else { s.btn_mute },
                            None,
                            style,
                            None,
                            26.0,
                            pal,
                        )
                        .clicked()
                        {
                            muted = !muted;
                            audio_dirty = true;
                        }
                    }
                });
            });
            if enabled {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let mut pct = (volume * 100.0).round() as u32;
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
                        volume = (pct as f32 / 100.0).clamp(0.0, 1.0);
                        if volume > 0.0 && muted {
                            muted = false;
                        }
                        audio_dirty = true;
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
        if audio_dirty {
            intents.push(UiIntent::SetSessionAudio {
                session_id: sid,
                state: AudioControlState {
                    enabled,
                    volume,
                    muted,
                    device_name: None,
                    auto_mute_iphone_on_connect: live.platform == DevicePlatform::Ios,
                },
            });
        }
        ui.add_space(8.0);
    }

    // 3. Inline readable bilingual error card
    if let Some(loc_err) = connect_error {
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(loc_err.title(lang))
                        .size(13.2)
                        .strong()
                        .color(pal.red),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_button(
                        ui,
                        s.btn_close,
                        None,
                        IosButtonStyle::Subtle,
                        None,
                        24.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::DismissConnectError);
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(loc_err.message(lang))
                    .size(12.0)
                    .color(pal.text_secondary),
            );
            if let Some(btn_label) = loc_err.action.button_label(lang) {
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

    // 4. Contextual Setup — strictly scoped by platform (hide iOS-only steps when only Android is present!)
    let ios_dev = devices.iter().find(|d| d.platform == DevicePlatform::Ios);
    let android_unauth = devices
        .iter()
        .find(|d| d.platform == DevicePlatform::Android && d.android_unauthorized);
    let android_usb_no_wifi = devices.iter().find(|d| {
        d.platform == DevicePlatform::Android && d.has_usb && !d.has_wifi && !d.android_unauthorized
    });

    let need_ios_dev_mode = ios_dev.is_some_and(|d| d.developer_mode == Some(false));
    let need_ios_activate = ios_dev.is_some_and(|d| d.has_usb && !d.ddi_mounted);
    let need_ios_wifi_pair = ios_dev.is_some_and(|d| d.has_usb && !d.wifi_paired);

    if need_ios_dev_mode
        || need_ios_activate
        || need_ios_wifi_pair
        || android_unauth.is_some()
        || android_usb_no_wifi.is_some()
    {
        ui.label(
            RichText::new(s.section_setup_required)
                .size(11.2)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);

        glass_card_full(ui, pal, |ui| {
            ui.add_enabled_ui(!is_global_busy, |ui| {
                let mut drew_any = false;

                if let Some(_unauth) = android_unauth {
                    drew_any = true;
                    ios_split_row(
                        ui,
                        96.0,
                        12.0,
                        |ui| {
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.vertical(|ui| {
                                    ui.add_space(2.0);
                                    paint_ios_settings_icon(
                                        ui,
                                        IosIcon::Usb,
                                        Color32::from_rgb(48, 209, 88),
                                    );
                                });
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(s.android_unauthorized_title)
                                            .size(13.5)
                                            .strong()
                                            .color(pal.amber),
                                    );
                                    ui.label(
                                        RichText::new(s.android_unauthorized_desc)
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
                                s.btn_rescan,
                                None,
                                IosButtonStyle::Secondary,
                                Some(92.0),
                                30.0,
                                pal,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RescanDevices);
                            }
                        },
                    );
                }

                if let Some(and_dev) = android_usb_no_wifi {
                    if drew_any {
                        ios_hairline(ui, pal, 38.0);
                    }
                    drew_any = true;
                    let serial = and_dev
                        .usb_transport_id
                        .clone()
                        .unwrap_or_else(|| and_dev.udid.clone());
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
                                        RichText::new(s.android_wifi_setup_title)
                                            .size(13.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(s.android_wifi_setup_desc)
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
                                s.btn_pair_wifi,
                                None,
                                IosButtonStyle::Secondary,
                                Some(100.0),
                                30.0,
                                pal,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::AndroidEnableWifi(serial));
                            }
                        },
                    );
                }

                if need_ios_dev_mode {
                    if drew_any {
                        ios_hairline(ui, pal, 38.0);
                    }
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
                                        RichText::new(s.setup_dev_mode_title)
                                            .size(13.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(s.setup_dev_mode_desc)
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
                                s.btn_reveal_dev_mode,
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

                if need_ios_activate {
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
                                        RichText::new(s.setup_activate_title)
                                            .size(13.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(s.setup_activate_desc)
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
                                s.btn_activate,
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

                if need_ios_wifi_pair {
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
                                        RichText::new(s.setup_wifi_title)
                                            .size(13.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(s.setup_wifi_desc)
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
                                s.btn_pair_wifi,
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

    // 5. Subtle secondary AirPlay row (shown when iOS is present or no AirPlay is running)
    if ios_dev.is_some() && airplay_session.is_none() {
        glass_card_full(ui, pal, |ui| {
            ui.add_enabled_ui(!is_global_busy, |ui| {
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
                                    RichText::new(s.btn_airplay_view_only)
                                        .size(13.5)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new(s.airplay_secondary_desc)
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
                            s.btn_open_airplay,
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

#[cfg(test)]
mod tests {
    use super::*;
    use idock_core::config::UiThemeMode;

    fn sample_android(name: &str) -> MergedDevice {
        MergedDevice {
            udid: "MZ4D8TSGCQ6LKFLR".into(),
            platform: DevicePlatform::Android,
            physical_id: "MZ4D8TSGCQ6LKFLR".into(),
            usb_transport_id: Some("MZ4D8TSGCQ6LKFLR".into()),
            wifi_transport_id: Some("192.168.2.194:5555".into()),
            name: name.into(),
            model: "CPH2251".into(),
            ios_version: "13".into(),
            battery_percent: Some(100),
            has_usb: true,
            has_wifi: true,
            wifi_ip: Some("192.168.2.194".into()),
            developer_mode: None,
            ddi_mounted: false,
            wifi_paired: true,
            ready_zero_wda: false,
            android_unauthorized: false,
        }
    }

    fn text_bounds(output: &egui::FullOutput, needle: &str) -> Option<egui::Rect> {
        output.shapes.iter().find_map(|s| {
            if let egui::epaint::Shape::Text(t) = &s.shape {
                if t.galley.job.text.contains(needle) {
                    return Some(egui::Rect::from_min_size(t.pos, t.galley.size()));
                }
            }
            None
        })
    }

    #[test]
    fn device_card_left_aligns_name_with_subtitle_and_keeps_battery_snug() {
        let ctx = egui::Context::default();
        crate::hub::views::settings::configure_vietnamese_fonts(&ctx);
        let pal = IosPalette::for_mode(UiThemeMode::Light);
        let devices = vec![sample_android("OPPO CPH2251")];
        let connecting = HashSet::new();
        let mut cfg = IdockConfig::default();
        let mut intents = Vec::new();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(460.0, 400.0),
            )),
            ..Default::default()
        };

        let out = ctx.run(raw_input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_ios_devices_tab(
                    ui,
                    pal,
                    ResolvedLanguage::Vi,
                    &devices,
                    &connecting,
                    false,
                    &[],
                    None,
                    None,
                    &mut cfg,
                    &mut intents,
                );
            });
        });

        let name_rect = text_bounds(&out, "OPPO CPH2251").expect("device name text");
        let sub_rect = text_bounds(&out, "CPH2251 · Android 13").expect("subtitle text");
        let bat_rect = text_bounds(&out, "100%").expect("battery text");
        let cta_rect = text_bounds(&out, "Kết nối").expect("connect cta text");

        assert!(
            (name_rect.min.x - sub_rect.min.x).abs() < 1.0,
            "name must be left-aligned with subtitle: name={name_rect:?} sub={sub_rect:?}"
        );
        let bat_gap = bat_rect.min.x - name_rect.max.x;
        assert!(
            bat_gap > 20.0 && bat_gap < 55.0,
            "battery should sit snugly next to name (icon + gaps ~37px), got gap={bat_gap:.1} (name={name_rect:?}, bat={bat_rect:?})"
        );
        assert!(
            bat_rect.max.x < cta_rect.min.x,
            "battery must not overlap connect button: bat={bat_rect:?} cta={cta_rect:?}"
        );
    }

    #[test]
    fn device_card_truncates_long_name_without_overflowing_cta() {
        let ctx = egui::Context::default();
        crate::hub::views::settings::configure_vietnamese_fonts(&ctx);
        let pal = IosPalette::for_mode(UiThemeMode::Light);
        let devices = vec![sample_android("Samsung Galaxy S23 Ultra Super Long Name")];
        let connecting = HashSet::new();
        let mut cfg = IdockConfig::default();
        let mut intents = Vec::new();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(420.0, 400.0),
            )),
            ..Default::default()
        };

        let out = ctx.run(raw_input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_ios_devices_tab(
                    ui,
                    pal,
                    ResolvedLanguage::Vi,
                    &devices,
                    &connecting,
                    false,
                    &[],
                    None,
                    None,
                    &mut cfg,
                    &mut intents,
                );
            });
        });

        let sub_rect = text_bounds(&out, "CPH2251 · Android 13").expect("subtitle text");
        let bat_rect = text_bounds(&out, "100%").expect("battery text");
        let cta_rect = text_bounds(&out, "Kết nối").expect("connect cta text");
        let name_rect = text_bounds(&out, "Samsung").expect("truncated name text");

        assert!(
            (name_rect.min.x - sub_rect.min.x).abs() < 1.0,
            "truncated name must stay left-aligned: name={name_rect:?} sub={sub_rect:?}"
        );
        assert!(
            bat_rect.max.x < cta_rect.min.x,
            "battery must stay strictly left of CTA on narrow width: bat={bat_rect:?} cta={cta_rect:?}"
        );
    }
}
