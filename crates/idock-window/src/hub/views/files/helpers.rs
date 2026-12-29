use crate::hub::model::{FileBridgeSubTab, FileBridgeUiState};
use crate::i18n::strings;
use crate::ios_ui::IosPalette;
use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2};
use idock_core::{DevicePlatform, IdockConfig, ResolvedLanguage};

pub(super) fn format_android_files_path(dir: &str, lang: ResolvedLanguage) -> String {
    let prefix = match lang {
        ResolvedLanguage::Vi => "Bộ nhớ trong",
        ResolvedLanguage::En => "Internal Storage",
    };
    let sub = dir
        .strip_prefix("/sdcard")
        .unwrap_or("")
        .trim_start_matches('/');
    if sub.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix} › {}", sub.replace('/', " › "))
    }
}

pub(super) fn android_dir_for_root(root_id: &str) -> &'static str {
    match root_id {
        "android:idock" => "/sdcard/Download/iDock",
        "android:download" => "/sdcard/Download",
        "android:documents" => "/sdcard/Documents",
        "android:dcim" => "/sdcard/DCIM",
        "android:sdcard" => "/sdcard",
        _ => "/sdcard/Download/iDock",
    }
}

pub(super) fn parent_sdcard_dir(current: &str) -> String {
    let trimmed = current.trim_end_matches('/');
    if trimmed == "/sdcard" || trimmed.is_empty() {
        return "/sdcard".to_string();
    }
    match trimmed.rfind('/') {
        Some(idx) if idx >= "/sdcard".len() => trimmed[..idx].to_string(),
        _ => "/sdcard".to_string(),
    }
}

pub(super) fn format_iphone_files_path(
    app_name: &str,
    dir: &str,
    lang: ResolvedLanguage,
) -> String {
    let prefix = strings(lang).ios_files_root_prefix;
    let sub = dir
        .strip_prefix("/Documents")
        .unwrap_or("")
        .trim_start_matches('/');
    if sub.is_empty() {
        format!("{prefix} › {app_name}")
    } else {
        format!("{prefix} › {app_name} › {}", sub.replace('/', " › "))
    }
}

pub(in crate::hub::views) fn format_active_drop_destination(
    state: &FileBridgeUiState,
    config: &IdockConfig,
    lang: ResolvedLanguage,
) -> String {
    if state.active_platform == DevicePlatform::Android {
        let dir = if state.sub_tab == FileBridgeSubTab::Apps
            && state.current_app_dir.starts_with("/sdcard")
        {
            state.current_app_dir.as_str()
        } else {
            "/sdcard/Download/iDock"
        };
        return format_android_files_path(dir, lang);
    }
    if state.sub_tab == FileBridgeSubTab::Apps {
        let app = state
            .selected_app_name()
            .unwrap_or_else(|| "iPhone".to_string());
        return format_iphone_files_path(&app, &state.current_app_dir, lang);
    }
    let default_dir = config
        .file_bridge_default_dir
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("/Documents/iDock");
    let app_name = state
        .overview
        .as_ref()
        .and_then(|ov| {
            config
                .file_bridge_default_app
                .as_deref()
                .and_then(|saved| ov.apps.iter().find(|a| a.bundle_id == saved))
                .or_else(|| ov.apps.first())
                .map(|a| a.display_name.clone())
        })
        .unwrap_or_else(|| "iPhone".to_string());
    format_iphone_files_path(&app_name, default_dir, lang)
}

pub(super) fn paint_progress_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    fill_col: Color32,
    pal: IosPalette,
) {
    let f = fraction.clamp(0.0, 1.0);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 6.0), Sense::hover());
    let track_bg = if pal.is_dark {
        Color32::from_rgb(36, 40, 54)
    } else {
        Color32::from_rgb(228, 232, 242)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), track_bg);
    let fill_w = (rect.width() * f).max(if f > 0.0 { 6.0 } else { 0.0 });
    if fill_w > 0.0 {
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
        p.rect(
            fill_rect,
            CornerRadius::same(3),
            fill_col,
            Stroke::NONE,
            StrokeKind::Inside,
        );
    }
}

pub(super) fn compact_path_display(path: &std::path::Path) -> String {
    let s = path.display().to_string();
    let parts: Vec<&str> = s.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    if parts.len() > 2 {
        format!("…\\{}\\{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        s
    }
}

pub(super) fn parent_documents_dir(current: &str) -> String {
    let trimmed = current.trim_end_matches('/');
    if trimmed == "/Documents" || trimmed.is_empty() {
        return "/Documents".to_string();
    }
    match trimmed.rfind('/') {
        Some(idx) if idx >= "/Documents".len() => trimmed[..idx].to_string(),
        _ => "/Documents".to_string(),
    }
}

pub(crate) fn pick_initial_app(
    apps: &[idock_core::ShareableApp],
    config: &IdockConfig,
) -> Option<String> {
    if let Some(ref saved) = config.file_bridge_default_app {
        if apps.iter().any(|a| &a.bundle_id == saved) {
            return Some(saved.clone());
        }
    }
    apps.first().map(|a| a.bundle_id.clone())
}
