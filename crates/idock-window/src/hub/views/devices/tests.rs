use super::*;
use idock_core::config::UiThemeMode;
use idock_core::DevicePlatform;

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
