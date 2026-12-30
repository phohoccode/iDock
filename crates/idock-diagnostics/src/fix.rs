use crate::model::FixAction;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct FixExecutionResult {
    pub action_id: String,
    pub succeeded: bool,
    pub message: String,
}

/// Builds the exact `netsh` argument list for adding the scoped AirPlay inbound firewall rule
/// so the user-visible preview and executed command are 100% identical (F13 / T10).
pub fn build_firewall_netsh_args(rtsp_port: u16) -> Vec<String> {
    let mut args = vec![
        "advfirewall".to_string(),
        "firewall".to_string(),
        "add".to_string(),
        "rule".to_string(),
        "name=iDock AirPlay".to_string(),
        "dir=in".to_string(),
        "action=allow".to_string(),
        "protocol=TCP".to_string(),
        format!("localport={rtsp_port}"),
        "remoteip=localsubnet".to_string(),
        "profile=private".to_string(),
    ];
    if let Ok(exe) = std::env::current_exe() {
        args.push(format!("program={}", exe.display()));
    }
    args
}

pub fn build_firewall_netsh_preview(rtsp_port: u16) -> String {
    let args = build_firewall_netsh_args(rtsp_port);
    let formatted: Vec<String> = args
        .into_iter()
        .map(|a| {
            if a.contains(' ') {
                format!("\"{a}\"")
            } else {
                a
            }
        })
        .collect();
    format!("netsh {}", formatted.join(" "))
}

