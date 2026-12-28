use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    tauri_build::build();

    // On Windows GNU targets (`x86_64-pc-windows-gnu`), `webview2-com-sys` dynamically links
    // `WebView2Loader.dll` instead of statically linking the MSVC `.lib`. Copy `WebView2Loader.dll`
    // next to the output binary directory so `cargo run` / packaged builds launch with zero DLL errors.
    let target = env::var("TARGET").unwrap_or_default();
    if target.contains("windows-gnu") {
        if let Ok(out_dir) = env::var("OUT_DIR") {
            let out_path = PathBuf::from(out_dir);
            // OUT_DIR is `<target>/<triple>/<profile>/build/idock-desktop-<hash>/out`
            if let Some(build_dir) = out_path.parent().and_then(Path::parent) {
                if let Some(profile_dir) = build_dir.parent() {
                    if let Some(dll_src) = find_webview2_loader_dll(build_dir) {
                        let dll_dst = profile_dir.join("WebView2Loader.dll");
                        let needs_copy = match (fs::metadata(&dll_src), fs::metadata(&dll_dst)) {
                            (Ok(s), Ok(d)) => s.len() != d.len(),
                            (Ok(_), Err(_)) => true,
                            _ => false,
                        };
                        if needs_copy {
                            let _ = fs::copy(&dll_src, &dll_dst);
                        }
                    }
                }
            }
        }
    }
}

fn find_webview2_loader_dll(build_dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(build_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with("webview2-com-sys-") {
            let candidate = entry
                .path()
                .join("out")
                .join("x64")
                .join("WebView2Loader.dll");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
