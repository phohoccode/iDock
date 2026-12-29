use super::helpers::{
    android_dir_for_root, format_android_files_path, format_iphone_files_path,
    parent_documents_dir, parent_sdcard_dir, pick_initial_app,
};
use crate::hub::model::{FileBridgeUiState, UiIntent};
use crate::i18n::{fmt_root_folder, strings};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_hairline, paint_icon, IosButtonStyle, IosIcon,
    IosPalette,
};
use egui::{Align, CornerRadius, CursorIcon, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use idock_core::{format_bytes_human, DevicePlatform, IdockConfig, ResolvedLanguage};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_apps_subview(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    state: &mut FileBridgeUiState,
    apps: &[idock_core::ShareableApp],
    config: &IdockConfig,
    transferring: bool,
    intents: &mut Vec<UiIntent>,
) {
    let s = strings(lang);
    if apps.is_empty() {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(16.0);
                let (r, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                paint_icon(ui.painter(), r, IosIcon::Folder, pal.amber);
                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.files_no_shareable_apps_title)
                        .size(13.8)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(s.files_no_shareable_apps_desc)
                        .size(12.0)
                        .color(pal.text_secondary),
                );
                ui.add_space(12.0);
            });
        });
        return;
    }

    let current_bundle = state
        .selected_app_bundle
        .clone()
        .or_else(|| pick_initial_app(apps, config))
        .unwrap_or_else(|| apps[0].bundle_id.clone());
    let current_app_name = apps
        .iter()
        .find(|a| a.bundle_id == current_bundle)
        .map(|a| a.display_name.clone())
        .unwrap_or_else(|| current_bundle.clone());

    let is_android = state.active_platform == DevicePlatform::Android;
    let default_bundle = if is_android {
        "android:idock"
    } else {
        config
            .file_bridge_default_app
            .as_deref()
            .unwrap_or_else(|| apps[0].bundle_id.as_str())
    };
    let default_dir = if is_android {
        "/sdcard/Download/iDock"
    } else {
        config
            .file_bridge_default_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("/Documents/iDock")
    };
    let is_current_dir_default =
        default_bundle == current_bundle && default_dir == state.current_app_dir;

    let current_path_label = if is_android {
        format_android_files_path(&state.current_app_dir, lang)
    } else {
        format_iphone_files_path(&current_app_name, &state.current_app_dir, lang)
    };
    let folder_title = if is_android {
        match lang {
            ResolvedLanguage::Vi => "Thư mục iDock trên Android",
            ResolvedLanguage::En => "iDock Folder on Android",
        }
    } else {
        s.files_idock_folder_title
    };
    let open_prefix = if is_android {
        match lang {
            ResolvedLanguage::Vi => "Mở trên Android:",
            ResolvedLanguage::En => "Open on Android:",
        }
    } else {
        s.files_open_on_iphone
    };

    // Clean Single-Folder iDock Header Card
    let full_w = ui.available_width();
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_min_width((full_w - 28.0).max(100.0));
            ui.horizontal(|ui| {
                let (ic_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(ui.painter(), ic_rect, IosIcon::Folder, pal.amber);
                ui.label(
                    RichText::new(folder_title)
                        .size(12.8)
                        .strong()
                        .color(pal.text_primary),
                )
                .on_hover_text(s.files_idock_folder_desc);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let toggle_lbl = if state.show_host_app_picker {
                        s.btn_hide_options
                    } else {
                        s.btn_change_location
                    };
                    if ios_button(
                        ui,
                        toggle_lbl,
                        None,
                        IosButtonStyle::Subtle,
                        None,
                        24.0,
                        pal,
                    )
                    .on_hover_text(s.tooltip_change_location)
                    .clicked()
                    {
                        state.show_host_app_picker = !state.show_host_app_picker;
                    }
                });
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new(format!("{open_prefix} {current_path_label}"))
                    .size(11.3)
                    .color(pal.text_tertiary),
            );

            if state.show_host_app_picker {
                ui.add_space(6.0);
                ios_hairline(ui, pal, 0.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.files_located_in)
                            .size(12.0)
                            .color(pal.text_secondary),
                    );
                    egui::ComboBox::from_id_salt("idock_file_bridge_app")
                        .width(155.0)
                        .selected_text(&current_app_name)
                        .show_ui(ui, |ui| {
                            for app in apps {
                                let sel = app.bundle_id == current_bundle;
                                if ui.selectable_label(sel, &app.display_name).clicked() {
                                    state.selected_app_bundle = Some(app.bundle_id.clone());
                                    state.current_app_dir = if is_android {
                                        android_dir_for_root(&app.bundle_id).to_string()
                                    } else {
                                        "/Documents/iDock".to_string()
                                    };
                                    state.confirm_delete_path = None;
                                    intents
                                        .push(UiIntent::SelectShareableApp(app.bundle_id.clone()));
                                }
                            }
                        });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let in_idock_dir = if is_android {
                            state.current_app_dir.starts_with("/sdcard/Download/iDock")
                        } else {
                            state.current_app_dir.starts_with("/Documents/iDock")
                        };
                        let root_lbl = if in_idock_dir {
                            s.btn_view_root
                        } else {
                            s.btn_go_idock
                        };
                        if ios_button(ui, root_lbl, None, IosButtonStyle::Subtle, None, 24.0, pal)
                            .clicked()
                        {
                            let target = if is_android {
                                if in_idock_dir {
                                    "/sdcard".to_string()
                                } else {
                                    "/sdcard/Download/iDock".to_string()
                                }
                            } else if in_idock_dir {
                                "/Documents".to_string()
                            } else {
                                "/Documents/iDock".to_string()
                            };
                            intents.push(UiIntent::NavigateAppDir(target));
                        }
                        if !is_android && !is_current_dir_default {
                            ui.add_space(4.0);
                            if ios_button(
                                ui,
                                s.btn_set_default,
                                Some(IosIcon::Star),
                                IosButtonStyle::Secondary,
                                None,
                                24.0,
                                pal,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::SetDefaultDropTarget {
                                    bundle_id: current_bundle.clone(),
                                    dir: state.current_app_dir.clone(),
                                });
                            }
                        }
                    });
                });
            }
        });
    ui.add_space(6.0);

    // Breadcrumb + Upload / New Folder Toolbar
    ui.horizontal(|ui| {
        let can_go_back = if is_android {
            state.current_app_dir != "/sdcard" && !state.current_app_dir.is_empty()
        } else {
            state.current_app_dir != "/Documents/iDock" && state.current_app_dir != "/Documents"
        };
        if can_go_back
            && ios_button(
                ui,
                s.btn_back,
                Some(IosIcon::ArrowLeft),
                IosButtonStyle::Subtle,
                None,
                26.0,
                pal,
            )
            .clicked()
        {
            let parent = if is_android {
                parent_sdcard_dir(&state.current_app_dir)
            } else {
                parent_documents_dir(&state.current_app_dir)
            };
            intents.push(UiIntent::NavigateAppDir(parent));
        }
        let crumb_lbl = if is_android {
            let sub = state
                .current_app_dir
                .strip_prefix("/sdcard")
                .unwrap_or("")
                .trim_start_matches('/');
            if sub.is_empty() {
                match lang {
                    ResolvedLanguage::Vi => "Bộ nhớ trong".to_string(),
                    ResolvedLanguage::En => "Internal Storage".to_string(),
                }
            } else {
                sub.replace('/', " › ")
            }
        } else {
            let crumb = state
                .current_app_dir
                .strip_prefix("/Documents")
                .unwrap_or("")
                .trim_start_matches('/');
            if crumb.is_empty() {
                fmt_root_folder(lang, &current_app_name)
            } else {
                crumb.replace('/', " › ")
            }
        };
        ui.label(
            RichText::new(crumb_lbl)
                .size(12.2)
                .strong()
                .color(pal.text_secondary),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_enabled_ui(!transferring, |ui| {
                if ios_button(
                    ui,
                    s.btn_send_files,
                    Some(IosIcon::Upload),
                    IosButtonStyle::Primary,
                    None,
                    26.0,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::PickAndUploadFiles);
                }
                ui.add_space(6.0);
                if ios_button(
                    ui,
                    s.btn_new_folder,
                    Some(IosIcon::FolderPlus),
                    IosButtonStyle::Secondary,
                    None,
                    26.0,
                    pal,
                )
                .clicked()
                {
                    state.show_new_folder_input = !state.show_new_folder_input;
                    state.new_folder_name.clear();
                }
            });
        });
    });

    if state.show_new_folder_input {
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.files_folder_name_label)
                        .size(12.2)
                        .color(pal.text_secondary),
                );
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.new_folder_name)
                        .desired_width(230.0)
                        .hint_text(s.files_folder_name_hint),
                );
                let enter_pressed =
                    te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ios_button(
                    ui,
                    s.btn_create,
                    None,
                    IosButtonStyle::Primary,
                    None,
                    26.0,
                    pal,
                )
                .clicked()
                    || enter_pressed)
                    && !state.new_folder_name.trim().is_empty()
                {
                    let name = state.new_folder_name.trim().to_string();
                    state.show_new_folder_input = false;
                    state.new_folder_name.clear();
                    intents.push(UiIntent::CreateAppFolder(name));
                }
                if ios_button(
                    ui,
                    s.btn_cancel,
                    None,
                    IosButtonStyle::Subtle,
                    None,
                    26.0,
                    pal,
                )
                .clicked()
                {
                    state.show_new_folder_input = false;
                    state.new_folder_name.clear();
                }
            });
        });
    }
    ui.add_space(6.0);

    // Tall Entries List Card (with 1-click default star right on each folder row!)
    let full_w = ui.available_width();
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width((full_w - 28.0).max(100.0));
            if state.app_loading {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.add(egui::Spinner::new().size(20.0).color(pal.accent));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(s.files_loading_dir)
                            .size(12.2)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(24.0);
                });
                return;
            }
            if state.app_entries.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new(s.files_dir_empty_hint)
                            .size(12.3)
                            .color(pal.text_secondary),
                    );
                    ui.add_space(24.0);
                });
                return;
            }

            let total = state.app_entries.len();
            let mut next_confirm_delete = state.confirm_delete_path.clone();
            let list_h = (ui.available_height() - 10.0).clamp(220.0, 390.0);
            egui::ScrollArea::vertical()
                .id_salt("app_files_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show_rows(ui, 31.0, total, |ui, row_range| {
                    for idx in row_range {
                        let entry = &state.app_entries[idx];
                        let confirming_del =
                            next_confirm_delete.as_deref() == Some(entry.path.as_str());
                        let is_this_folder_default = entry.is_dir
                            && default_bundle == current_bundle
                            && default_dir == entry.path;

                        ui.horizontal(|ui| {
                            let (ic_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            if entry.is_dir {
                                paint_icon(ui.painter(), ic_rect, IosIcon::Folder, pal.amber);
                                let name_resp = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(&entry.name)
                                                .size(12.8)
                                                .strong()
                                                .color(pal.text_primary),
                                        )
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                if name_resp.clicked() {
                                    next_confirm_delete = None;
                                    intents.push(UiIntent::NavigateAppDir(entry.path.clone()));
                                }
                                if is_this_folder_default {
                                    ios_badge(ui, Some(IosIcon::Star), s.badge_default, pal.accent);
                                }
                            } else {
                                paint_icon(ui.painter(), ic_rect, IosIcon::FileText, pal.accent);
                                ui.label(
                                    RichText::new(&entry.name)
                                        .size(12.5)
                                        .color(pal.text_primary),
                                );
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if confirming_del {
                                    if ios_button(
                                        ui,
                                        s.btn_cancel,
                                        None,
                                        IosButtonStyle::Subtle,
                                        None,
                                        24.0,
                                        pal,
                                    )
                                    .clicked()
                                    {
                                        next_confirm_delete = None;
                                    }
                                    ui.add_space(4.0);
                                    if ios_button(
                                        ui,
                                        s.btn_confirm_delete,
                                        None,
                                        IosButtonStyle::Destructive,
                                        None,
                                        24.0,
                                        pal,
                                    )
                                    .clicked()
                                    {
                                        next_confirm_delete = None;
                                        intents.push(UiIntent::DeleteAppEntry {
                                            remote_path: entry.path.clone(),
                                            is_dir: entry.is_dir,
                                        });
                                    }
                                } else {
                                    ui.add_enabled_ui(!transferring, |ui| {
                                        if ios_button(
                                            ui,
                                            s.btn_delete,
                                            Some(IosIcon::Trash),
                                            IosButtonStyle::Subtle,
                                            None,
                                            24.0,
                                            pal,
                                        )
                                        .clicked()
                                        {
                                            next_confirm_delete = Some(entry.path.clone());
                                        }
                                        if entry.is_dir && !is_this_folder_default {
                                            ui.add_space(4.0);
                                            if ios_button(
                                                ui,
                                                s.badge_default,
                                                Some(IosIcon::Star),
                                                IosButtonStyle::Secondary,
                                                None,
                                                24.0,
                                                pal,
                                            )
                                            .on_hover_text(s.tooltip_set_default_dir)
                                            .clicked()
                                            {
                                                intents.push(UiIntent::SetDefaultDropTarget {
                                                    bundle_id: current_bundle.clone(),
                                                    dir: entry.path.clone(),
                                                });
                                            }
                                        } else if !entry.is_dir {
                                            ui.add_space(4.0);
                                            if ios_button(
                                                ui,
                                                s.btn_download_short,
                                                Some(IosIcon::Download),
                                                IosButtonStyle::Secondary,
                                                None,
                                                24.0,
                                                pal,
                                            )
                                            .clicked()
                                            {
                                                intents.push(UiIntent::DownloadAppFile {
                                                    remote_path: entry.path.clone(),
                                                    size_bytes: entry.size_bytes,
                                                });
                                            }
                                        }
                                    });
                                    ui.add_space(6.0);
                                    if !entry.is_dir {
                                        ui.label(
                                            RichText::new(format_bytes_human(entry.size_bytes))
                                                .size(11.3)
                                                .color(pal.text_tertiary),
                                        );
                                    }
                                }
                            });
                        });
                        if idx + 1 < total {
                            ios_hairline(ui, pal, 24.0);
                        }
                    }
                });
            state.confirm_delete_path = next_confirm_delete;
        });
}
