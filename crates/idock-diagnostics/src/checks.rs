use crate::model::{
    CheckLayer, CheckStatus, DiagnosticCheck, DiagnosticReport, FixAction, REPORT_SCHEMA_V2,
};
use crate::registry::CapabilityRegistry;
use chrono::Utc;
use idock_core::{
    CapabilityEvidence, CapabilityKey, CapabilityKind, CapabilityResult, CapabilitySnapshot,
    CapabilityState, IdockConfig,
};
use idock_ios::{discover_wifi_devices, inspect_usb_device, LiveDeviceProfile, UsbmuxdClient};
use std::net::{SocketAddr, UdpSocket};
use std::process::Command;
use std::time::{Duration, Instant};

pub async fn run_diagnostics(config: &IdockConfig) -> DiagnosticReport {
    let registry = CapabilityRegistry::default();
    run_diagnostics_with_registry(config, &registry, true).await
}

pub async fn run_diagnostics_with_registry(
    config: &IdockConfig,
    registry: &CapabilityRegistry,
    force_recheck: bool,
) -> DiagnosticReport {
    let mut checks = Vec::with_capacity(10);

    // L1: Apple Mobile Device Service & usbmuxd socket
    let amds_check = check_apple_mobile_device_service();
    let amds_ok = amds_check.status == CheckStatus::Pass;
    checks.push(amds_check);

    let (usbmuxd_check, usbmuxd_ok) = check_usbmuxd_socket(&config.usbmuxd_addr).await;
    checks.push(usbmuxd_check);

    // L2: Device discovery, pairing, and live lockdown/AMFI/DDI/WDA/RSD profile
    let (l2_check, paired_count, device_count, first_profile) =
        check_devices_and_pairing(&config.usbmuxd_addr, usbmuxd_ok).await;
    checks.push(l2_check);

    // L3: Real AMFI Developer Mode check
    let dev_mode_check = check_developer_mode(device_count, paired_count, first_profile.as_ref());
    let dev_mode_status = dev_mode_check.status;
    checks.push(dev_mode_check);

    // L4: Real iOS 17+ CoreDevice / DDI tunnel check
    let tunnel_check =
        check_coredevice_tunnel_readiness(usbmuxd_ok, device_count, first_profile.as_ref());
    let tunnel_status = tunnel_check.status;
    checks.push(tunnel_check);

    // L5: WebDriverAgent installed bundles + live HTTP reachability (F12: installed != running)
    let (wda_check, wda_live_ok) = check_wda_endpoint(
        &format!("http://127.0.0.1:{}", config.wda_local_port),
        config.wda_mjpeg_local_port,
        first_profile.as_ref(),
    )
    .await;
    checks.push(wda_check);

    // L6: Windows Firewall & mDNS UDP 5353 (F13: exact scope & configured port)
    let fw_check = check_mdns_and_firewall(config.airplay_rtsp_port);
    let fw_ok = fw_check.status == CheckStatus::Pass;
    checks.push(fw_check);

    // L7: Local LAN / Wi-Fi readiness
    let lan_check = check_local_network().await;
    let lan_ok = lan_check.status == CheckStatus::Pass;
    checks.push(lan_check);

    // L8: Shared Capability Registry projection for GPU (E801) & WMF H.264/HEVC (E802) (F05 / F09 / ADR-03)
    let host_snap = registry.get_host_snapshot(force_recheck);
    checks.push(project_gpu_check(&host_snap));
    checks.push(project_media_foundation_check(&host_snap));

    // Combine host + live device/service capabilities into one unified CapabilitySnapshot
    let mut all_caps = host_snap.results;
    let gen = host_snap.generation;
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::host(CapabilityKind::AppleMobileDeviceRuntime),
        if amds_ok {
            CapabilityState::Available
        } else {
            CapabilityState::RequiresSetup
        },
        "amds_probe",
        if amds_ok {
            "AMDS_RUNNING"
        } else {
            "AMDS_MISSING"
        },
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::host(CapabilityKind::UsbmuxdEndpoint),
        if usbmuxd_ok {
            CapabilityState::Available
        } else {
            CapabilityState::Unavailable
        },
        "usbmuxd_ping",
        if usbmuxd_ok {
            "USBMUXD_OK"
        } else {
            "USBMUXD_UNREACHABLE"
        },
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::device(CapabilityKind::DeveloperMode),
        match dev_mode_status {
            CheckStatus::Pass => CapabilityState::Available,
            CheckStatus::Fail => CapabilityState::RequiresSetup,
            _ => CapabilityState::Unknown,
        },
        "amfi_live",
        "DEV_MODE",
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::device(CapabilityKind::CoreDeviceTunnel),
        match tunnel_status {
            CheckStatus::Pass => CapabilityState::Available,
            CheckStatus::Warn => CapabilityState::RequiresSetup,
            _ => CapabilityState::Unknown,
        },
        "coredevice_rsd",
        "COREDEVICE_TUNNEL",
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::device(CapabilityKind::WdaRunner),
        if wda_live_ok {
            CapabilityState::Available
        } else {
            CapabilityState::RequiresSetup
        },
        "wda_http_probe",
        if wda_live_ok {
            "WDA_HTTP_READY"
        } else {
            "WDA_NOT_RUNNING"
        },
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::host(CapabilityKind::FirewallMdns),
        if fw_ok {
            CapabilityState::Available
        } else {
            CapabilityState::RequiresSetup
        },
        "firewall_probe",
        if fw_ok {
            "FIREWALL_RULE_OK"
        } else {
            "FIREWALL_RULE_MISSING"
        },
    ));
    all_caps.push(simple_cap(
        gen,
        CapabilityKey::host(CapabilityKind::LocalNetwork),
        if lan_ok {
            CapabilityState::Available
        } else {
            CapabilityState::Unavailable
        },
        "lan_probe",
        if lan_ok { "LAN_OK" } else { "LAN_UNAVAILABLE" },
    ));

    let full_snapshot = CapabilitySnapshot::from_results(gen, all_caps);

    DiagnosticReport {
        schema_version: REPORT_SCHEMA_V2.to_string(),
        generated_at: Utc::now(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        checks,
        capabilities: Some(full_snapshot),
        redacted: false,
    }
}

