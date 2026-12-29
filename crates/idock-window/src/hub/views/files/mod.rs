mod apps;
mod helpers;
mod media;
mod media_grid;
mod preview;

pub(in crate::hub::views) use helpers::format_active_drop_destination;
pub(crate) use helpers::pick_initial_app;

use crate::hub::model::{FileBridgeSubTab, FileBridgeUiState, MergedDevice, UiIntent};
use crate::i18n::{
    fmt_download_summary, fmt_media_subtab, fmt_storage_line, fmt_transfer_progress,
    fmt_upload_summary, strings,
};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_segmented_control, paint_icon, IosButtonStyle,
    IosIcon, IosPalette,
};
use apps::draw_apps_subview;
use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use helpers::{compact_path_display, paint_progress_bar};
use idock_core::{
    default_file_bridge_export_dir, format_bytes_human, DevicePlatform, FileBridgeTransport,
    FileBridgeTransportMode, IdockConfig, ResolvedLanguage, TransferDirection,
};
use media::draw_media_subview;
use std::path::PathBuf;
use std::sync::Arc;

pub(in crate::hub::views) fn draw_ios_files_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    devices: &[MergedDevice],
    state: &mut FileBridgeUiState,
    config: &IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    let export_dir = config
        .file_bridge_export_dir
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_file_bridge_export_dir);
    let transferring = state.transfer_progress.is_some();

    // 1. Compact Header Row
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(s.section_files_media)
                .size(11.2)
                .strong()
                .color(pal.text_tertiary),
        );
        if let Some(ref ov) = state.overview {
            let (icon, col) = match ov.storage.transport {
                FileBridgeTransport::Usb => (IosIcon::Usb, pal.accent),
                FileBridgeTransport::Wifi => (IosIcon::Wifi, pal.green),
            };
            let badge = ios_badge(ui, Some(icon), ov.storage.transport.label_vi(), col);
            if !ov.storage.transport_detail_vi.is_empty() {
                badge.on_hover_text(&ov.storage.transport_detail_vi);
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if state.loading {
                ui.add(egui::Spinner::new().size(15.0).color(pal.accent));
            } else {
                ui.add_enabled_ui(!transferring, |ui| {
                    if ios_button(
                        ui,
                        s.btn_refresh,
                        Some(IosIcon::Refresh),
                        IosButtonStyle::Secondary,
                        None,
                        26.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::RefreshFileBridge);
                    }
                });
            }
            ui.add_space(6.0);
            ui.add_enabled_ui(!transferring && !state.loading, |ui| {
                let mut mode = config.file_bridge_transport;
                ui.allocate_ui(Vec2::new(186.0, 26.0), |ui| {
                    if ios_segmented_control(
                        ui,
                        "seg_files_transport",
                        &mut mode,
                        &[
                            (
                                FileBridgeTransportMode::Auto,
                                FileBridgeTransportMode::Auto.label(lang),
                            ),
                            (FileBridgeTransportMode::Usb, "USB"),
                            (FileBridgeTransportMode::Wifi, "Wi-Fi"),
                        ],
                        26.0,
                        pal,
                    ) {
                        intents.push(UiIntent::SetFileBridgeTransport(mode));
                    }
                });
            });
        });
    });
    ui.add_space(6.0);

    // Multi-device switcher pill row when 2+ devices (e.g. iPhone + Android) are connected
    if devices.len() > 1 {
        let active_key = state.selected_device_key.as_deref();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for dev in devices {
                let selected = active_key == Some(dev.physical_id.as_str());
                let lbl = format!("{} ({})", dev.name, dev.platform.label());
                let style = if selected {
                    IosButtonStyle::Primary
                } else {
                    IosButtonStyle::Secondary
                };
                ui.add_enabled_ui(!transferring && !dev.android_unauthorized, |ui| {
                    if ios_button(ui, &lbl, None, style, None, 25.0, pal).clicked() && !selected {
                        intents.push(UiIntent::SelectFileDevice(dev.physical_id.clone()));
                    }
                });
            }
        });
        ui.add_space(6.0);
    }

    // 2. Active Transfer Progress Card (drag-and-drop is now rendered as a full-window AirDrop overlay!)
    if let Some(ref prog) = state.transfer_progress {
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let title = match prog.direction {
                    TransferDirection::Download => s.transfer_downloading,
                    TransferDirection::Upload => s.transfer_uploading,
                };
                ui.label(
                    RichText::new(title)
                        .size(12.6)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_button(
                        ui,
                        s.btn_cancel,
                        None,
                        IosButtonStyle::Destructive,
                        None,
                        24.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::CancelTransfer);
                    }
                    ui.add_space(6.0);
                    let speed_s = if prog.speed_mbps >= 0.1 {
                        format!("{:.1} MB/s", prog.speed_mbps)
                    } else {
                        s.transfer_preparing.to_string()
                    };
                    ui.label(
                        RichText::new(fmt_transfer_progress(
                            lang,
                            prog.files_done,
                            prog.files_total,
                            &speed_s,
                        ))
                        .size(11.5)
                        .color(pal.accent),
                    );
                });
            });
            ui.add_space(5.0);
            paint_progress_bar(ui, prog.fraction(), pal.accent, pal);
            if !prog.current_file.is_empty() {
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&prog.current_file)
                        .size(11.2)
                        .color(pal.text_tertiary),
                );
            }
        });
        ui.add_space(6.0);
    } else if let Some(ref sum) = state.last_summary.clone() {
        // 4. Completed Transfer Summary Banner
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let (badge_txt, badge_col) = if sum.cancelled {
                    (s.transfer_cancelled_badge, pal.amber)
                } else {
                    (s.transfer_done_badge, pal.green)
                };
                ios_badge(ui, None, badge_txt, badge_col);
                ui.add_space(4.0);
                let msg = match sum.direction {
                    TransferDirection::Download => fmt_download_summary(
                        lang,
                        sum.files_transferred,
                        &format_bytes_human(sum.bytes_transferred),
                        sum.files_skipped,
                    ),
                    TransferDirection::Upload => {
                        fmt_upload_summary(lang, sum.files_transferred, &sum.destination_label)
                    }
                };
                ui.label(RichText::new(msg).size(12.0).color(pal.text_primary));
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
                        intents.push(UiIntent::DismissTransferSummary);
                    }
                    if let Some(ref dir) = sum.destination_dir {
                        ui.add_space(4.0);
                        if ios_button(
                            ui,
                            s.btn_open_folder,
                            Some(IosIcon::FolderOpen),
                            IosButtonStyle::Secondary,
                            None,
                            22.0,
                            pal,
                        )
                        .clicked()
                        {
                            intents.push(UiIntent::OpenExportFolder(dir.clone()));
                        }
                    }
                });
            });
        });
        ui.add_space(6.0);
    }

    // 5. Empty / Loading / Error states when overview isn't loaded yet
    let Some(overview) = state.overview.as_ref().map(Arc::clone) else {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                if state.loading {
                    ui.add(egui::Spinner::new().size(24.0).color(pal.accent));
                    ui.add_space(10.0);
                    let dev_lbl = if !state.active_device_name.is_empty() {
                        state.active_device_name.as_str()
                    } else if state.active_platform == DevicePlatform::Android {
                        "Android"
                    } else {
                        "iPhone"
                    };
                    let loading_msg = match lang {
                        ResolvedLanguage::Vi => {
                            format!("Đang đọc thư viện ảnh và tệp trên {dev_lbl}...")
                        }
                        ResolvedLanguage::En => {
                            format!("Loading photos and files from {dev_lbl}...")
                        }
                    };
                    ui.label(
                        RichText::new(loading_msg)
                            .size(13.4)
                            .color(pal.text_secondary),
                    );
                } else {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    paint_icon(ui.painter(), r, IosIcon::Folder, pal.accent);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(s.files_empty_title)
                            .size(14.8)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.add_space(4.0);
                    let desc = state.error.as_deref().unwrap_or(s.files_empty_desc);
                    ui.label(
                        RichText::new(desc)
                            .size(12.2)
                            .color(if state.error.is_some() {
                                pal.amber
                            } else {
                                pal.text_secondary
                            }),
                    );
                    ui.add_space(12.0);
                    if ios_button(
                        ui,
                        s.btn_load_list,
                        Some(IosIcon::Refresh),
                        IosButtonStyle::Primary,
                        None,
                        34.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::RefreshFileBridge);
                    }
                }
                ui.add_space(14.0);
            });
        });
        return;
    };

    if let Some(ref err) = state.error {
        glass_card_full(ui, pal, |ui| {
            ui.label(RichText::new(err).size(11.8).color(pal.amber));
        });
        ui.add_space(6.0);
    }

    // 6. Compact Storage + Save Destination Card (leaves maximum height for the file list!)
    let full_w = ui.available_width();
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_min_width((full_w - 28.0).max(100.0));
            if overview.storage.total_bytes > 0 {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&overview.storage.device_name)
                            .size(12.8)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(fmt_storage_line(
                                lang,
                                &format_bytes_human(overview.storage.used_bytes()),
                                &format_bytes_human(overview.storage.total_bytes),
                                &format_bytes_human(overview.storage.free_bytes),
                            ))
                            .size(11.3)
                            .color(pal.text_secondary),
                        );
                    });
                });
                ui.add_space(4.0);
                let ratio = overview.storage.used_ratio();
                let bar_col = if ratio >= 0.94 {
                    pal.red
                } else if ratio >= 0.84 {
                    pal.amber
                } else {
                    pal.accent
                };
                paint_progress_bar(ui, ratio, bar_col, pal);
                ui.add_space(6.0);
            }

            ui.horizontal(|ui| {
                let short_dest = compact_path_display(&export_dir);
                ui.label(
                    RichText::new(s.files_save_to)
                        .size(11.8)
                        .color(pal.text_tertiary),
                );
                ui.label(RichText::new(short_dest).size(11.8).color(pal.text_primary))
                    .on_hover_text(export_dir.display().to_string());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_button(
                        ui,
                        s.btn_change,
                        None,
                        IosButtonStyle::Subtle,
                        None,
                        22.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::PickExportFolder);
                    }
                    ui.add_space(4.0);
                    if ios_button(
                        ui,
                        s.btn_open,
                        Some(IosIcon::FolderOpen),
                        IosButtonStyle::Subtle,
                        None,
                        22.0,
                        pal,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::OpenExportFolder(export_dir.clone()));
                    }
                });
            });
        });
    ui.add_space(8.0);

    // 7. Mode Switcher (Photos & Videos vs Dedicated iDock Folder)
    let media_lbl = fmt_media_subtab(lang, overview.media.len());
    let prev_sub = state.sub_tab;
    ios_segmented_control(
        ui,
        "seg_files_subtab",
        &mut state.sub_tab,
        &[
            (FileBridgeSubTab::Media, media_lbl.as_str()),
            (FileBridgeSubTab::Apps, s.files_subtab_idock_dir),
        ],
        32.0,
        pal,
    );
    if state.sub_tab != prev_sub
        && state.sub_tab == FileBridgeSubTab::Apps
        && state.selected_app_bundle.is_none()
    {
        if let Some(preferred) = pick_initial_app(&overview.apps, config) {
            state.selected_app_bundle = Some(preferred.clone());
            let initial_dir = if state.active_platform == DevicePlatform::Android {
                "/sdcard/Download/iDock".to_string()
            } else {
                config
                    .file_bridge_default_dir
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "/Documents/iDock".to_string())
            };
            state.current_app_dir = initial_dir;
            intents.push(UiIntent::SelectShareableApp(preferred));
        }
    }
    ui.add_space(8.0);

    match state.sub_tab {
        FileBridgeSubTab::Media => draw_media_subview(
            ui,
            pal,
            lang,
            state,
            &overview.media,
            config.file_bridge_media_view,
            transferring,
            intents,
        ),
        FileBridgeSubTab::Apps => draw_apps_subview(
            ui,
            pal,
            lang,
            state,
            &overview.apps,
            config,
            transferring,
            intents,
        ),
    }
}
