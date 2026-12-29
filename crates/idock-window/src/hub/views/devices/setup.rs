use crate::hub::model::{HubMirrorRequest, MergedDevice, UiIntent};
use crate::i18n::strings;
use crate::ios_ui::{
    glass_card_full, ios_button, ios_hairline, ios_split_row, paint_ios_settings_icon,
    IosButtonStyle, IosIcon, IosPalette,
};
use egui::{Align, Color32, Layout, RichText};
use idock_core::{DevicePlatform, ResolvedLanguage};

pub(super) fn draw_connect_error_card(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    loc_err: &idock_core::LocalizedError,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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
                            intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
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

pub(super) fn draw_contextual_setup_card(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    devices: &[MergedDevice],
    is_global_busy: bool,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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

    if !(need_ios_dev_mode
        || need_ios_activate
        || need_ios_wifi_pair
        || android_unauth.is_some()
        || android_usb_no_wifi.is_some())
    {
        return;
    }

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

pub(super) fn draw_secondary_airplay_card(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    is_global_busy: bool,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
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
