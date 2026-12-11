#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod gui_backend;
mod hotswap;
mod session_plan;
mod session_recovery;

use crate::gui_backend::CliHubCallbacks;
use crate::hotswap::{spawn_hotswap_supervisor, ActiveTransport, SwappableInputBackend};
use crate::session_plan::ensure_host_preflight;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use idock_core::{
    AudioControlState, ConnectionType, DeviceInfo, IdockConfig, InputBackend, LiveAudioController,
    Point, ScreenSize, SessionMode, SessionState, TelemetryTracker, VideoBackendPreference,
    VideoSource,
};
use idock_diagnostics::{
    apply_fix, run_diagnostics, CapabilityRegistry, CheckStatus, DiagnosticReport,
};
use idock_input::{MockInputBackend, WdaInputBackend};
use idock_ios::{
    discover_all_devices, discover_wireless_coredevices, forget_wireless_pairing,
    inspect_usb_device, launch_wda_session, list_saved_wireless_meta, mount_ddi_auto,
    pair_wireless_over_usb, probe_coredevice_audio_bitmasks_usb, start_coredevice_mirror_session,
    start_wireless_coredevice_mirror_session, wireless_store_dir, CoreDeviceMirrorSession,
    LaunchedWdaSession, UsbPortForwarder, UsbmuxdClient,
};
use idock_tui::{run_tui_dashboard, TuiAction};
use idock_video::{
    spawn_coredevice_audio_engine, spawn_poc_coredevice_audio_pipeline, AirPlayConfig,
    AirPlayReceiver, CoreDeviceHevcVideoSource, MjpegVideoSource, MockVideoSource,
    PocCoreDeviceAudioConfig,
};
use idock_window::{run_control_hub_app, run_mirror_window, MirrorWindowOptions};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "idock",
    version,
    author = "phohoccode",
    about = "Open-source, local-only, low-latency GUI/CLI/TUI desktop controller for non-jailbroken iPhones — by phohoccode."
)]
struct Cli {
    /// Increase log verbosity (`RUST_LOG` also supported)
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Copy, Clone, ValueEnum)]
enum VideoBackendArg {
    Auto,
    Airplay,
    Mjpeg,
    Mock,
}

impl From<VideoBackendArg> for VideoBackendPreference {
    fn from(v: VideoBackendArg) -> Self {
        match v {
            VideoBackendArg::Auto => VideoBackendPreference::Auto,
            VideoBackendArg::Airplay => VideoBackendPreference::Airplay,
            VideoBackendArg::Mjpeg => VideoBackendPreference::Mjpeg,
            VideoBackendArg::Mock => VideoBackendPreference::Mock,
        }
    }
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Launch the Apple-style Desktop Control Hub GUI (default when double-clicking idock.exe)
    Gui,

    /// Launch the interactive terminal TUI Dashboard
    Tui,

    /// Discover connected USB & Wi-Fi iOS devices
    Devices {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },

