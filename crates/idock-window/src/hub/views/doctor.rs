use crate::hub::model::{HubDoctorSummary, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_hairline, ios_pill_button, ios_split_row, IosPalette,
};
use egui::{Align, Color32, Layout, RichText};
use idock_core::TelemetrySnapshot;
use idock_diagnostics::CheckStatus;

pub(super) fn draw_ios_doctor_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    doctor: Option<&HubDoctorSummary>,
    doctor_running: bool,
    is_busy: bool,
    live_snap: Option<&TelemetrySnapshot>,
    intents: &mut Vec<UiIntent>,
) {
    if let Some(snap) = live_snap {
        ui.label(
            RichText::new("TELEMETRY FPS NÂNG CAO (LIVE)")
                .size(11.5)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            let neg_s = snap
                .negotiated_fps
                .map(|v| format!("{v} FPS"))
                .unwrap_or_else(|| "Đang đo".into());
            let hz_s = snap
                .monitor_refresh_hz
                .map(|h| format!("{h:.0} Hz"))
                .unwrap_or_else(|| "Không rõ".into());
            let cpu_s = snap
                .cpu_usage_pct
                .map(|c| format!("{c:.1}%"))
                .unwrap_or_else(|| "n/a".into());
            let gpu_s = snap
                .gpu_usage_pct
                .map(|g| format!("{g:.1}%"))
                .unwrap_or_else(|| "n/a".into());
            let av_s = match (snap.av_offset_ms, snap.av_drift_ppm) {
                (Some(off), Some(ppm)) => {
                    format!("{} ({off:+.1} ms, {ppm:+.1} ppm)", snap.av_sync_state)
                }
                (Some(off), None) => format!("{} ({off:+.1} ms)", snap.av_sync_state),
                _ => snap.av_sync_state.clone(),
            };

            let rows: [(&str, String); 9] = [
                (
                    "Requested / Negotiated",
                    format!("{} FPS  →  {}", snap.requested_fps, neg_s),
                ),
                (
                    "Source / Recv / Dec",
                    format!(
                        "{:.1} / {:.1} / {:.1} FPS",
                        snap.source_fps, snap.received_fps, snap.fps
                    ),
                ),
                (
                    "Unique Presented / GPU",
                    format!(
                        "{:.1} / {:.1} FPS  (Màn hình {hz_s})",
                        snap.unique_presented_fps, snap.gpu_render_fps
                    ),
                ),
                (
                    "Frame Time (P50/95/99)",
                    format!(
                        "{:.1} / {:.1} / {:.1} ms  (1% Low: {:.1} FPS)",
                        snap.frame_time_p50_ms,
                        snap.frame_time_p95_ms,
                        snap.frame_time_p99_ms,
                        snap.fps_1pct_low
                    ),
                ),
                (
                    "Decode Lat (P50/95/99)",
                    format!(
                        "{:.2} / {:.2} / {:.2} ms",
                        snap.decode_p50_ms, snap.decode_p95_ms, snap.decode_p99_ms
                    ),
                ),
                (
                    "Present Lat (Avg/P95)",
                    format!("{:.2} / {:.2} ms", snap.present_ms, snap.present_p95_ms),
                ),
                (
                    "Duplicate / Dropped",
                    format!(
                        "{} trùng  ·  {} rớt (c:{} / d:{})",
                        snap.duplicate_presents,
                        snap.frames_dropped,
                        snap.compressed_drops,
                        snap.decoded_drops
                    ),
                ),
                (
                    "CPU / GPU Usage",
                    format!("CPU {cpu_s}  ·  GPU {gpu_s} ({})", snap.gpu_adapter),
                ),
                (
                    "Audio & A/V Drift",
                    format!(
                        "Underrun {} / Overrun {}  ·  {av_s}",
                        snap.audio_underruns, snap.audio_overruns
                    ),
                ),
            ];

            for (i, (k, v)) in rows.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*k).size(11.8).color(pal.text_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(v).size(11.8).strong().color(pal.text_primary));
                    });
                });
                if i + 1 < rows.len() {
                    ui.add_space(3.0);
                }
            }

            if let Some(reason) = &snap.fps_fallback_reason {
                ios_hairline(ui, pal, 0.0);
                ui.label(RichText::new(reason).size(11.2).color(pal.amber));
            }
        });
        ui.add_space(12.0);
    }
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
