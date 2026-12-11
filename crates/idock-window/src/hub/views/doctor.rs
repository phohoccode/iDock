use crate::hub::model::{HubDoctorSummary, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_hairline, ios_pill_button, ios_split_row, IosPalette,
};
use egui::{Align, Color32, Layout, RichText};
use idock_diagnostics::CheckStatus;

pub(super) fn draw_ios_doctor_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    doctor: Option<&HubDoctorSummary>,
    doctor_running: bool,
    is_busy: bool,
    intents: &mut Vec<UiIntent>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("CHẨN ĐOÁN 8 TẦNG")
                .size(11.5)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if doctor_running {
                ui.add(egui::Spinner::new().size(15.0).color(pal.accent));
            } else if ios_pill_button(ui, "Quét lại", pal.accent, Color32::WHITE, 78.0, 28.0)
                .clicked()
            {
                intents.push(UiIntent::RunDoctor);
            }
        });
    });
    ui.add_space(8.0);

    let Some(doc) = doctor else {
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new("Bấm \"Quét lại\" để kiểm tra Apple Devices, usbmuxd, Pairing, Developer Mode, DDI, Firewall, LAN và GPU/WMF.")
                    .color(pal.text_secondary)
                    .size(13.0),
            );
        });
        return;
    };

    glass_card_full(ui, pal, |ui| {
        let total = doc.report.checks.len();
        for (idx, check) in doc.report.checks.iter().enumerate() {
            let (lbl, col) = match check.status {
                CheckStatus::Pass => ("OK", pal.green),
                CheckStatus::Warn => ("CHÚ Ý", pal.amber),
                CheckStatus::Fail => ("LỖI", pal.red),
                CheckStatus::Skipped => ("BỎ QUA", pal.text_tertiary),
            };
            let fix_opt = check
                .fix_action
                .as_ref()
                .filter(|_| check.status != CheckStatus::Pass && !is_busy);

            if let Some(action) = fix_opt {
                ios_split_row(
                    ui,
                    82.0,
                    14.0,
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            ios_badge(ui, None, lbl, col);
                            ui.label(
                                RichText::new(&check.title)
                                    .strong()
                                    .size(13.3)
                                    .color(pal.text_primary),
                            );
                        });
                    },
                    |ui| {
                        if ios_pill_button(ui, "Sửa ngay", pal.accent, Color32::WHITE, 80.0, 26.0)
                            .clicked()
                        {
                            intents.push(UiIntent::ApplyDoctorFix(action.clone()));
                        }
                    },
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    ios_badge(ui, None, lbl, col);
                    ui.label(
                        RichText::new(&check.title)
                            .strong()
                            .size(13.3)
                            .color(pal.text_primary),
                    );
                });
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(&check.summary)
                    .size(12.2)
                    .color(pal.text_secondary),
            );
            if let Some(rem) = &check.remediation {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("Gợi ý: {rem}"))
                        .size(11.6)
                        .color(pal.text_tertiary),
                );
            }
            if idx + 1 < total {
                ios_hairline(ui, pal, 0.0);
            }
        }
    });
}
