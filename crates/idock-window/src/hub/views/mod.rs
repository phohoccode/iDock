mod devices;
mod doctor;
mod settings;

use crate::hub::model::{HubDoctorSummary, HubMirrorRequest, HubTab, MergedDevice, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_circle_icon_button, ios_control_tile, ios_pill_button,
    paint_dynamic_island_centered, paint_floating_tab_bar, IosIcon, IosPalette,
};
use devices::draw_ios_devices_tab;
use doctor::draw_ios_doctor_tab;
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use idock_core::{HardwareButton, IdockConfig};
pub(crate) use settings::configure_vietnamese_fonts;
use settings::draw_ios_settings_tab;

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_ios_control_hub(
    ctx: &egui::Context,
    pal: IosPalette,
    tab: &mut HubTab,
    mini_mode: bool,
    devices: &[MergedDevice],
    scanning: bool,
    busy_label: Option<&str>,
    toast: Option<(bool, &str)>,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    live_snap: Option<&idock_core::TelemetrySnapshot>,
    recovery_note: Option<&str>,
    connect_error: Option<&idock_core::LocalizedError>,
    can_retry_wifi: bool,
    doctor: Option<&HubDoctorSummary>,
    doctor_running: bool,
    audio_devices: &[String],
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    // Outer transparent frame -> paints the 28px rounded Apple Liquid Glass window shell
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin::same(5)),
        )
        .show(ctx, |ui| {
            Frame::new()
                .fill(pal.shell_bg)
                .stroke(Stroke::new(1.0_f32, pal.shell_border))
                .corner_radius(CornerRadius::same(28))
                .inner_margin(Margin::symmetric(18, 14))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());

                    // 1. Frameless Apple Top Bar (Left Refresh + Mathematically Centered Dynamic Island + Right Window Circles)
                    let bar_h = 32.0;
                    let (bar_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), bar_h),
                        Sense::hover(),
                    );

                    // Left: Refresh circle (or spacer in mini mode)
                    if !mini_mode {
                        let left_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(bar_rect.left(), bar_rect.center().y - 14.0),
                            Vec2::splat(28.0),
                        );
                        ui.scope_builder(egui::UiBuilder::new().max_rect(left_rect), |ui| {
                            if scanning {
                                ui.centered_and_justified(|ui| {
                                    ui.add(egui::Spinner::new().size(16.0).color(pal.accent));
                                });
                            } else if ios_circle_icon_button(
                                ui,
                                IosIcon::Refresh,
                                28.0,
                                pal,
                                false,
                                "Làm mới danh sách thiết bị",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RescanDevices);
                            }
                        });
                    }

                    // Right: 3 circular glass window controls flush-right
                    let right_w = 26.0 * 3.0 + 6.0 * 2.0;
                    let right_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(bar_rect.right() - right_w, bar_rect.center().y - 13.0),
                        Vec2::new(right_w, 26.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if ios_circle_icon_button(
                                ui,
                                if mini_mode {
                                    IosIcon::Expand
                                } else {
                                    IosIcon::Collapse
                                },
                                26.0,
                                pal,
                                false,
                                if mini_mode {
                                    "Mở rộng Control Hub"
                                } else {
                                    "Thu gọn thành thanh Mini"
                                },
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::ToggleMiniMode);
                            }
                            if ios_circle_icon_button(
                                ui,
                                IosIcon::Minimize,
                                26.0,
                                pal,
                                false,
                                "Thu nhỏ xuống Taskbar",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::MinimizeWindow);
                            }
                            if ios_circle_icon_button(
                                ui,
                                IosIcon::Close,
                                26.0,
                                pal,
                                true,
                                "Đóng iDock",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::CloseApp);
                            }
                        });
                    });

                    // Center: Dynamic Island mathematically dead-centered on bar_rect.center()
                    let island_live =
                        phone_live.map(|(_, fps, _, _, backend, _, _)| (*fps, backend.as_str()));
                    paint_dynamic_island_centered(
                        ui.painter(),
                        bar_rect.center(),
                        busy_label,
                        toast,
                        island_live,
                        pal,
                        ctx.input(|i| i.time),
                    );

                    // Smooth window drag across the top header & Dynamic Island
                    let drag_zone = egui::Rect::from_min_max(
                        egui::Pos2::new(bar_rect.left() + 34.0, bar_rect.top() - 4.0),
                        egui::Pos2::new(bar_rect.right() - right_w - 6.0, bar_rect.bottom() + 4.0),
                    );
                    let drag_resp = ui.interact(drag_zone, ui.id().with("hub_drag"), Sense::drag());
                    if drag_resp.drag_started() {
                        intents.push(UiIntent::DragWindow);
                    }

                    ui.add_space(12.0);

                    if mini_mode {
                        draw_ios_mini_bar(ui, pal, phone_live, intents);
                        return;
                    }

                    // 2. Scrollable Body (reserving enough clean room for Floating Tab Bar + Author Footer)
                    let tab_bar_reserve = 86.0;
                    let body_h = (ui.available_height() - tab_bar_reserve).max(120.0);
                    ui.allocate_ui(Vec2::new(ui.available_width(), body_h), |ui| {
                        egui::ScrollArea::vertical()
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                            )
                            .auto_shrink([false, false])
                            .show(ui, |ui| match *tab {
                                HubTab::Devices => draw_ios_devices_tab(
                                    ui,
                                    pal,
                                    devices,
                                    busy_label.is_some(),
                                    phone_live,
                                    live_snap,
                                    recovery_note,
                                    connect_error,
                                    can_retry_wifi,
                                    ffmpeg_available,
                                    config,
                                    intents,
                                ),
                                HubTab::Doctor => draw_ios_doctor_tab(
                                    ui,
                                    pal,
                                    doctor,
                                    doctor_running,
                                    busy_label.is_some(),
                                    live_snap,
                                    intents,
                                ),
                                HubTab::Settings => draw_ios_settings_tab(
                                    ui,
                                    pal,
                                    audio_devices,
                                    ffmpeg_available,
                                    config,
                                    intents,
                                ),
                            });
                    });

                    // 3. Bottom iOS Floating Liquid Glass Pill Tab Bar + Subtle Author Footer
                    ui.add_space(6.0);
                    let items = [
                        (HubTab::Devices, IosIcon::Phone, "Thiết bị"),
                        (HubTab::Doctor, IosIcon::ShieldCheck, "Chẩn đoán"),
                        (HubTab::Settings, IosIcon::Sliders, "Cài đặt"),
                    ];
                    if paint_floating_tab_bar(ui, tab, &items, pal)
                        && *tab == HubTab::Doctor
                        && doctor.is_none()
                        && !doctor_running
                    {
                        intents.push(UiIntent::RunDoctor);
                    }
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        let resp = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(concat!(
                                        "iDock v",
                                        env!("CARGO_PKG_VERSION"),
                                        " · by phohoccode"
                                    ))
                                    .size(11.0)
                                    .color(pal.text_tertiary),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_text("Mở https://github.com/phohoccode/iDock");
                        if resp.clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(
                                "https://github.com/phohoccode/iDock",
                            ));
                        }
                    });
                });
        });
}

fn draw_ios_mini_bar(
    ui: &mut egui::Ui,
    pal: IosPalette,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    intents: &mut Vec<UiIntent>,
) {
    if let Some((_, _fps, _dec, _kbps, _backend, on_top, is_land)) = phone_live {
        let gap = 6.0;
        let tile_w = ((ui.available_width() - gap * 6.0) / 7.0).max(48.0);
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
            if ios_control_tile(ui, tile_w, tile_h, IosIcon::Lock, "Khóa", false, false, pal)
                .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Lock));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Rotate,
                "Xoay",
                *is_land,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneRotate);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Camera,
                "Chụp",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScreenshot);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Pin,
                "Ghim",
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
                IosIcon::Disconnect,
                "Ngắt",
                false,
                true,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::StopMirror);
            }
        });
    } else {
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Chưa kết nối iPhone")
                        .color(pal.text_secondary)
                        .size(13.5),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_pill_button(ui, "Kết nối", pal.accent, Color32::WHITE, 88.0, 32.0)
                        .clicked()
                    {
                        intents.push(UiIntent::StartMirror(HubMirrorRequest::AutoBest));
                    }
                });
            });
        });
    }
}