    /// Run 8-layer connection auto-diagnostics (AMDS, usbmuxd, pairing, WDA, firewall, LAN, GPU/WMF)
    Doctor {
        /// Output machine-readable JSON (UDIDs and LAN IPs redacted by default)
        #[arg(long)]
        json: bool,

        /// Include raw unredacted UDIDs and local IP addresses in JSON output
        #[arg(long)]
        no_redact: bool,

        /// Attempt safe, interactive auto-fixes for fixable issues
        #[arg(long)]
        fix: bool,

        /// Auto-confirm all --fix actions without prompting
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Inspect live iPhone hardware, iOS version, Developer Mode, DDI, CoreDevice RSD & WDA bundles
    Inspect {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },

    /// Download, sign via Apple TSS, and mount the Developer Disk Image (Personalized / Cryptex1)
    DdiMount,

    /// One-time USB-assisted Wireless RemotePairing so you can unplug USB and mirror/control over Wi-Fi (Zero-WDA)
    WifiPair,

    /// Revoke and delete locally stored Wireless RemotePairing keys & metadata for a device UDID
    WifiForget {
        /// Device UDID to remove from local wireless pairing storage
        udid: String,
    },

    /// Verify Zero-WDA CoreDevice HEVC stream + WMF hardware decode live for a few seconds
    ProbeStream {
        /// Seconds to capture & decode frames
        #[arg(long, default_value_t = 5)]
        seconds: u64,

        /// Probe over Wi-Fi Zero-WDA CoreDevice instead of USB
        #[arg(long)]
        wifi: bool,

        /// Enable isolated First-Audible-Sound PoC (PT 101 AAC-ELD -> out-of-process FFmpeg -> WASAPI)
        #[arg(long)]
        poc_audio: bool,

        /// Optional WAV file path to save decoded stereo 48 kHz PCM when --poc-audio is enabled
        #[arg(long)]
        poc_audio_wav: Option<std::path::PathBuf>,

        /// Optional Matroska (.mkv) file path to save raw captured PT 101 AAC-ELD packets when --poc-audio is enabled
        #[arg(long)]
        poc_audio_mkv: Option<std::path::PathBuf>,

        /// Enable Production CoreDevice Native Audio Engine (Phase 3: pre-roll, drift trim, RTCP-SR A/V sync)
        #[arg(long)]
        prod_audio: bool,

        /// Audio volume 0.0..=1.0 for --prod-audio (default 0.85)
        #[arg(long, default_value_t = 0.85)]
        audio_volume: f32,

        /// Start muted for silent long-duration --prod-audio soak benchmarks
        #[arg(long)]
        audio_muted: bool,

        /// Explicit Windows WASAPI output device name for --prod-audio
        #[arg(long)]
        audio_device: Option<String>,

        /// Optional periodic progress report interval in seconds (e.g. 60 for 30-min soak tests)
        #[arg(long, default_value_t = 0)]
        progress_secs: u64,
    },

    /// Lab PoC-A02: Probe CoreDevice DisplayService audioPayloads bitmask (0x5E7F) over USB to discover supported codecs
    ProbeAudioMasks,

    /// Connect to an iPhone over USB or Wi-Fi and open the GPU-accelerated control window
    #[command(alias = "mirror")]
    Connect {
        /// Target specific device UDID
        #[arg(long)]
        udid: Option<String>,

        /// Connect over Wi-Fi (omit IP to auto-discover paired Zero-WDA iPhone, or pass IP e.g. --wifi 192.168.1.50)
        #[arg(long, num_args = 0..=1, default_missing_value = "auto")]
        wifi: Option<String>,

        /// Custom WebDriverAgent HTTP URL (overrides auto port-forward)
        #[arg(long)]
        wda_url: Option<String>,

        /// Custom WDA MJPEG stream URL (overrides auto port-forward)
        #[arg(long)]
        mjpeg_url: Option<String>,

        /// Specific installed WDA runner bundle ID to auto-launch via XCUITest
        #[arg(long)]
        wda_bundle: Option<String>,

        /// Skip automatic WDA XCUITest launch (assume WDA is already running)
        #[arg(long)]
        no_auto_wda: bool,

        /// Preferred video backend
        #[arg(long, value_enum, default_value = "auto")]
        backend: VideoBackendArg,

        /// Target FPS for mirror/demo rendering
        #[arg(long, default_value_t = 60)]
        fps: u32,

        /// Enable isolated First-Audible-Sound PoC (PT 101 AAC-ELD -> out-of-process FFmpeg -> WASAPI)
        #[arg(long)]
        poc_audio: bool,
    },

    /// Launch an offline 60fps interactive Mock iPhone GPU mirror window (no physical iPhone required)
    Demo {
        /// Target FPS for the mock stream
        #[arg(long, default_value_t = 60)]
        fps: u32,
    },

    /// Run standalone local AirPlay Mirroring receiver (mDNS + RTSP control server)
    Airplay {
        /// Display name shown in iPhone Control Center -> Screen Mirroring
        #[arg(long, default_value = "iDock Desktop")]
        name: String,

        /// RTSP control port
        #[arg(long, default_value_t = 7000)]
        rtsp_port: u16,
    },
}

fn main() {
    if let Err(e) = run_app() {
        tracing::error!("iDock exited with error: {e:#}");
        let loc = idock_core::localize_error_str(&e.to_string());
        eprintln!("Lỗi {}", loc.cli_text());
        std::process::exit(1);
    }
}

fn run_app() -> Result<()> {
    // On Windows with `windows_subsystem = "windows"`:
    // - Double-clicking idock.exe (no CLI args) opens the Desktop GUI cleanly with ZERO black CMD window.
    // - Running CLI commands from PowerShell/CMD (args present) attaches to the parent console so stdout/stderr work normally.
    #[cfg(target_os = "windows")]
    if std::env::args_os().len() > 1 {
        unsafe {
            let _ = windows::Win32::System::Console::AttachConsole(
                windows::Win32::System::Console::ATTACH_PARENT_PROCESS,
            );
        }
    }

    let cli = Cli::parse();

    let default_filter = if cli.verbose {
        "debug,wgpu=error,wgpu_hal=error,wgpu_core=error,naga=error"
    } else {
        "info,wgpu=error,wgpu_hal=error,wgpu_core=error,naga=error"
    };
    let log_writer = GuiLogMakeWriter::open_default();
    tracing_subscriber::fmt()
        .with_writer(log_writer)
        .with_ansi(false)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter)),
        )
        .with_target(false)
        .init();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to initialize Tokio runtime")?;

    let launched_from_cli = std::env::args_os().len() > 1;
    let config = IdockConfig::load_or_default();

    match cli.command.unwrap_or(Commands::Gui) {
        Commands::Gui => {
            let callbacks = Arc::new(CliHubCallbacks::new(rt.handle().clone()));
            if let Err(e) = run_control_hub_app(config, callbacks, rt.handle().clone()) {
                let loc = idock_core::localize_error(&e);
                let sanitized = idock_diagnostics::redact_sensitive(&loc.cli_text());
                if !launched_from_cli {
                    show_windows_startup_error_dialog(&sanitized);
                }
                return Err(e.into());
            }
            Ok(())
        }
        Commands::Tui => {
            let action = rt.block_on(run_tui_dashboard(&config))?;
            match action {
                TuiAction::Quit => Ok(()),
                TuiAction::LaunchDemo => run_demo_session(&rt, &config, config.target_fps),
                TuiAction::LaunchMirror(device) => run_device_mirror(
                    &rt,
                    &config,
                    Some(device),
                    None,
                    None,
                    None,
                    None,
                    false,
                    VideoBackendPreference::Auto,
                    false,
                ),
            }
        }
        Commands::Devices { json } => {
            let devices = rt.block_on(discover_all_devices(
                &config.usbmuxd_addr,
                Duration::from_millis(600),
            ));
            if json {
                println!("{}", serde_json::to_string_pretty(&devices)?);
            } else if devices.is_empty() {
                println!("No iOS devices found via USB (usbmuxd) or Wi-Fi (mDNS).");
                println!("Tip: Run `idock doctor` to automatically diagnose USB/AMDS/Wi-Fi issues, or `idock demo` to test the GPU mirror window.");
            } else {
                println!(
                    "{:<22} {:<26} {:<8} {:<16} {:<12}",
                    "NAME", "UDID", "LINK", "ADDRESS", "STATE"
                );
                println!("{}", "-".repeat(88));
                for d in devices {
                    println!(
                        "{:<22} {:<26} {:<8} {:<16} {:<12}",
                        d.name,
                        d.short_udid(),
                        d.connection.to_string(),
                        d.ip_address.unwrap_or_else(|| "127.0.0.1 (USB)".into()),
                        d.state.to_string()
                    );
                }
            }
            Ok(())
        }
        Commands::Doctor {
            json,
            no_redact,
            fix,
            yes,
        } => {
            let report = rt.block_on(run_diagnostics(&config));
            if json {
                let output_report = if no_redact { report } else { report.redacted() };
                println!("{}", serde_json::to_string_pretty(&output_report)?);
                return Ok(());
            }

            print_diagnostic_report(&report);

            if fix {
                let actions = report.fixable_actions();
                if actions.is_empty() {
                    println!("\nNo automated --fix actions available for the remaining items.");
                } else {
                    println!("\nAvailable safe auto-fix actions ({}):", actions.len());
                    for action in actions {
                        let proceed = if yes {
                            true
                        } else {
                            print!(
                                "Apply [{}] {} ({})? [y/N]: ",
                                action.id, action.description, action.command_preview
                            );
                            io::stdout().flush()?;
                            let mut line = String::new();
                            io::stdin().read_line(&mut line)?;
                            matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
                        };

                        if proceed {
                            let res = apply_fix(action);
                            println!(
                                "  -> [{}] {}: {}",
                                if res.succeeded { "OK" } else { "FAILED" },
                                res.action_id,
                                res.message
                            );
                        }
                    }
                }
            }

            Ok(())
        }
        Commands::Inspect { json } => {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = rt.block_on(mux.list_devices())?;
            let usb_dev = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "No USB iPhone detected via usbmuxd. Connect via USB cable first."
                    )
                })?;

            let profile = rt.block_on(inspect_usb_device(
                &config.usbmuxd_addr,
                &usb_dev.udid,
                usb_dev.device_id,
            ))?;

            if json {
                println!("{}", serde_json::to_string_pretty(&profile)?);
            } else {
                println!("iDock Live iPhone Profile");
                println!("{}", "=".repeat(72));
                println!("Device Name          : {}", profile.device_name);
                println!(
                    "Model                : {} ({})",
                    profile.marketing_model, profile.product_type
                );
                println!(
                    "iOS Version          : {} (Build {})",
                    profile.ios_version,
                    profile.build_version.as_deref().unwrap_or("?")
                );
                println!(
                    "Battery              : {}",
                    profile
                        .battery_percent
                        .map(|b| format!("{b}%"))
                        .unwrap_or_else(|| "Unknown".into())
                );
                println!("UDID                 : {}", profile.udid);
                println!(
                    "Developer Mode (AMFI): {}",
                    match profile.developer_mode_enabled {
                        Some(true) => "ENABLED",
                        Some(false) =>
                            "DISABLED (Turn ON in Settings -> Privacy & Security -> Developer Mode)",
                        None => "Unknown (unlock iPhone screen)",
                    }
                );
                println!(
                    "Developer Disk Image : {} ({} mounted image(s))",
                    if profile.ddi_mounted {
                        "MOUNTED"
                    } else {
                        "NOT MOUNTED"
                    },
                    profile.mounted_images_count
                );
                println!(
                    "CoreDevice RSD Tunnel: {} ({} RSD services)",
                    if profile.coredevice_tunnel_ok {
                        "ONLINE"
                    } else {
                        "Unavailable"
                    },
                    profile.rsd_service_count
                );
                println!(
                    "  -> Native Display  : {}",
                    if profile.coredevice_has_display_stream {
                        "AVAILABLE (com.apple.coredevice.displayservice)"
                    } else {
                        "Not advertised"
                    }
                );
                println!(
                    "  -> Native HID      : {}",
                    if profile.coredevice_has_hid {
                        "AVAILABLE (dtuhidd)"
                    } else {
                        "Not advertised"
                    }
                );
                println!("Installed User Apps  : {}", profile.user_apps_count);
                println!(
                    "Installed WDA Runners: {}",
                    if profile.installed_wda_bundles.is_empty() {
                        "NONE (sideload WebDriverAgent.ipa via Sideloadly/AltStore/SideStore)"
                            .into()
                    } else {
                        profile.installed_wda_bundles.join(", ")
                    }
                );
                println!("{}", "=".repeat(72));
            }
            Ok(())
        }
        Commands::DdiMount => {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = rt.block_on(mux.list_devices())?;
            let usb_dev = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "No USB iPhone detected via usbmuxd. Connect via USB cable first."
                    )
                })?;

            println!("Mounting Developer Disk Image for UDID {}...", usb_dev.udid);
            let outcome = rt.block_on(mount_ddi_auto(
                &config.usbmuxd_addr,
                &usb_dev.udid,
                usb_dev.device_id,
            ))?;
            println!(
                "DDI Mount Success! method={} | already_mounted={} | cache={}",
                outcome.method,
                outcome.already_mounted,
                outcome.cache_dir.display()
            );
            Ok(())
        }
        Commands::WifiPair => {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = rt.block_on(mux.list_devices())?;
            let usb_dev = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "No USB iPhone detected via usbmuxd. Plug in the USB cable once to run `idock wifi-pair`."
                    )
                })?;

            println!(
                "Starting one-time Wireless RemotePairing over USB (UDID {})...",
                usb_dev.udid
            );
            println!("-> Unlock your iPhone screen; if prompted to Allow/Trust, tap Allow.");
            let meta = rt.block_on(pair_wireless_over_usb(
                &config.usbmuxd_addr,
                &usb_dev.udid,
                usb_dev.device_id,
            ))?;
            println!();
            println!("Wireless Zero-WDA Pairing Ready!");
            println!(
                "  Device      : {} ({}, iOS {})",
                meta.device_name, meta.model, meta.ios_version
            );
            println!("  Host ID     : {}", meta.host_name);
            println!("  Key Storage : {}", wireless_store_dir().display());
            println!("Scanning Wi-Fi LAN for `_remotepairing._tcp`...");
            let found = rt.block_on(discover_wireless_coredevices(Duration::from_secs(2)));
            if let Some(w) = found.iter().find(|d| {
                d.matched_meta
                    .as_ref()
                    .map(|m| m.udid == meta.udid)
                    .unwrap_or(false)
            }) {
                println!(
                    "  Wi-Fi Status: ONLINE at {}:{} (cryptographic authTag verified!)",
                    w.ip, w.port
                );
            } else {
                println!(
                    "  Wi-Fi Status: Found {} `_remotepairing._tcp` endpoint(s) on LAN (make sure PC & iPhone are on the same Wi-Fi).",
                    found.len()
                );
            }
            println!();
            println!("You can now unplug the USB cable and run:");
            println!("  idock connect --wifi");
            Ok(())
        }
        Commands::WifiForget { udid } => {
            if forget_wireless_pairing(&udid)? {
                println!("Removed saved wireless pairing record for UDID {udid}.");
            } else {
                println!("No saved wireless pairing record found for UDID {udid}.");
            }
            Ok(())
        }
        Commands::ProbeStream {
            seconds,
            wifi,
            poc_audio,
            poc_audio_wav,
            poc_audio_mkv,
            prod_audio,
            audio_volume,
            audio_muted,
            audio_device,
            progress_secs,
        } => {
            let registry = CapabilityRegistry::default();
            ensure_host_preflight(
                &registry,
                if wifi {
                    SessionMode::CoreDeviceWifi
                } else {
                    SessionMode::CoreDeviceUsb
                },
            )?;
            let telemetry = TelemetryTracker::new();
            let (mut session, transport_desc) = if wifi {
                let w = rt.block_on(start_wireless_coredevice_mirror_session(
                    None,
                    None,
                    telemetry.clone(),
                ))?;
                let desc = format!("Wi-Fi Zero-WDA ({} @ {})", w.device_name, w.ip);
                (w.session, desc)
            } else {
                let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
                let devs = rt.block_on(mux.list_devices())?;
                let usb_dev = devs
                    .into_iter()
                    .find(|d| d.connection_type == ConnectionType::Usb)
                    .ok_or_else(|| anyhow::anyhow!("No USB iPhone detected via usbmuxd."))?;
                let s = rt.block_on(start_coredevice_mirror_session(
                    &config.usbmuxd_addr,
                    &usb_dev.udid,
                    usb_dev.device_id,
                    telemetry.clone(),
                ))?;
                (s, "USB Zero-WDA".to_string())
            };

            let (frame_tx, mut frame_rx) = watch::channel(None);
            let (stop_tx, stop_rx) = watch::channel(false);
            let poc_audio_handle = if poc_audio {
                if let Some(audio_rx) = session.audio_rx.take() {
                    let audio_shutdown = stop_rx.clone();
                    let audio_tel = telemetry.clone();
                    let audio_cfg = PocCoreDeviceAudioConfig {
                        dump_wav_path: poc_audio_wav,
                        dump_mkv_path: poc_audio_mkv,
                        ..Default::default()
                    };
                    Some(rt.block_on(async {
                        spawn_poc_coredevice_audio_pipeline(
                            audio_rx,
                            audio_shutdown,
                            audio_tel,
                            audio_cfg,
                        )
                    })?)
                } else {
                    None
                }
            } else {
                None
            };

            let prod_audio_handle = if prod_audio && !poc_audio {
                if let Some(audio_rx) = session.audio_rx.take() {
                    let ctrl = LiveAudioController::new(AudioControlState {
                        enabled: true,
                        volume: audio_volume.clamp(0.0, 1.0),
                        muted: audio_muted,
                        device_name: audio_device,
                        auto_mute_iphone_on_connect: config.auto_mute_iphone_on_connect,
                    });
                    let handle = rt.block_on(async {
                        spawn_coredevice_audio_engine(
                            audio_rx,
                            stop_rx.clone(),
                            ctrl,
                            session.av_sync.clone(),
                            1,
                            config.streaming_profile,
                            telemetry.clone(),
                        )
                    });
                    Some(handle)
                } else {
                    None
                }
            } else {
                None
            };

            let source: Box<dyn VideoSource> = Box::new(
                CoreDeviceHevcVideoSource::new(session.hevc_rx, telemetry.clone())
                    .with_queued_bytes(session.hevc_queued_bytes)
                    .with_session_epoch(1),
            );

            rt.spawn(async move {
                if let Err(e) = source.run(frame_tx, stop_rx).await {
                    warn!("CoreDevice HEVC video source stopped: {e}");
                }
            });

            let decoded_frames = rt.block_on(async {
                let start = tokio::time::Instant::now();
                let deadline = start + Duration::from_secs(seconds);
                let mut next_progress = if progress_secs > 0 {
                    Some(start + Duration::from_secs(progress_secs))
                } else {
                    None
                };
                let mut decoded_frames = 0u64;
                let mut last_dims = (0u32, 0u32);
                while tokio::time::Instant::now() < deadline {
                    let now = tokio::time::Instant::now();
                    let rem = deadline.saturating_duration_since(now);
                    let wait = next_progress
                        .map(|p| p.saturating_duration_since(now).min(rem))
                        .unwrap_or(rem);
                    match tokio::time::timeout(wait, frame_rx.changed()).await {
                        Ok(Ok(())) => {
                            if let Some(f) = frame_rx.borrow().as_ref() {
                                decoded_frames += 1;
                                last_dims = (f.width, f.height);
                            }
                        }
                        Err(_) => {
                            if let Some(p) = next_progress {
                                if tokio::time::Instant::now() >= p {
                                    let elapsed_s = start.elapsed().as_secs();
                                    let snap = telemetry.snapshot();
                                    if let Some(ref ah) = prod_audio_handle {
                                        let am = ah.metrics.snapshot();
                                        println!(
                                            "[SOAK +{elapsed_s:4}s] vid_frames={decoded_frames} fps={:.1} dec_p95={:.2}ms | aud_pkts={} pcm_s={:.1}s occ={:.1}ms underrun={} overrun={} trim={} lat_p95={:.1}ms sync={}({:?}ms, {:.1}ppm)",
                                            snap.fps,
                                            snap.decode_p95_ms,
                                            am.rtp_pt101_packets,
                                            am.pcm_frames_decoded as f64 / 48_000.0,
                                            am.occupancy_ms,
                                            am.underruns,
                                            am.overruns,
                                            am.drift_trims,
                                            am.pipeline_latency_ms_p95,
                                            am.av_sync_state,
                                            am.av_sync_offset_ms,
                                            am.av_sync_drift_ppm,
                                        );
                                    } else {
                                        println!(
                                            "[SOAK +{elapsed_s:4}s] vid_frames={decoded_frames} fps={:.1} dec_p95={:.2}ms drops={}/{}",
                                            snap.fps, snap.decode_p95_ms, snap.compressed_drops, snap.decoded_drops
                                        );
                                    }
                                    let _ = io::stdout().flush();
                                    next_progress = Some(p + Duration::from_secs(progress_secs));
                                }
                            }
                        }
                        Ok(Err(_)) => break,
                    }
                }
                let _ = stop_tx.send(true);
                let _ = session.stop_tx.send(true);
                tokio::time::sleep(Duration::from_millis(250)).await;
                let poc_stats = if let Some(handle) = poc_audio_handle {
                    Some(handle.finish().await)
                } else {
                    None
                };
                let prod_stats = prod_audio_handle.map(|h| h.metrics.snapshot());
                let snap = telemetry.snapshot();
                println!("Zero-WDA CoreDevice Stream Probe ({seconds}s, {transport_desc}):");
                println!(
                    "  Logical Screen : {}x{}",
                    session.screen_size.width, session.screen_size.height
                );
                println!(
                    "  Decoded Frames : {decoded_frames} (NV12 {}x{})",
                    last_dims.0, last_dims.1
                );
                println!(
                    "  Measured FPS   : decoded={:.1} fps | source={:.1} fps | received={:.1} fps | 1%_low={:.1} fps",
                    snap.fps, snap.source_fps, snap.received_fps, snap.fps_1pct_low
                );
                println!(
                    "  Decode Latency : avg {:.2} ms | p50 {:.2} ms | p95 {:.2} ms | p99 {:.2} ms | max {:.2} ms",
                    snap.decode_ms,
                    snap.decode_p50_ms,
                    snap.decode_p95_ms,
                    snap.decode_p99_ms,
                    snap.decode_max_ms
                );
                println!(
                    "  Drops / Disc.  : compressed={} | decoded={} | discontinuities={}",
                    snap.compressed_drops, snap.decoded_drops, snap.discontinuities
                );
                println!("  Timestamp Prov.: {:?}", snap.timestamp_provenance);
                println!("  Bitrate        : {} kbps", snap.bitrate_kbps);
                println!(
                    "  Acceleration   : {} (transfer={}, gpu={})",
                    snap.acceleration_mode,
                    snap.pipeline_transfer_mode,
                    if snap.gpu_adapter.is_empty() {
                        "unknown"
                    } else {
                        snap.gpu_adapter.as_str()
                    }
                );
                println!(
                    "  Audio RTP (P08): packets={} | payload_type={:?} | backend={}",
                    snap.audio_rtp_packets, snap.audio_rtp_payload_type, snap.audio_backend
                );
                if let Some(st) = poc_stats {
                    println!(
                        "  PoC Audio RTP  : total={} | pt101={} | active(>4B)={} | idle(<=4B)={} | seq_gaps={}",
                        st.rtp_packets_in,
                        st.rtp_pt101_packets,
                        st.rtp_active_packets,
                        st.rtp_silence_4b_packets,
                        st.rtp_seq_gaps
                    );
                    println!(
                        "  PoC Audio PCM  : frames={} ({:.2}s @ 48kHz) | non_silent_chunks={} | peak={:.4} | rms={:.1} dBFS | clipped={}",
                        st.pcm_frames_decoded,
                        st.pcm_frames_decoded as f64 / 48_000.0,
                        st.non_silent_chunks,
                        st.peak_abs,
                        st.rms_dbfs,
                        st.clipping_samples
                    );
                    println!(
                        "  PoC WASAPI Out : '{}' ({}Hz/{}ch) | underruns={} | overruns={}",
                        st.wasapi_device,
                        st.wasapi_sample_rate_hz,
                        st.wasapi_channels,
                        st.wasapi_underruns,
                        st.wasapi_overruns
                    );
                    if !st.ffmpeg_stderr.trim().is_empty() {
                        println!("  PoC FFmpeg Log : {}", st.ffmpeg_stderr.trim());
                    }
                    if let Some(err) = st.error {
                        println!("  PoC Audio Err  : {err}");
                    }
                }
                if let Some(st) = prod_stats {
                    println!(
                        "  Prod Audio RTP : total={} | pt101={} | active(>4B)={} | idle(<=4B)={} | seq_gaps={}",
                        st.rtp_packets_in,
                        st.rtp_pt101_packets,
                        st.rtp_active_packets,
                        st.rtp_silence_4b_packets,
                        st.rtp_seq_gaps
                    );
                    println!(
                        "  Prod Audio PCM : frames={} ({:.2}s @ 48kHz) | peak={:.4} | rms={:.1} dBFS | clipped={} | drift_trims={}",
                        st.pcm_frames_decoded,
                        st.pcm_frames_decoded as f64 / 48_000.0,
                        st.peak_abs,
                        st.rms_dbfs,
                        st.clipping_samples,
                        st.drift_trims
                    );
                    println!(
                        "  Prod WASAPI    : '{}' ({}Hz/{}ch) | occ={:.1}ms | underruns={} | overruns={} | restarts={}",
                        st.device_name,
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                        st.overruns,
                        st.restarts
                    );
                    println!(
                        "  Prod Audio Lat : avg={:.2}ms | p95={:.2}ms | A/V sync={} | offset={:?}ms | drift={:.2}ppm",
                        st.pipeline_latency_ms_avg,
                        st.pipeline_latency_ms_p95,
                        st.av_sync_state,
                        st.av_sync_offset_ms,
                        st.av_sync_drift_ppm
                    );
                    if let Some(err) = st.last_error {
                        println!("  Prod Audio Err : {err}");
                    }
                }
                println!("  Input Backend  : {}", session.input.backend_name());
                decoded_frames
            });
            if decoded_frames == 0 {
                anyhow::bail!(
                    "ProbeStream decoded 0 valid NV12 frames within {seconds}s (last_error={:?})",
                    telemetry.snapshot().last_error
                );
            }
            Ok(())
        }
        Commands::ProbeAudioMasks => {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = rt.block_on(mux.list_devices())?;
            let usb_dev = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| anyhow::anyhow!("No USB iPhone detected via usbmuxd."))?;
            let report = rt.block_on(probe_coredevice_audio_bitmasks_usb(
                &config.usbmuxd_addr,
                &usb_dev.udid,
                usb_dev.device_id,
            ))?;
            println!("=== CoreDevice DisplayService get_media_support_info ===");
            println!("{}", report.support_info);
            println!("=== PoC-A02 Audio Bitmask Probe Results ===");
            println!(
                "{:<26} {:<10} {:<5} {:<6} {:<5} {:<5} {:<9} {:<10} {:<10} {}",
                "TRIAL",
                "MASK",
                "OK",
                "TX_PT",
                "MODE",
                "SRTP",
                "RTP/RTCP",
                "OBS_PT/DT",
                "LEN",
                "HEAD/ERR"
            );
            for t in &report.trials {
                let pt_dt = format!(
                    "{}/{}",
                    t.observed_pt
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    t.observed_ts_delta
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into())
                );
                let len_s = if t.packets_captured > 0 {
                    format!("{}..{}", t.min_payload_len, t.max_payload_len)
                } else {
                    "-".into()
                };
                let tail = if let Some(ref e) = t.start_error {
                    format!("ERR: {e}")
                } else {
                    t.first_payload_hex.clone()
                };
                println!(
                    "{:<26} 0x{:08X} {:<5} {:<6} {:<5} {:<5} {:<9} {:<10} {:<10} {}",
                    t.label,
                    t.mask,
                    t.start_ok,
                    t.tx_payload_type
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    t.audio_stream_mode
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    t.srtp_cipher_suite
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    format!("{}/{}", t.packets_captured, t.rtcp_captured),
                    pt_dt,
                    len_s,
                    tail
                );
                if t.start_ok && !t.stream_config_summary.is_empty() {
                    println!("    streamConfig: {}", t.stream_config_summary);
                }
                if t.start_ok && !t.answer_summary.is_empty() {
                    println!("    startResp:    {}", t.answer_summary);
                }
            }
            Ok(())
        }
        Commands::Connect {
            udid,
            wifi,
            wda_url,
            mjpeg_url,
            wda_bundle,
            no_auto_wda,
            backend,
            fps,
            poc_audio,
        } => {
            let mut cfg = config;
            cfg.target_fps = fps;
            let pref: VideoBackendPreference = backend.into();
            if pref == VideoBackendPreference::Mock {
                return run_demo_session(&rt, &cfg, fps);
            }

            let selected_device = if wifi.is_none() && wda_url.is_none() {
                let devices = rt.block_on(discover_all_devices(
                    &cfg.usbmuxd_addr,
                    Duration::from_millis(900),
                ));
                if let Some(target_udid) = udid {
                    devices.into_iter().find(|d| d.udid == target_udid)
                } else {
                    // Prefer USB if plugged in, otherwise fall back to Ready Wi-Fi device
                    devices
                        .iter()
                        .find(|d| d.connection == ConnectionType::Usb)
                        .or_else(|| devices.first())
                        .cloned()
                }
            } else {
                None
            };

            run_device_mirror(
                &rt,
                &cfg,
                selected_device,
                wifi,
                wda_url,
                mjpeg_url,
                wda_bundle,
                no_auto_wda,
                pref,
                poc_audio,
            )
        }
        Commands::Demo { fps } => run_demo_session(&rt, &config, fps),
        Commands::Airplay { name, rtsp_port } => {
            let (_tx, rx) = watch::channel(false);
            let audio_ctrl = LiveAudioController::from_config(&config);
            let receiver = AirPlayReceiver::new(AirPlayConfig {
                display_name: name,
                rtsp_port,
                enable_audio: config.enable_audio,
                ..Default::default()
            })
            .with_audio_controller(audio_ctrl);
            rt.block_on(receiver.run(rx))?;
            Ok(())
        }
    }
}

