use crate::hub::model::{HubDoctorSummary, UiIntent};
use crate::ios_ui::{
    glass_card_full, ios_badge, ios_button, ios_hairline, ios_split_row, IosButtonStyle, IosIcon,
    IosPalette,
};
use egui::{Align, Layout, RichText};
use idock_diagnostics::{CheckStatus, DiagnosticCheck};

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
            RichText::new("KIỂM TRA HỆ THỐNG")
                .size(11.2)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if doctor_running {
                ui.add(egui::Spinner::new().size(15.0).color(pal.accent));
            } else if ios_button(
                ui,
                "Quét lại",
                Some(IosIcon::Refresh),
                IosButtonStyle::Secondary,
                None,
                28.0,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::RunDoctor);
            }
        });
    });
    ui.add_space(8.0);

    let Some(doc) = doctor else {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Kiểm tra nhanh kết nối & máy tính")
                        .size(14.5)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Tự kiểm tra kết nối cáp USB, Wi-Fi, tường lửa và khả năng hiển thị trên máy tính của bạn.",
                    )
                    .color(pal.text_secondary)
                    .size(12.3),
                );
                ui.add_space(12.0);
                if ios_button(
                    ui,
                    "Kiểm tra ngay",
                    Some(IosIcon::ShieldCheck),
                    IosButtonStyle::Primary,
                    None,
                    34.0,
                    pal,
                )
                .clicked()
                {
                    intents.push(UiIntent::RunDoctor);
                }
                ui.add_space(6.0);
            });
        });
        return;
    };

    // Hide optional legacy WDA runner check (E501) in GUI — iDock connects natively without WDA.
    let visible_checks: Vec<&DiagnosticCheck> = doc
        .report
        .checks
        .iter()
        .filter(|c| c.code != "E501")
        .collect();

    let fail_count = visible_checks
        .iter()
        .filter(|c| c.status == CheckStatus::Fail)
        .count();
    let warn_count = visible_checks
        .iter()
        .filter(|c| c.status == CheckStatus::Warn)
        .count();

    // Clean top summary strip
    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            let (badge_txt, badge_col, summary_txt) = if fail_count > 0 {
                (
                    format!("Cần sửa ({fail_count})"),
                    pal.red,
                    "Một vài mục cần hoàn tất để kết nối mượt mà nhất.",
                )
            } else if warn_count > 0 {
                (
                    format!("Lưu ý ({warn_count})"),
                    pal.amber,
                    "Hệ thống cơ bản sẵn sàng, có vài điểm nhỏ nên kiểm tra.",
                )
            } else {
                (
                    "Sẵn sàng".to_string(),
                    pal.green,
                    "Máy tính và iPhone đều đã sẵn sàng kết nối.",
                )
            };
            ios_badge(ui, None, &badge_txt, badge_col);
            ui.add_space(4.0);
            ui.label(
                RichText::new(summary_txt)
                    .size(12.2)
                    .color(pal.text_secondary),
            );
        });
    });
    ui.add_space(10.0);

    glass_card_full(ui, pal, |ui| {
        let total = visible_checks.len();
        for (idx, check) in visible_checks.iter().enumerate() {
            let (lbl, col) = match check.status {
                CheckStatus::Pass => ("Tốt", pal.green),
                CheckStatus::Warn => ("Lưu ý", pal.amber),
                CheckStatus::Fail => ("Cần sửa", pal.red),
                CheckStatus::Skipped => ("Chưa cần", pal.text_tertiary),
            };
            let (title_vi, summary_vi, hint_vi) = friendly_check_copy(check);
            let fix_opt = check
                .fix_action
                .as_ref()
                .filter(|_| check.status != CheckStatus::Pass && !is_busy);

            if let Some(action) = fix_opt {
                ios_split_row(
                    ui,
                    92.0,
                    12.0,
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            ios_badge(ui, None, lbl, col);
                            ui.label(
                                RichText::new(title_vi)
                                    .strong()
                                    .size(13.2)
                                    .color(pal.text_primary),
                            );
                        });
                    },
                    |ui| {
                        if ios_button(
                            ui,
                            "Sửa ngay",
                            None,
                            IosButtonStyle::Primary,
                            Some(88.0),
                            28.0,
                            pal,
                        )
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
                        RichText::new(title_vi)
                            .strong()
                            .size(13.2)
                            .color(pal.text_primary),
                    );
                });
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(summary_vi)
                    .size(12.1)
                    .color(pal.text_secondary),
            );
            if let Some(hint) = hint_vi {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("Cách xử lý: {hint}"))
                        .size(11.5)
                        .color(pal.text_tertiary),
                );
            }
            if idx + 1 < total {
                ios_hairline(ui, pal, 0.0);
            }
        }
    });
}

