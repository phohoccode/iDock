use crate::hub::model::{LiveSessionSummary, UiIntent};
use crate::i18n::{fmt_live_devices_count, strings};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_control_tile, ios_split_row, ios_switch,
    is_transient_backend, paint_icon, IosButtonStyle, IosIcon, IosPalette,
};
use egui::{Align, Layout, RichText, Sense, Vec2};
use idock_core::{AudioControlState, DevicePlatform, HardwareButton, ResolvedLanguage};

pub(super) fn draw_live_controls_and_audio(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    live: &LiveSessionSummary,
    live_sessions: &[LiveSessionSummary],
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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