fn print_diagnostic_report(report: &DiagnosticReport) {
    println!(
        "iDock Auto-Diagnostics Report ({} / {})",
        report.os, report.arch
    );
    println!("{}", "=".repeat(96));
    for check in &report.checks {
        println!(
            "[{:<4}] {:<5} {:<36} ({:>3}ms)  {}",
            check.status, check.code, check.title, check.duration_ms, check.summary
        );
        if let Some(details) = &check.details {
            println!("             Details: {details}");
        }
        if let Some(rem) = &check.remediation {
            println!("             Fix    : {rem}");
        }
    }
    println!("{}", "=".repeat(96));
    println!(
        "Summary: {} PASS | {} WARN | {} FAIL | {} SKIP",
        report.count_by_status(CheckStatus::Pass),
        report.count_by_status(CheckStatus::Warn),
        report.count_by_status(CheckStatus::Fail),
        report.count_by_status(CheckStatus::Skipped),
    );
}

fn run_demo_session(rt: &tokio::runtime::Runtime, config: &IdockConfig, fps: u32) -> Result<()> {
    let telemetry = TelemetryTracker::new();
    let last_touch: Arc<Mutex<Option<Point>>> = Arc::new(Mutex::new(None));
    let logical_size = ScreenSize::new(390, 844);

    let input: Arc<dyn InputBackend> = Arc::new(MockInputBackend::new(
        logical_size,
        Arc::clone(&last_touch),
        telemetry.clone(),
    ));
    let video: Box<dyn VideoSource> = Box::new(MockVideoSource::new(
        390,
        844,
        fps,
        Arc::clone(&last_touch),
        telemetry.clone(),
    ));

    telemetry.set_backends(video.backend_name(), input.backend_name());

    let (frame_tx, frame_rx) = watch::channel(None);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    rt.spawn(async move {
        if let Err(e) = video.run(frame_tx, shutdown_rx).await {
            warn!("Mock video source stopped: {e}");
        }
    });

    info!("Launching iDock 60fps Demo GPU Window (click/drag/scroll/Ctrl+drag/type to test)");
    run_mirror_window(
        MirrorWindowOptions {
            title: "iDock Demo Simulator".to_string(),
            ios_logical_size: logical_size,
            right_click_action: config.right_click_action,
            enable_clipboard_sync: config.enable_clipboard_sync,
            default_height: config.default_phone_height,
            always_on_top: config.default_always_on_top,
            present_policy: idock_window::scheduler::PresentModePolicy::from_profile(
                config.streaming_profile,
            ),
        },
        frame_rx,
        shutdown_tx,
        input,
        telemetry,
        rt.handle().clone(),
    )?;

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_device_mirror(
    rt: &tokio::runtime::Runtime,
    config: &IdockConfig,
    device: Option<DeviceInfo>,
    wifi_ip: Option<String>,
    wda_url_override: Option<String>,
    mjpeg_url_override: Option<String>,
    wda_bundle: Option<String>,
    no_auto_wda: bool,
    video_pref: VideoBackendPreference,
    poc_audio: bool,
) -> Result<()> {
    let telemetry = TelemetryTracker::new();
    let registry = CapabilityRegistry::default();
    telemetry.set_state(SessionState::Probing);

    // Dedicated single-producer AirPlay View-Only route (T08 / F10: never co-produce with MJPEG)
    if matches!(video_pref, VideoBackendPreference::Airplay) {
        ensure_host_preflight(&registry, SessionMode::AirPlayViewOnly)?;
        let last_touch: Arc<Mutex<Option<Point>>> = Arc::new(Mutex::new(None));
        let logical_size = ScreenSize::new(393, 852);
        let input: Arc<dyn InputBackend> = if let Some(ref wda_url) = wda_url_override {
            let wda = Arc::new(WdaInputBackend::new(wda_url, telemetry.clone())?);
            let _ = rt.block_on(wda.connect());
            wda
        } else {
            Arc::new(MockInputBackend::new(
                logical_size,
                Arc::clone(&last_touch),
                telemetry.clone(),
            ))
        };
        telemetry.set_backends("AirPlay (View-Only)", input.backend_name());

        let (frame_tx, frame_rx) = watch::channel(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let audio_ctrl = LiveAudioController::from_config(config);
        let airplay_cfg = AirPlayConfig {
            display_name: config.airplay_name.clone(),
            rtsp_port: config.airplay_rtsp_port,
            mirror_port: config.airplay_mirror_port,
            enable_audio: config.enable_audio,
            ..Default::default()
        };
        let airplay_tel = telemetry.clone();
        rt.spawn(async move {
            if let Err(e) = AirPlayReceiver::new(airplay_cfg)
                .with_video_sink(frame_tx, airplay_tel)
                .with_audio_controller(audio_ctrl)
                .run(shutdown_rx)
                .await
            {
                warn!("AirPlay receiver exited: {e}");
            }
        });
        run_mirror_window(
            MirrorWindowOptions {
                title: format!("iDock — AirPlay ({})", config.airplay_name),
                ios_logical_size: logical_size,
                right_click_action: config.right_click_action,
                enable_clipboard_sync: false,
                default_height: config.default_phone_height,
                always_on_top: config.default_always_on_top,
                present_policy: idock_window::scheduler::PresentModePolicy::from_profile(
                    config.streaming_profile,
                ),
            },
            frame_rx,
            shutdown_tx,
            input,
            telemetry,
            rt.handle().clone(),
        )?;
        return Ok(());
    }

    // Keep USB port forwarders / auto-launched WDA XCUITest handle alive for the session
    let mut _forwarders: Vec<UsbPortForwarder> = Vec::new();
    let mut _launched_wda: Option<LaunchedWdaSession> = None;

    let zero_wda_allowed = wda_url_override.is_none()
        && mjpeg_url_override.is_none()
        && wda_bundle.is_none()
        && matches!(video_pref, VideoBackendPreference::Auto);

    // Explicit `--wifi` (either `--wifi` auto or `--wifi <IP>`)
    if let Some(ref wifi_arg) = wifi_ip {
        let explicit_ip = if wifi_arg == "auto" {
            None
        } else {
            Some(wifi_arg.as_str())
        };
        if zero_wda_allowed && (explicit_ip.is_none() || !list_saved_wireless_meta().is_empty()) {
            ensure_host_preflight(&registry, SessionMode::CoreDeviceWifi)?;
            match rt.block_on(start_wireless_coredevice_mirror_session(
                explicit_ip,
                None,
                telemetry.clone(),
            )) {
                Ok(w) => {
                    info!(
                        "Wi-Fi Zero-WDA CoreDevice active for {} ({})",
                        w.device_name, w.ip
                    );
                    return launch_coredevice_window(
                        rt,
                        config,
                        w.session,
                        ActiveTransport::Wifi { udid: w.udid },
                        format!("iDock — {} [Auto USB/Wi-Fi]", w.device_name),
                        telemetry,
                        poc_audio,
                    );
                }
                Err(e) => {
                    if explicit_ip.is_none() {
                        anyhow::bail!("{e}");
                    }
                    warn!(
                        "Wi-Fi Zero-WDA CoreDevice at {} unavailable ({e}); falling back to WDA HTTP",
                        wifi_arg
                    );
                }
            }
        } else if explicit_ip.is_none() {
            anyhow::bail!(
                "Chưa có khóa ghép đôi Wi-Fi. Hãy cắm cáp USB 1 lần và chạy `idock wifi-pair`, hoặc truyền `--wifi <IP>` nếu dùng WDA."
            );
        }
    }

    let (wda_url, mjpeg_url, display_label) = if let Some(ip) = wifi_ip {
        (
            wda_url_override.unwrap_or_else(|| format!("http://{ip}:{}", config.wda_device_port)),
            mjpeg_url_override
                .unwrap_or_else(|| format!("http://{ip}:{}", config.wda_mjpeg_device_port)),
            format!("iPhone Wi-Fi ({ip})"),
        )
    } else if let Some(dev) = device {
        match (dev.connection, dev.device_id, dev.ip_address.clone()) {
            (ConnectionType::Usb, Some(dev_id), _) => {
                // Tier 0 (Zero-WDA USB): If DDI is mounted and CoreDevice Display + HID are available,
                // launch Native CoreDevice HEVC + dtuhidd HID immediately (no WDA/sideloading needed!)
                if zero_wda_allowed {
                    if let Ok(profile) =
                        rt.block_on(inspect_usb_device(&config.usbmuxd_addr, &dev.udid, dev_id))
                    {
                        if profile.coredevice_has_display_stream && profile.coredevice_has_hid {
                            if let Err(preflight_err) =
                                ensure_host_preflight(&registry, SessionMode::CoreDeviceUsb)
                            {
                                warn!(
                                    "Zero-WDA CoreDevice preflight blocked ({preflight_err}); checking WDA fallback only if configured"
                                );
                                if profile.installed_wda_bundles.is_empty() {
                                    return Err(preflight_err.into());
                                }
                            } else {
                                info!(
                                    "Zero-WDA Native CoreDevice Display + HID detected on {} (iOS {})! Launching native HEVC + HID mirror...",
                                    profile.device_name, profile.ios_version
                                );
                                match rt.block_on(start_coredevice_mirror_session(
                                    &config.usbmuxd_addr,
                                    &dev.udid,
                                    dev_id,
                                    telemetry.clone(),
                                )) {
                                    Ok(session) => {
                                        return launch_coredevice_window(
                                            rt,
                                            config,
                                            session,
                                            ActiveTransport::Usb {
                                                udid: dev.udid.clone(),
                                            },
                                            format!(
                                                "iDock — {} [Auto USB/Wi-Fi]",
                                                profile.device_name
                                            ),
                                            telemetry,
                                            poc_audio,
                                        );
                                    }
                                    Err(e) => {
                                        warn!("Zero-WDA CoreDevice startup failed ({e}); falling back to WDA");
                                    }
                                }
                            }
                        }
                    }
                }

                // Tier 1 (WDA): Try automatic XCUITest WDA launch + bridge unless disabled
                let auto_launched = if !no_auto_wda && wda_url_override.is_none() {
                    match rt.block_on(launch_wda_session(
                        &config.usbmuxd_addr,
                        &dev.udid,
                        dev_id,
                        wda_bundle.as_deref(),
                        Duration::from_secs(30),
                    )) {
                        Ok(session) => Some(session),
                        Err(e) => {
                            warn!("Auto WDA launch skipped/failed ({e}); falling back to direct USB port-forward");
                            None
                        }
                    }
                } else {
                    None
                };

                if let Some(session) = auto_launched {
                    let w_url = session.wda_url.clone();
                    let m_url = session.mjpeg_url.clone();
                    _launched_wda = Some(session);
                    (
                        wda_url_override.unwrap_or(w_url),
                        mjpeg_url_override.unwrap_or(m_url),
                        format!("{} [USB/Auto-WDA]", dev.name),
                    )
                } else {
                    let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
                    let wda_fwd = rt.block_on(UsbPortForwarder::start(
                        mux.clone(),
                        dev_id,
                        config.wda_device_port,
                        config.wda_local_port,
                    ))?;
                    let mjpeg_fwd = rt.block_on(UsbPortForwarder::start(
                        mux,
                        dev_id,
                        config.wda_mjpeg_device_port,
                        config.wda_mjpeg_local_port,
                    ))?;
                    let wda_addr = format!("http://{}", wda_fwd.local_addr());
                    let mjpeg_addr = format!("http://{}/", mjpeg_fwd.local_addr());
                    info!("USB port-forward active: WDA={wda_addr}, MJPEG={mjpeg_addr}");
                    _forwarders.push(wda_fwd);
                    _forwarders.push(mjpeg_fwd);
                    (
                        wda_url_override.unwrap_or(wda_addr),
                        mjpeg_url_override.unwrap_or(mjpeg_addr),
                        format!("{} [USB]", dev.name),
                    )
                }
            }
            (ConnectionType::Wifi, _, Some(ip)) => {
                // Tier 0 (Zero-WDA Wi-Fi): automatically use Wireless CoreDevice when paired
                if zero_wda_allowed && !list_saved_wireless_meta().is_empty() {
                    match rt.block_on(start_wireless_coredevice_mirror_session(
                        Some(&ip),
                        Some(&dev.udid),
                        telemetry.clone(),
                    )) {
                        Ok(w) => {
                            info!(
                                "Wi-Fi Zero-WDA CoreDevice active for {} ({})",
                                w.device_name, w.ip
                            );
                            return launch_coredevice_window(
                                rt,
                                config,
                                w.session,
                                ActiveTransport::Wifi { udid: w.udid },
                                format!("iDock — {} [Auto USB/Wi-Fi]", w.device_name),
                                telemetry,
                                poc_audio,
                            );
                        }
                        Err(e) => {
                            warn!("Wi-Fi Zero-WDA CoreDevice for {ip} failed ({e}); falling back to WDA");
                        }
                    }
                }
                (
                    wda_url_override
                        .unwrap_or_else(|| format!("http://{ip}:{}", config.wda_device_port)),
                    mjpeg_url_override
                        .unwrap_or_else(|| format!("http://{ip}:{}", config.wda_mjpeg_device_port)),
                    format!("{} [Wi-Fi]", dev.name),
                )
            }
            _ => (
                wda_url_override
                    .unwrap_or_else(|| format!("http://127.0.0.1:{}", config.wda_local_port)),
                mjpeg_url_override.unwrap_or_else(|| {
                    format!("http://127.0.0.1:{}/", config.wda_mjpeg_local_port)
                }),
                dev.name,
            ),
        }
    } else if wda_url_override.is_some() || mjpeg_url_override.is_some() {
        (
            wda_url_override
                .unwrap_or_else(|| format!("http://127.0.0.1:{}", config.wda_local_port)),
            mjpeg_url_override
                .unwrap_or_else(|| format!("http://127.0.0.1:{}/", config.wda_mjpeg_local_port)),
            "iPhone (Custom Endpoint)".to_string(),
        )
    } else {
        anyhow::bail!(
            "No iPhone detected over USB or Wi-Fi. Run `idock doctor` to diagnose connection issues, pass `--wifi <IP>`, or run `idock demo` to test offline."
        );
    };

    let wda = Arc::new(WdaInputBackend::new(&wda_url, telemetry.clone())?);
    let logical_size = match rt.block_on(wda.connect()) {
        Ok(()) => rt
            .block_on(wda.screen_size())
            .unwrap_or(ScreenSize::new(390, 844)),
        Err(e) => {
            warn!("WDA not ready yet at {wda_url}: {e} (continuing with default 390x844 logical grid)");
            ScreenSize::new(390, 844)
        }
    };

    let (frame_tx, frame_rx) = watch::channel(None);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // Single frame producer invariant (T08 / F10 / ADR-08): this WDA route runs ONLY MjpegVideoSource.
    let video: Box<dyn VideoSource> = Box::new(MjpegVideoSource::new(mjpeg_url, telemetry.clone()));
    telemetry.set_backends(video.backend_name(), wda.backend_name());

    let video_shutdown = shutdown_rx.clone();
    rt.spawn(async move {
        if let Err(e) = video.run(frame_tx, video_shutdown).await {
            warn!("Video stream exited: {e}");
        }
    });

    run_mirror_window(
        MirrorWindowOptions {
            title: format!("iDock — {display_label}"),
            ios_logical_size: logical_size,
            right_click_action: config.right_click_action,
            enable_clipboard_sync: config.enable_clipboard_sync,
            default_height: config.default_phone_height,
            always_on_top: config.default_always_on_top,
            present_policy: idock_window::scheduler::PresentModePolicy::from_profile(
                config.streaming_profile,
            ),
        },
        frame_rx,
        shutdown_tx,
        wda,
        telemetry,
        rt.handle().clone(),
    )?;

    Ok(())
}

fn launch_coredevice_window(
    rt: &tokio::runtime::Runtime,
    config: &IdockConfig,
    mut session: CoreDeviceMirrorSession,
    initial_transport: ActiveTransport,
    title: String,
    telemetry: TelemetryTracker,
    poc_audio: bool,
) -> Result<()> {
    let logical_size = session.screen_size;
    let swappable_input = Arc::new(SwappableInputBackend::new(session.input.clone()));
    swappable_input.set_vietnamese_input_mode(config.vietnamese_input_mode);
    let input: Arc<dyn InputBackend> = swappable_input.clone();

    let (frame_tx, frame_rx) = watch::channel(None);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let poc_audio_handle = if poc_audio {
        if let Some(audio_rx) = session.audio_rx.take() {
            match rt.block_on(async {
                spawn_poc_coredevice_audio_pipeline(
                    audio_rx,
                    shutdown_rx.clone(),
                    telemetry.clone(),
                    PocCoreDeviceAudioConfig::default(),
                )
            }) {
                Ok(h) => {
                    info!("Isolated CoreDevice AAC-ELD PoC audio active (FFmpeg -> WASAPI Shared)");
                    Some(h)
                }
                Err(e) => {
                    warn!("Isolated CoreDevice PoC audio unavailable ({e}); continuing video+HID only");
                    None
                }
            }
        } else {
            None
        }
    } else {
        None
    };

    let audio_ctrl = LiveAudioController::from_config(config);
    spawn_hotswap_supervisor(
        rt.handle(),
        config.usbmuxd_addr.clone(),
        initial_transport,
        session,
        swappable_input,
        audio_ctrl,
        config.streaming_profile,
        frame_tx,
        shutdown_rx,
        None,
        telemetry.clone(),
    );

    run_mirror_window(
        MirrorWindowOptions {
            title,
            ios_logical_size: logical_size,
            right_click_action: config.right_click_action,
            enable_clipboard_sync: config.enable_clipboard_sync,
            default_height: config.default_phone_height,
            always_on_top: config.default_always_on_top,
            present_policy: idock_window::scheduler::PresentModePolicy::from_profile(
                config.streaming_profile,
            ),
        },
        frame_rx,
        shutdown_tx.clone(),
        input,
        telemetry,
        rt.handle().clone(),
    )?;

    let _ = shutdown_tx.send(true);
    if let Some(handle) = poc_audio_handle {
        let _ = rt.block_on(handle.finish());
    }
    // Brief grace period so DisplayService::stop_media_stream() flushes cleanly on exit
    rt.block_on(tokio::time::sleep(Duration::from_millis(120)));
    Ok(())
}

/// Minimal Win32 native startup error dialog when double-clicking `idock.exe` fails before Control Hub
/// can paint a GPU window (F32 / T11).
fn show_windows_startup_error_dialog(sanitized_err: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let title = "iDock — Không thể mở giao diện đồ họa\0"
            .encode_utf16()
            .collect::<Vec<u16>>();
        let body = format!(
            "iDock không thể khởi tạo giao diện Control Hub trên máy này.\n\nChi tiết: {sanitized_err}\n\nHãy mở PowerShell và chạy `idock doctor` để kiểm tra GPU/driver hoặc dùng chế độ dòng lệnh.\0"
        )
        .encode_utf16()
        .collect::<Vec<u16>>();
        unsafe {
            let _ = MessageBoxW(
                None,
                PCWSTR::from_raw(body.as_ptr()),
                PCWSTR::from_raw(title.as_ptr()),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = sanitized_err;
    }
}

/// Bounded local diagnostic log writer (`%LOCALAPPDATA%\iDock\logs\idock.log`, rotated at 2 MiB)
/// that tees tracing output to both `stderr` and disk so double-clicked GUI sessions retain
/// millisecond hot-swap & Wi-Fi diagnostics without unbounded log growth.
#[derive(Clone)]
struct GuiLogMakeWriter {
    file: Option<Arc<Mutex<std::fs::File>>>,
}

impl GuiLogMakeWriter {
    fn open_default() -> Self {
        const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
        let dir = idock_core::platform_paths::app_data_dir().join("logs");
        if std::fs::create_dir_all(&dir).is_err() {
            return Self { file: None };
        }
        let log_path = dir.join("idock.log");
        if let Ok(meta) = std::fs::metadata(&log_path) {
            if meta.len() >= MAX_LOG_BYTES {
                let prev = dir.join("idock.log.prev");
                let _ = std::fs::remove_file(&prev);
                let _ = std::fs::rename(&log_path, &prev);
            }
        }
        let opened = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .ok()
            .map(|f| Arc::new(Mutex::new(f)));
        Self { file: opened }
    }
}

struct GuiLogWriter {
    file: Option<Arc<Mutex<std::fs::File>>>,
}

impl io::Write for GuiLogWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let _ = io::stderr().write_all(buf);
        if let Some(ref f) = self.file {
            if let Ok(mut guard) = f.lock() {
                let _ = guard.write_all(buf);
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let _ = io::stderr().flush();
        if let Some(ref f) = self.file {
            if let Ok(mut guard) = f.lock() {
                let _ = guard.flush();
            }
        }
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for GuiLogMakeWriter {
    type Writer = GuiLogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        GuiLogWriter {
            file: self.file.clone(),
        }
    }
}
