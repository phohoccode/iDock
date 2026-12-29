use crate::hub::model::{HubMirrorRequest, LiveSessionSummary, MergedDevice, UiIntent};
use crate::i18n::strings;
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_hairline, is_transient_backend,
    paint_device_hero_widget, paint_ios_battery, paint_iphone_hero_widget, IosButtonStyle, IosIcon,
    IosPalette,
};
use egui::{CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};
use idock_core::{ConnectionType, DevicePlatform, ResolvedLanguage};
use std::collections::HashSet;

pub(super) fn draw_empty_devices_state(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    airplay_session: Option<&LiveSessionSummary>,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_device_cards(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    devices: &[MergedDevice],
    connecting_keys: &HashSet<String>,
    is_global_busy: bool,
    live_sessions: &[LiveSessionSummary],
    active_live: Option<&LiveSessionSummary>,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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
                                    ios_badge(ui, Some(IosIcon::AirPlay), "AirPlay", pal.accent);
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
                                    intents.push(UiIntent::StartMirror(HubMirrorRequest::Device {
                                        udid: dev.udid.clone(),
                                        platform: dev.platform,
                                        physical_id: dev.physical_id.clone(),
                                        transport_id: Some(transport_id),
                                        connection: pref_conn,
                                        ip: dev.wifi_ip.clone(),
                                    }));
                                }
                            },
                        );
                    }
                });
            });
        ui.add_space(8.0);
    }
}