#[cfg(target_os = "windows")]
fn ps_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Runs a vetted Windows administrative command directly first; if elevation is required,
/// automatically prompts Windows UAC (`Start-Process -Verb RunAs -Wait -PassThru`) so 1-click
/// Auto-Fix works cleanly from a standard non-elevated desktop session.
#[cfg(target_os = "windows")]
fn run_windows_admin_command(program: &str, args: &[String]) -> std::result::Result<(), String> {
    match Command::new(program).args(args).output() {
        Ok(out) if out.status.success() => return Ok(()),
        Ok(_) | Err(_) => {}
    }

    let arg_list = args
        .iter()
        .map(|a| {
            // Double-quote arguments containing spaces inside the PowerShell single-quoted array item
            if a.contains(' ') {
                ps_single_quote(&format!("\"{a}\""))
            } else {
                ps_single_quote(a)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");

    let ps_script = format!(
        "try {{ $p = Start-Process -FilePath {} -ArgumentList @({}) -Verb RunAs -Wait -PassThru -WindowStyle Hidden; exit $p.ExitCode }} catch {{ Write-Error $_.Exception.Message; exit 1223 }}",
        ps_single_quote(program),
        arg_list
    );

    match Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &ps_script,
        ])
        .output()
    {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) if out.status.code() == Some(1223) => Err(
            "Bạn đã hủy hộp thoại cấp quyền Quản trị viên (UAC). Hãy bấm Có khi Windows hỏi xác nhận."
                .to_string(),
        ),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if err.is_empty() {
                Err(format!(
                    "Không thể thực thi lệnh quản trị (mã thoát {:?}).",
                    out.status.code()
                ))
            } else {
                Err(err)
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Strict allowlist for safe non-elevated external driver/settings fix actions.
pub fn resolve_vetted_driver_fix_target(action_id: &str) -> Option<(&'static str, &'static str)> {
    match action_id {
        "open_oem_usb_driver:samsung" => Some((
            "https://developer.samsung.com/android-usb-driver",
            "Đã mở trang tải Samsung Android USB Driver for Windows chính hãng. Sau khi cài xong, hãy rút và cắm lại cáp USB.",
        )),
        "open_oem_usb_driver:google" => Some((
            "https://developer.android.com/studio/run/win-usb",
            "Đã mở trang tải Google USB Driver chính hãng. Sau khi cài xong, hãy rút và cắm lại cáp USB.",
        )),
        "open_windows_optional_updates" => Some((
            "ms-settings:windowsupdate-optionalupdates",
            "Đã mở Windows Update → Bản cập nhật tùy chọn. Hãy chọn mục cập nhật Driver Android/ADB (nếu có) khi đang cắm điện thoại.",
        )),
        _ => None,
    }
}

/// Executes a vetted, non-destructive FixAction after explicit user confirmation.
pub fn apply_fix(action: &FixAction) -> FixExecutionResult {
    if let Some((target_uri, success_msg)) = resolve_vetted_driver_fix_target(&action.id) {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            return match Command::new("cmd.exe")
                .args(["/C", "start", "", target_uri])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
            {
                Ok(_) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: true,
                    message: success_msg.to_string(),
                },
                Err(e) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: false,
                    message: format!("Không thể mở liên kết hỗ trợ ({target_uri}): {e}"),
                },
            };
        }
        #[cfg(not(target_os = "windows"))]
        return FixExecutionResult {
            action_id: action.id.clone(),
            succeeded: false,
            message: format!("Not applicable on non-Windows hosts ({target_uri})."),
        };
    }

    if action.id == "start_adb_server" {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                return FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: false,
                    message: format!("Runtime init failed: {e}"),
                };
            }
        };
        let cfg = idock_core::IdockConfig::load_or_default();
        let adb = idock_android::AdbClient::new(idock_android::DEFAULT_ADB_ADDR, cfg.adb_path);
        return match rt.block_on(adb.ensure_server_if_installed()) {
            Ok(true) => FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: true,
                message: "Đã khởi chạy dịch vụ kết nối Android (ADB server) thành công.".into(),
            },
            Ok(false) => FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: "Không tìm thấy adb.exe trên máy tính. Hãy cài Android Platform-Tools."
                    .into(),
            },
            Err(e) => FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: e.to_string(),
            },
        };
    }

    if action.id == "install_scrcpy_server" {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                return FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: false,
                    message: format!("Runtime init failed: {e}"),
                };
            }
        };
        return match rt.block_on(idock_android::download_verified_scrcpy_server()) {
            Ok(path) => FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: true,
                message: format!(
                    "Đã tải và xác minh SHA-256 cho bộ hỗ trợ Android v{} ({}).",
                    idock_android::SCRCPY_SERVER_VERSION,
                    path.display()
                ),
            },
            Err(e) => FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: e.to_string(),
            },
        };
    }

    if action.id == "start_amds" {
        #[cfg(target_os = "windows")]
        {
            let args = vec![
                "start".to_string(),
                "Apple Mobile Device Service".to_string(),
            ];
            return match run_windows_admin_command("sc.exe", &args) {
                Ok(()) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: true,
                    message: "Đã khởi động dịch vụ kết nối iPhone (Apple Mobile Device Service)."
                        .into(),
                },
                Err(msg) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: false,
                    message: msg,
                },
            };
        }
        #[cfg(not(target_os = "windows"))]
        return FixExecutionResult {
            action_id: action.id.clone(),
            succeeded: false,
            message: "Not applicable on non-Windows hosts.".into(),
        };
    }

    if let Some(port_str) = action
        .id
        .strip_prefix("add_firewall_rule:")
        .or_else(|| (action.id == "add_firewall_rule").then_some("7000"))
    {
        let Ok(port) = port_str.parse::<u16>() else {
            return FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: format!("Invalid firewall port in action '{}'", action.id),
            };
        };
        if port == 0 {
            return FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: "Refusing to open TCP port 0 in Windows Firewall.".into(),
            };
        }

        #[cfg(target_os = "windows")]
        {
            let args = build_firewall_netsh_args(port);
            return match run_windows_admin_command("netsh.exe", &args) {
                Ok(()) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: true,
                    message: format!(
                        "Đã mở tường lửa Windows cho AirPlay (cổng TCP {port}, chỉ trong mạng nội bộ)."
                    ),
                },
                Err(msg) => FixExecutionResult {
                    action_id: action.id.clone(),
                    succeeded: false,
                    message: msg,
                },
            };
        }
        #[cfg(not(target_os = "windows"))]
        return FixExecutionResult {
            action_id: action.id.clone(),
            succeeded: false,
            message: "Not applicable on non-Windows hosts.".into(),
        };
    }

    FixExecutionResult {
        action_id: action.id.clone(),
        succeeded: false,
        message: format!("Unknown fix action '{}'", action.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firewall_preview_matches_executed_args_and_is_localsubnet_scoped() {
        let args = build_firewall_netsh_args(7000);
        let preview = build_firewall_netsh_preview(7000);
        assert!(args.iter().any(|a| a == "localport=7000"));
        assert!(args.iter().any(|a| a == "remoteip=localsubnet"));
        assert!(args.iter().any(|a| a == "profile=private"));
        assert!(!args.iter().any(|a| a.contains("7100")));
        assert!(preview.contains("localport=7000"));
        assert!(preview.contains("remoteip=localsubnet"));
        assert!(preview.contains("profile=private"));
    }

    #[test]
    fn vetted_driver_fix_allowlist_only_permits_official_targets() {
        assert_eq!(
            resolve_vetted_driver_fix_target("open_oem_usb_driver:samsung").map(|(u, _)| u),
            Some("https://developer.samsung.com/android-usb-driver")
        );
        assert_eq!(
            resolve_vetted_driver_fix_target("open_oem_usb_driver:google").map(|(u, _)| u),
            Some("https://developer.android.com/studio/run/win-usb")
        );
        assert_eq!(
            resolve_vetted_driver_fix_target("open_windows_optional_updates").map(|(u, _)| u),
            Some("ms-settings:windowsupdate-optionalupdates")
        );
        assert!(resolve_vetted_driver_fix_target("open_oem_usb_driver:untrusted").is_none());
        assert!(resolve_vetted_driver_fix_target("ms-settings:anything").is_none());
    }
}