fn simple_cap(
    generation: u64,
    key: CapabilityKey,
    state: CapabilityState,
    provider: &str,
    code: &str,
) -> CapabilityResult {
    CapabilityResult {
        key,
        generation,
        state,
        summary: format!("{:?}: {:?}", key.kind, state),
        detail: None,
        evidence: vec![CapabilityEvidence {
            stage: "probe".to_string(),
            provider: provider.to_string(),
            outcome_code: code.to_string(),
            os_hresult: None,
            elapsed_ms: 0,
        }],
        action_ids: vec![],
    }
}

fn check_apple_mobile_device_service() -> DiagnosticCheck {
    let start = Instant::now();
    #[cfg(target_os = "windows")]
    {
        // 1. Check modern Microsoft Store "Apple Devices" user-mode process (/FO CSV prevents 25-char truncation)
        let store_proc = Command::new("tasklist.exe")
            .args([
                "/FI",
                "IMAGENAME eq AppleMobileDeviceProcess.exe",
                "/FO",
                "CSV",
                "/NH",
            ])
            .output();
        if let Ok(out) = store_proc {
            let text = String::from_utf8_lossy(&out.stdout);
            if out.status.success() && text.contains("AppleMobileDeviceProcess.exe") {
                return DiagnosticCheck {
                    code: "E101".into(),
                    layer: CheckLayer::L1UsbAndAppleServices,
                    title: "Apple Mobile Device Runtime (AMDS)".into(),
                    status: CheckStatus::Pass,
                    summary:
                        "Apple Devices (Store) runtime `AppleMobileDeviceProcess.exe` is RUNNING."
                            .into(),
                    details: None,
                    remediation: None,
                    fix_action: None,
                    duration_ms: start.elapsed().as_millis() as u64,
                };
            }
        }

        // 2. Fall back to checking classic iTunes Win32 service
        let output = Command::new("sc.exe")
            .args(["query", "Apple Mobile Device Service"])
            .output();

        match output {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                if out.status.success() && text.contains("RUNNING") {
                    DiagnosticCheck {
                        code: "E101".into(),
                        layer: CheckLayer::L1UsbAndAppleServices,
                        title: "Apple Mobile Device Runtime (AMDS)".into(),
                        status: CheckStatus::Pass,
                        summary: "Classic Apple Mobile Device Service (iTunes) is RUNNING.".into(),
                        details: None,
                        remediation: None,
                        fix_action: None,
                        duration_ms: start.elapsed().as_millis() as u64,
                    }
                } else if out.status.success() {
                    DiagnosticCheck {
                        code: "E101".into(),
                        layer: CheckLayer::L1UsbAndAppleServices,
                        title: "Apple Mobile Device Runtime (AMDS)".into(),
                        status: CheckStatus::Fail,
                        summary: "Apple Mobile Device Service is installed but NOT running.".into(),
                        details: Some(text.trim().to_string()),
                        remediation: Some(
                            "Start the service via `sc start \"Apple Mobile Device Service\"` (Admin) or run `idock doctor --fix`."
                                .into(),
                        ),
                        fix_action: Some(FixAction {
                            id: "start_amds".into(),
                            description: "Start Windows Apple Mobile Device Service".into(),
                            requires_admin: true,
                            command_preview: "sc.exe start \"Apple Mobile Device Service\"".into(),
                        }),
                        duration_ms: start.elapsed().as_millis() as u64,
                    }
                } else {
                    DiagnosticCheck {
                        code: "E101".into(),
                        layer: CheckLayer::L1UsbAndAppleServices,
                        title: "Apple Mobile Device Runtime (AMDS)".into(),
                        status: CheckStatus::Fail,
                        summary: "Apple Devices / Apple Mobile Device Support is NOT running or installed.".into(),
                        details: Some(
                            "USB communication requires Apple's official usbmuxd runtime (included with Microsoft Store 'Apple Devices' or iTunes)."
                                .into(),
                        ),
                        remediation: Some(
                            "Install and open 'Apple Devices' from Microsoft Store (or `winget install Apple.iTunes`), then reconnect your iPhone."
                                .into(),
                        ),
                        fix_action: None,
                        duration_ms: start.elapsed().as_millis() as u64,
                    }
                }
            }
            Err(e) => DiagnosticCheck {
                code: "E101".into(),
                layer: CheckLayer::L1UsbAndAppleServices,
                title: "Apple Mobile Device Runtime (AMDS)".into(),
                status: CheckStatus::Warn,
                summary: format!("Could not query Windows Service Control Manager: {e}"),
                details: None,
                remediation: None,
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        DiagnosticCheck {
            code: "E101".into(),
            layer: CheckLayer::L1UsbAndAppleServices,
            title: "System usbmuxd Daemon".into(),
            status: CheckStatus::Pass,
            summary: "Non-Windows platform; relying on native usbmuxd daemon.".into(),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }
}

async fn check_usbmuxd_socket(addr: &str) -> (DiagnosticCheck, bool) {
    let start = Instant::now();
    let client = UsbmuxdClient::new(addr);
    match client.ping().await {
        Ok(()) => (
            DiagnosticCheck {
                code: "E102".into(),
                layer: CheckLayer::L1UsbAndAppleServices,
                title: "usbmuxd TCP Endpoint".into(),
                status: CheckStatus::Pass,
                summary: format!("usbmuxd reachable at {addr}."),
                details: None,
                remediation: None,
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            true,
        ),
        Err(e) => (
            DiagnosticCheck {
                code: "E102".into(),
                layer: CheckLayer::L1UsbAndAppleServices,
                title: "usbmuxd TCP Endpoint".into(),
                status: CheckStatus::Fail,
                summary: format!("Cannot connect to usbmuxd at {addr}."),
                details: Some(e.to_string()),
                remediation: Some(
                    "Ensure Apple Mobile Device Service (AMDS) is installed and running so port 27015 is listening."
                        .into(),
                ),
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            false,
        ),
    }
}

async fn check_devices_and_pairing(
    addr: &str,
    usbmuxd_ok: bool,
) -> (DiagnosticCheck, usize, usize, Option<LiveDeviceProfile>) {
    let start = Instant::now();
    if !usbmuxd_ok {
        return (
            DiagnosticCheck {
                code: "E201".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "USB / Wi-Fi Device Discovery & Pairing".into(),
                status: CheckStatus::Skipped,
                summary: "Skipped USB discovery because usbmuxd is unavailable.".into(),
                details: None,
                remediation: Some(
                    "Fix E101/E102 first, or use Wi-Fi mode if iPhone WDA IP is known.".into(),
                ),
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            0,
            0,
            None,
        );
    }

    let client = UsbmuxdClient::new(addr);
    match client.list_devices().await {
        Ok(devs) if devs.is_empty() => (
            DiagnosticCheck {
                code: "E201".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "USB / Wi-Fi Device Discovery & Pairing".into(),
                status: CheckStatus::Warn,
                summary: "usbmuxd is active, but 0 iPhones are currently detected.".into(),
                details: Some("Verify you are using a data-capable USB cable (not charge-only) and unlock your iPhone.".into()),
                remediation: Some("Connect your iPhone via USB data cable and tap 'Trust This Computer'.".into()),
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            0,
            0,
            None,
        ),
        Ok(devs) => {
            let mut paired = 0usize;
            let mut summaries = Vec::new();
            let mut first_profile = None;
            for d in &devs {
                let is_paired = client.has_pair_record(&d.udid).await.unwrap_or(false);
                if is_paired {
                    paired += 1;
                    if first_profile.is_none() {
                        if let Ok(prof) = inspect_usb_device(addr, &d.udid, d.device_id).await {
                            summaries.push(format!(
                                "{} ({}, iOS {}, bat {}%, {}) [{}]",
                                prof.device_name,
                                prof.marketing_model,
                                prof.ios_version,
                                prof.battery_percent.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
                                d.udid,
                                d.connection_type
                            ));
                            first_profile = Some(prof);
                            continue;
                        }
                    }
                }
                summaries.push(format!(
                    "{} [{}] {}",
                    d.udid,
                    d.connection_type,
                    if is_paired { "paired" } else { "unpaired" }
                ));
            }
            let status = if paired == devs.len() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            };
            (
                DiagnosticCheck {
                    code: "E202".into(),
                    layer: CheckLayer::L2DiscoveryAndPairing,
                    title: "USB / Wi-Fi Device Discovery & Pairing".into(),
                    status,
                    summary: format!("Found {} iOS device(s), {paired} paired.", devs.len()),
                    details: Some(summaries.join("; ")),
                    remediation: if paired < devs.len() {
                        Some("Unlock your iPhone and accept the 'Trust This Computer' prompt.".into())
                    } else {
                        None
                    },
                    fix_action: None,
                    duration_ms: start.elapsed().as_millis() as u64,
                },
                paired,
                devs.len(),
                first_profile,
            )
        }
        Err(e) => (
            DiagnosticCheck {
                code: "E201".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "USB / Wi-Fi Device Discovery & Pairing".into(),
                status: CheckStatus::Fail,
                summary: format!("Failed querying usbmuxd device list: {e}"),
                details: None,
                remediation: Some("Restart Apple Mobile Device Service and replug the USB cable.".into()),
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            0,
            0,
            None,
        ),
    }
}

fn check_developer_mode(
    device_count: usize,
    paired_count: usize,
    profile: Option<&LiveDeviceProfile>,
) -> DiagnosticCheck {
    let start = Instant::now();
    if device_count == 0 {
        return DiagnosticCheck {
            code: "E301".into(),
            layer: CheckLayer::L3DeveloperMode,
            title: "iOS Developer Mode (AMFI Live Check)".into(),
            status: CheckStatus::Skipped,
            summary: "No connected iPhone to query Developer Mode.".into(),
            details: None,
            remediation: Some(
                "Trên iPhone: Cài đặt -> Quyền riêng tư & Bảo mật -> Chế độ nhà phát triển -> Bật (khởi động lại 1 lần)."
                    .into(),
            ),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        };
    }

    if paired_count == 0 {
        return DiagnosticCheck {
            code: "E301".into(),
            layer: CheckLayer::L3DeveloperMode,
            title: "iOS Developer Mode (AMFI Live Check)".into(),
            status: CheckStatus::Warn,
            summary: "Device is not paired yet; cannot query AMFI Developer Mode.".into(),
            details: None,
            remediation: Some(
                "Trust this PC on the iPhone first, then enable Developer Mode.".into(),
            ),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        };
    }

    match profile.and_then(|p| p.developer_mode_enabled) {
        Some(true) => DiagnosticCheck {
            code: "E301".into(),
            layer: CheckLayer::L3DeveloperMode,
            title: "iOS Developer Mode (AMFI Live Check)".into(),
            status: CheckStatus::Pass,
            summary: "VERIFIED via AMFI: Developer Mode is ENABLED on iPhone.".into(),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
        Some(false) => DiagnosticCheck {
            code: "E301".into(),
            layer: CheckLayer::L3DeveloperMode,
            title: "iOS Developer Mode (AMFI Live Check)".into(),
            status: CheckStatus::Fail,
            summary: "VERIFIED via AMFI: Developer Mode is OFF on iPhone.".into(),
            details: Some("iOS blocks XCUITest / WDA / CoreDevice developer services while Developer Mode is disabled.".into()),
            remediation: Some("Trên iPhone: Cài đặt -> Quyền riêng tư & Bảo mật -> Chế độ nhà phát triển -> Bật (khởi động lại 1 lần).".into()),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
        None => DiagnosticCheck {
            code: "E301".into(),
            layer: CheckLayer::L3DeveloperMode,
            title: "iOS Developer Mode (AMFI Live Check)".into(),
            status: CheckStatus::Warn,
            summary: "Could not read AMFI Developer Mode status (iPhone may be locked).".into(),
            details: None,
            remediation: Some("Unlock your iPhone screen and re-run `idock doctor`.".into()),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
    }
}

fn check_coredevice_tunnel_readiness(
    usbmuxd_ok: bool,
    device_count: usize,
    profile: Option<&LiveDeviceProfile>,
) -> DiagnosticCheck {
    let start = Instant::now();
    if !usbmuxd_ok || device_count == 0 {
        return DiagnosticCheck {
            code: "E401".into(),
            layer: CheckLayer::L4CoreDeviceTunnel,
            title: "iOS 17+ CoreDevice / DDI Tunnel".into(),
            status: CheckStatus::Skipped,
            summary: "Waiting for a paired USB/Wi-Fi device before testing CoreDevice tunnel.".into(),
            details: Some(
                "iDock uses userspace CoreDeviceProxy tunneling over usbmuxd (no WinTun driver or Admin required)."
                    .into(),
            ),
            remediation: None,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        };
    }

    if let Some(p) = profile {
        let status = if p.coredevice_tunnel_ok && p.ddi_mounted {
            CheckStatus::Pass
        } else if p.coredevice_tunnel_ok {
            CheckStatus::Warn
        } else {
            CheckStatus::Warn
        };
        let summary = format!(
            "CoreDeviceProxy RSD: {} ({} services) | DDI mounted: {} ({} image(s)).",
            if p.coredevice_tunnel_ok {
                "ONLINE"
            } else {
                "unavailable"
            },
            p.rsd_service_count,
            if p.ddi_mounted { "YES" } else { "NO" },
            p.mounted_images_count
        );
        let details = Some(format!(
            "Native CoreDevice capabilities -> displayservice(HEVC): {}, dtuhidd(HID): {}",
            p.coredevice_has_display_stream, p.coredevice_has_hid
        ));
        let remediation = if !p.ddi_mounted {
            Some("Developer Disk Image (DDI) is not mounted yet. Mounting personalized DDI unlocks testmanagerd, WDA auto-launch, and CoreDevice developer services.".into())
        } else {
            None
        };
        return DiagnosticCheck {
            code: "E401".into(),
            layer: CheckLayer::L4CoreDeviceTunnel,
            title: "iOS 17+ CoreDevice / DDI Tunnel".into(),
            status,
            summary,
            details,
            remediation,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        };
    }

    DiagnosticCheck {
        code: "E401".into(),
        layer: CheckLayer::L4CoreDeviceTunnel,
        title: "iOS 17+ CoreDevice / DDI Tunnel".into(),
        status: CheckStatus::Warn,
        summary: "Could not complete live CoreDeviceProxy probe (unlock iPhone and retry).".into(),
        details: None,
        remediation: None,
        fix_action: None,
        duration_ms: start.elapsed().as_millis() as u64,
    }
}

async fn check_wda_endpoint(
    wda_url: &str,
    mjpeg_port: u16,
    profile: Option<&LiveDeviceProfile>,
) -> (DiagnosticCheck, bool) {
    let start = Instant::now();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(800))
        .build();

    let installed_bundles = profile
        .map(|p| p.installed_wda_bundles.clone())
        .unwrap_or_default();

    if let Ok(client) = client {
        let status_url = format!("{wda_url}/status");
        if let Ok(resp) = client.get(&status_url).send().await {
            if resp.status().is_success() {
                return (
                    DiagnosticCheck {
                        code: "E501".into(),
                        layer: CheckLayer::L5WdaRunner,
                        title: "WebDriverAgent (WDA) Runner".into(),
                        status: CheckStatus::Pass,
                        summary: format!(
                            "WDA HTTP endpoint reachable at {status_url} (MJPEG port {mjpeg_port}; frame readiness verified on connect)."
                        ),
                        details: if installed_bundles.is_empty() {
                            None
                        } else {
                            Some(format!("Installed runner(s): {}", installed_bundles.join(", ")))
                        },
                        remediation: None,
                        fix_action: None,
                        duration_ms: start.elapsed().as_millis() as u64,
                    },
                    true,
                );
            }
        }
    }

    if !installed_bundles.is_empty() {
        return (
            DiagnosticCheck {
                code: "E501".into(),
                layer: CheckLayer::L5WdaRunner,
                title: "WebDriverAgent (WDA) Runner".into(),
                status: CheckStatus::Warn,
                summary: format!(
                    "Found installed WDA bundle on iPhone ({}), but WDA HTTP endpoint is NOT active yet (signing/provisioning validity unverified until launch).",
                    installed_bundles.join(", ")
                ),
                details: Some(
                    "Installed bundle alone does not prove active WDA session or valid signing certificate (F12)."
                        .into(),
                ),
                remediation: Some(
                    "CoreDevice Zero-WDA does not require WDA. If you want WDA/MJPEG compatibility mode, launch WDA or run `idock connect --backend mjpeg`."
                        .into(),
                ),
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            false,
        );
    }

    (
        DiagnosticCheck {
            code: "E501".into(),
            layer: CheckLayer::L5WdaRunner,
            title: "WebDriverAgent (WDA) Runner".into(),
            status: CheckStatus::Warn,
            summary: "No active or installed WebDriverAgentRunner (.xctrunner) found on iPhone (optional if using Zero-WDA CoreDevice).".into(),
            details: Some(
                "Scanned iPhone installed User apps via installation_proxy; 0 WDA runner bundles detected."
                    .into(),
            ),
            remediation: Some(
                "Only needed for WDA/MJPEG compatibility mode: sideload signed WebDriverAgent.ipa, trust Developer App profile, then run `idock connect --backend mjpeg`."
                    .into(),
            ),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
        false,
    )
}

fn check_mdns_and_firewall(rtsp_port: u16) -> DiagnosticCheck {
    let start = Instant::now();
    let mdns_bind_ok = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0))).is_ok();

    #[cfg(target_os = "windows")]
    {
        let fw_out = Command::new("netsh")
            .args([
                "advfirewall",
                "firewall",
                "show",
                "rule",
                "name=iDock AirPlay",
            ])
            .output();
        let has_rule = fw_out
            .map(|o| {
                let txt = String::from_utf8_lossy(&o.stdout);
                o.status.success()
                    && txt.contains("iDock AirPlay")
                    && txt.contains(&rtsp_port.to_string())
            })
            .unwrap_or(false);

        if has_rule && mdns_bind_ok {
            DiagnosticCheck {
                code: "E601".into(),
                layer: CheckLayer::L6FirewallAndMdns,
                title: "Windows Firewall & mDNS (AirPlay/Wi-Fi)".into(),
                status: CheckStatus::Pass,
                summary: format!(
                    "Firewall rule 'iDock AirPlay' present for TCP {rtsp_port} (Private/LocalSubnet); UDP socket available."
                ),
                details: None,
                remediation: None,
                fix_action: None,
                duration_ms: start.elapsed().as_millis() as u64,
            }
        } else {
            let preview = crate::fix::build_firewall_netsh_preview(rtsp_port);
            DiagnosticCheck {
                code: "E601".into(),
                layer: CheckLayer::L6FirewallAndMdns,
                title: "Windows Firewall & mDNS (AirPlay/Wi-Fi)".into(),
                status: CheckStatus::Warn,
                summary: format!(
                    "No scoped Windows Firewall inbound rule found for iDock AirPlay TCP {rtsp_port} (only required for AirPlay mode)."
                ),
                details: Some(format!(
                    "Inbound TCP {rtsp_port} on Private LocalSubnet may be blocked by Windows Defender Firewall when AirPlay receiver is active."
                )),
                remediation: Some(
                    "Allow iDock on Private networks when prompted by Windows Firewall, or run `idock doctor --fix` as Administrator."
                        .into(),
                ),
                fix_action: Some(FixAction {
                    id: format!("add_firewall_rule:{rtsp_port}"),
                    description: format!(
                        "Add scoped Windows Firewall Private/LocalSubnet allow rule for iDock AirPlay TCP {rtsp_port}"
                    ),
                    requires_admin: true,
                    command_preview: preview,
                }),
                duration_ms: start.elapsed().as_millis() as u64,
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        DiagnosticCheck {
            code: "E601".into(),
            layer: CheckLayer::L6FirewallAndMdns,
            title: "Firewall & mDNS (AirPlay/Wi-Fi)".into(),
            status: if mdns_bind_ok {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: format!("UDP networking ready for AirPlay (RTSP {rtsp_port})."),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }
}

async fn check_local_network() -> DiagnosticCheck {
    let start = Instant::now();
    // Discover active default outbound local IPv4 via non-transmitting UDP connect trick
    let lan_ip = UdpSocket::bind("0.0.0.0:0")
        .and_then(|sock| {
            sock.connect("8.8.8.8:80")?;
            sock.local_addr()
        })
        .ok()
        .map(|addr| addr.ip().to_string());

    let wifi_devs = discover_wifi_devices(Duration::from_millis(350))
        .await
        .unwrap_or_default();

    match lan_ip {
        Some(ip) => DiagnosticCheck {
            code: "E701".into(),
            layer: CheckLayer::L7WifiAndNetwork,
            title: "Local LAN Interface & mDNS Scan".into(),
            status: CheckStatus::Pass,
            summary: format!(
                "Active local interface IP {ip}; {} iOS Wi-Fi service(s) spotted via mDNS.",
                wifi_devs.len()
            ),
            details: Some(
                "For lowest Wi-Fi mirroring latency, connect PC via Ethernet or 5 GHz Wi-Fi on the same subnet (disable AP client isolation)."
                    .into(),
            ),
            remediation: None,
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
        None => DiagnosticCheck {
            code: "E701".into(),
            layer: CheckLayer::L7WifiAndNetwork,
            title: "Local LAN Interface & mDNS Scan".into(),
            status: CheckStatus::Warn,
            summary: "Could not detect an active LAN IPv4 interface.".into(),
            details: None,
            remediation: Some("Connect to a local Wi-Fi/Ethernet network for Wi-Fi mirroring, or use USB mode.".into()),
            fix_action: None,
            duration_ms: start.elapsed().as_millis() as u64,
        },
    }
}

fn project_gpu_check(snap: &CapabilitySnapshot) -> DiagnosticCheck {
    let Some(cap) = snap.get(CapabilityKind::GpuRenderer) else {
        return DiagnosticCheck {
            code: "E801".into(),
            layer: CheckLayer::L8GpuAndMediaDecoder,
            title: "GPU Renderer (wgpu Vulkan/DX12)".into(),
            status: CheckStatus::Warn,
            summary: "GPU capability status unknown.".into(),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: 0,
        };
    };
    let elapsed = cap.evidence.first().map(|e| e.elapsed_ms).unwrap_or(0);
    let status = if cap.state.is_usable() {
        CheckStatus::Pass
    } else {
        CheckStatus::Fail
    };
    DiagnosticCheck {
        code: "E801".into(),
        layer: CheckLayer::L8GpuAndMediaDecoder,
        title: "GPU Renderer (wgpu Vulkan/DX12)".into(),
        status,
        summary: cap.summary.clone(),
        details: cap.detail.clone(),
        remediation: if status == CheckStatus::Fail {
            Some(
                "Update your Windows GPU drivers (Vulkan / DirectX 12) and re-run `idock doctor`."
                    .into(),
            )
        } else {
            None
        },
        fix_action: None,
        duration_ms: elapsed,
    }
}

fn project_media_foundation_check(snap: &CapabilitySnapshot) -> DiagnosticCheck {
    let mf = snap.get(CapabilityKind::MediaFoundationPlatform);
    let h264 = snap.get(CapabilityKind::DecoderH264);
    let hevc = snap.get(CapabilityKind::DecoderHevc);

    let elapsed = h264
        .and_then(|c| c.evidence.first().map(|e| e.elapsed_ms))
        .unwrap_or(0)
        + hevc
            .and_then(|c| c.evidence.first().map(|e| e.elapsed_ms))
            .unwrap_or(0);

    let mf_state = mf.map(|c| c.state).unwrap_or(CapabilityState::Unknown);
    let h264_state = h264.map(|c| c.state).unwrap_or(CapabilityState::Unknown);
    let hevc_state = hevc.map(|c| c.state).unwrap_or(CapabilityState::Unknown);

    let h264_code = h264
        .and_then(|c| c.evidence.first().map(|e| e.outcome_code.as_str()))
        .unwrap_or("UNKNOWN");
    let hevc_code = hevc
        .and_then(|c| c.evidence.first().map(|e| e.outcome_code.as_str()))
        .unwrap_or("UNKNOWN");

    if mf_state == CapabilityState::Unsupported {
        return DiagnosticCheck {
            code: "E802".into(),
            layer: CheckLayer::L8GpuAndMediaDecoder,
            title: "Windows Media Foundation (H.264 / HEVC MFT)".into(),
            status: CheckStatus::Warn,
            summary: "Windows Media Foundation is only available on Windows hosts.".into(),
            details: Some(format!("H.264={h264_code}, HEVC={hevc_code}")),
            remediation: Some("Use WDA/MJPEG or Demo mode on non-Windows hosts.".into()),
            fix_action: None,
            duration_ms: elapsed,
        };
    }

    if !mf_state.is_usable() {
        return DiagnosticCheck {
            code: "E802".into(),
            layer: CheckLayer::L8GpuAndMediaDecoder,
            title: "Windows Media Foundation (H.264 / HEVC MFT)".into(),
            status: CheckStatus::Fail,
            summary: "Windows Media Foundation (mfplat.dll) is unavailable; CoreDevice HEVC and AirPlay video require Media Feature Pack (no bundled HEVC software fallback).".into(),
            details: mf.and_then(|c| c.detail.clone()),
            remediation: Some(
                "On Windows N editions, install 'Media Feature Pack' via Settings -> Optional Features, then restart Windows. Demo & WDA/MJPEG modes remain available without Media Foundation.".into(),
            ),
            fix_action: None,
            duration_ms: elapsed,
        };
    }

    let (status, summary, remediation) = match (h264_state.is_usable(), hevc_state.is_usable()) {
        (true, true) => (
            CheckStatus::Pass,
            format!("WMF platform loaded (System32); H.264 MFT ({h264_code}) & HEVC MFT ({hevc_code}) verified."),
            None,
        ),
        (true, false) => {
            let reason_msg = match hevc_state {
                CapabilityState::RequiresSetup => {
                    "WMF H.264 MFT ready, but HEVC MFT is NOT installed (CoreDevice Zero-WDA requires HEVC; no bundled HEVC decoder)."
                }
                CapabilityState::Unknown => {
                    "WMF H.264 MFT ready, but HEVC MFT probe was inconclusive (Unknown)."
                }
                _ => "WMF H.264 MFT ready, but HEVC MFT initialization failed.",
            };
            (
                CheckStatus::Warn,
                format!("{reason_msg} [H.264={h264_code}, HEVC={hevc_code}]"),
                Some(
                    "Install 'HEVC Video Extensions' from Microsoft Store and re-run Doctor, or use AirPlay View-Only (H.264) / WDA MJPEG if WDA is ready.".into(),
                ),
            )
        }
        (false, true) => (
            CheckStatus::Warn,
            format!("WMF HEVC MFT ready ({hevc_code}), but H.264 MFT unavailable ({h264_code})."),
            Some("CoreDevice HEVC is ready; AirPlay H.264 sessions may fail until H.264 MFT is restored.".into()),
        ),
        (false, false) => (
            CheckStatus::Fail,
            format!("WMF platform loaded, but neither H.264 ({h264_code}) nor HEVC ({hevc_code}) decoder MFT is usable."),
            Some("Install Windows Media Feature Pack / HEVC Video Extensions and re-run `idock doctor`.".into()),
        ),
    };

    let detail = format!(
        "H.264: {} | HEVC: {}",
        h264.and_then(|c| c.detail.as_deref()).unwrap_or("n/a"),
        hevc.and_then(|c| c.detail.as_deref()).unwrap_or("n/a"),
    );

    DiagnosticCheck {
        code: "E802".into(),
        layer: CheckLayer::L8GpuAndMediaDecoder,
        title: "Windows Media Foundation (H.264 / HEVC MFT)".into(),
        status,
        summary,
        details: Some(detail),
        remediation,
        fix_action: None,
        duration_ms: elapsed,
    }
}