/// Translates technical `idock-diagnostics` check items into plain, friendly Vietnamese
/// for everyday users in the Control Hub GUI (leaving `idock doctor` CLI untouched).
fn friendly_check_copy(
    check: &DiagnosticCheck,
) -> (&'static str, &'static str, Option<&'static str>) {
    match check.code.as_str() {
        "E101" => (
            "Dịch vụ kết nối Apple",
            match check.status {
                CheckStatus::Pass => "Ứng dụng hỗ trợ kết nối iPhone của Apple đang chạy bình thường.",
                CheckStatus::Warn => "Chưa kiểm tra được trạng thái dịch vụ Apple trên máy.",
                _ => "Chưa bật hoặc chưa cài ứng dụng Apple Devices trên Windows.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Cài và mở ứng dụng Apple Devices từ Microsoft Store rồi cắm lại cáp."),
            },
        ),
        "E102" => (
            "Cổng kết nối cáp USB",
            match check.status {
                CheckStatus::Pass => "Kết nối cáp USB trên máy tính đã sẵn sàng.",
                _ => "Không kết nối được với cổng USB của dịch vụ Apple.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Mở lại Apple Devices hoặc bấm Sửa ngay nếu có."),
            },
        ),
        "E201" | "E202" => (
            "Nhận diện iPhone",
            match check.status {
                CheckStatus::Pass => "Đã tìm thấy iPhone và sẵn sàng kết nối.",
                CheckStatus::Warn => "Tìm thấy iPhone nhưng cần mở khóa hoặc bấm Tin cậy trên máy.",
                _ => "Chưa thấy iPhone qua cáp USB hay Wi-Fi.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Cắm cáp USB, mở khóa màn hình iPhone và chọn Tin cậy máy tính này."),
            },
        ),
        "E301" => (
            "Chế độ nhà phát triển",
            match check.status {
                CheckStatus::Pass => "Đã bật — sẵn sàng điều khiển chuột và bàn phím từ máy tính.",
                CheckStatus::Skipped => "Sẽ tự kiểm tra khi bạn cắm cáp iPhone.",
                _ => "Chưa bật trên iPhone (vẫn có thể xem màn hình qua AirPlay).",
            },
            match check.status {
                CheckStatus::Pass | CheckStatus::Skipped => None,
                _ => Some("Vào Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển trên iPhone để bật."),
            },
        ),
        "E401" => (
            "Quyền điều khiển iPhone",
            match check.status {
                CheckStatus::Pass => "iPhone đã sẵn sàng truyền hình ảnh và nhận thao tác trực tiếp.",
                CheckStatus::Skipped => "Sẽ tự kiểm tra khi kết nối iPhone.",
                _ => "Cần kích hoạt lại quyền kết nối sau khi khởi động lại iPhone.",
            },
            match check.status {
                CheckStatus::Pass | CheckStatus::Skipped => None,
                _ => Some("Cắm cáp USB và bấm nút Kết nối hoặc Kích hoạt ở tab Thiết bị."),
            },
        ),
        "E601" => (
            "Tường lửa & tìm máy không dây",
            match check.status {
                CheckStatus::Pass => "Windows đã cho phép iDock kết nối không dây trong mạng nội bộ.",
                _ => "Tường lửa Windows có thể đang chặn kết nối Wi-Fi hoặc AirPlay.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Bấm Sửa ngay để tự động mở quyền cho iDock trong tường lửa Windows."),
            },
        ),
        "E701" => (
            "Mạng Wi-Fi nội bộ",
            match check.status {
                CheckStatus::Pass => "Mạng Wi-Fi nội bộ hoạt động tốt, sẵn sàng kết nối không dây.",
                _ => "Chưa thấy iPhone trong cùng mạng Wi-Fi.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Đảm bảo iPhone và máy tính đang dùng chung một mạng Wi-Fi."),
            },
        ),
        "E801" => (
            "Card đồ họa hiển thị",
            match check.status {
                CheckStatus::Pass => "Card đồ họa hỗ trợ tăng tốc hiển thị mượt mà.",
                _ => "Chưa bật được tăng tốc đồ họa trên máy tính.",
            },
            match check.status {
                CheckStatus::Pass => None,
                _ => Some("Cập nhật driver card đồ họa Windows rồi kiểm tra lại."),
            },
        ),
        "E802" => (
            "Bộ giải mã hình ảnh Windows",
            match check.status {
                CheckStatus::Pass => "Windows đã sẵn sàng giải mã hình ảnh sắc nét từ iPhone.",
                CheckStatus::Warn => "Thiếu gói mở rộng hình ảnh chất lượng cao (HEVC) của Windows.",
                _ => "Windows đang thiếu thành phần phát video cần thiết.",
            },
            match check.status {
                CheckStatus::Pass => None,
                CheckStatus::Warn => Some("Cài gói HEVC Video Extensions từ Microsoft Store để dùng kết nối trực tiếp."),
                _ => Some("Cài Media Feature Pack trong Cài đặt Windows rồi khởi động lại máy."),
            },
        ),
        _ => (
            "Kiểm tra hệ thống",
            match check.status {
                CheckStatus::Pass => "Hoạt động bình thường.",
                _ => "Cần kiểm tra thêm.",
            },
            None,
        ),
    }
}
