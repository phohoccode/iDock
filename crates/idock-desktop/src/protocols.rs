use crate::state::DesktopAppState;
use idock_core::DevicePlatform;
use idock_window::{read_cached_thumb, write_cached_thumb, HubBackendCallbacks};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tauri::http::{header, Response, StatusCode};
use tauri::{Manager, UriSchemeContext, UriSchemeResponder};

/// Minimal RFC 3986 percent-decoder (UTF-8) for custom URI query parameters.
fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_query(uri: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some((_, q)) = uri.split_once('?') else {
        return map;
    };
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn sniff_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "application/octet-stream"
    }
}

fn empty_response(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(Vec::new())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

fn image_response(bytes: Vec<u8>) -> Response<Vec<u8>> {
    let mime = sniff_image_mime(&bytes);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(bytes)
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

/// Custom URI scheme `idock-thumb://localhost/?platform=ios|android&phys=...&transport=...&path=...`
/// Serves raw JPEG/PNG thumbnail bytes straight from the 50 MB LRU disk cache or fetches on demand
/// via `CliHubCallbacks` (throttled by `thumb_semaphore` to protect Wi-Fi mirror smoothness).
pub fn handle_thumb_protocol<R: tauri::Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let uri = request.uri().to_string();
    let q = parse_query(&uri);
    let platform = match q.get("platform").map(String::as_str) {
        Some("android") => DevicePlatform::Android,
        _ => DevicePlatform::Ios,
    };
    let Some(remote_path) = q.get("path").cloned().filter(|s| !s.is_empty()) else {
        responder.respond(empty_response(StatusCode::BAD_REQUEST));
        return;
    };
    let transport_id = q.get("transport").cloned().filter(|s| !s.is_empty());
    let phys_key = q
        .get("phys")
        .cloned()
        .filter(|s| !s.is_empty())
        .or_else(|| transport_id.clone())
        .unwrap_or_else(|| "default".to_string());

    let state = ctx
        .app_handle()
        .state::<Arc<DesktopAppState>>()
        .inner()
        .clone();
    let rt = state.rt.clone();

    rt.spawn(async move {
        // 1. Instant hit from 50 MB LRU disk cache (zero device I/O!)
        if let Some(cached) = read_cached_thumb(&phys_key, &remote_path) {
            responder.respond(image_response(cached));
            return;
        }

        // 2. Bounded concurrency fetch from iPhone AFC / Android ADB
        let _permit = match state.thumb_semaphore.acquire().await {
            Ok(p) => p,
            Err(_) => {
                responder.respond(empty_response(StatusCode::SERVICE_UNAVAILABLE));
                return;
            }
        };

        // Re-check cache after waiting for permit
        if let Some(cached) = read_cached_thumb(&phys_key, &remote_path) {
            responder.respond(image_response(cached));
            return;
        }

        let cfg = state.config_clone();
        let cb = state.callbacks.clone();
        let path_clone = remote_path.clone();
        let phys_clone = phys_key.clone();
        let fetched = tokio::task::spawn_blocking(move || {
            let slot: Arc<Mutex<Option<Vec<u8>>>> = Arc::new(Mutex::new(None));
            let slot_cb = slot.clone();
            let cancel = Arc::new(AtomicBool::new(false));
            let _ = cb.fetch_media_thumbnails_batch(
                &cfg,
                platform,
                transport_id.as_deref(),
                vec![path_clone.clone()],
                cancel,
                Arc::new(move |_p, bytes_opt| {
                    if let Ok(mut g) = slot_cb.lock() {
                        *g = bytes_opt;
                    }
                }),
            );
            let bytes = slot.lock().ok().and_then(|mut g| g.take());
            if let Some(ref b) = bytes {
                write_cached_thumb(&phys_clone, &path_clone, b);
            }
            bytes
        })
        .await
        .ok()
        .flatten();

        match fetched {
            Some(bytes) if !bytes.is_empty() => responder.respond(image_response(bytes)),
            _ => responder.respond(empty_response(StatusCode::NOT_FOUND)),
        }
    });
}

/// Custom URI scheme `idock-preview://localhost/?platform=ios|android&transport=...&path=...`
/// Streams full-resolution inline preview bytes directly into `<img src="...">` with zero Base64 IPC.
pub fn handle_preview_protocol<R: tauri::Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let uri = request.uri().to_string();
    let q = parse_query(&uri);
    let platform = match q.get("platform").map(String::as_str) {
        Some("android") => DevicePlatform::Android,
        _ => DevicePlatform::Ios,
    };
    let Some(remote_path) = q.get("path").cloned().filter(|s| !s.is_empty()) else {
        responder.respond(empty_response(StatusCode::BAD_REQUEST));
        return;
    };
    let transport_id = q.get("transport").cloned().filter(|s| !s.is_empty());
    let state = ctx
        .app_handle()
        .state::<Arc<DesktopAppState>>()
        .inner()
        .clone();
    let rt = state.rt.clone();

    rt.spawn(async move {
        let cfg = state.config_clone();
        let cb = state.callbacks.clone();
        let res = tokio::task::spawn_blocking(move || {
            cb.fetch_media_preview_bytes(&cfg, platform, transport_id.as_deref(), &remote_path)
        })
        .await
        .ok()
        .and_then(|r| r.ok());

        match res {
            Some(bytes) if !bytes.is_empty() => responder.respond(image_response(bytes)),
            _ => responder.respond(empty_response(StatusCode::NOT_FOUND)),
        }
    });
}
