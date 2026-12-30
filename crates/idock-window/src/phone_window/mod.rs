mod events;
mod screenshot;

use crate::gpu::GpuRenderer;
use crate::icon::create_winit_icon;
use crate::input_dispatch::{InputCommand, OrderedInputDispatcher};
use crate::layout::{ChassisHit, PhoneFrameLayout, PhoneOrientation};
use crate::scheduler::{FramePacer, FrameReadyNotifier};
use crate::MirrorWindowOptions;
use idock_core::{
    AvSyncTracker, DevicePlatform, HardwareButton, HostAdaptiveController, IdockError,
    InputBackend, MediaId, Point, Result, RollingPressureSignals, ScreenSize, SessionMode,
    TelemetryTracker, TimestampProvenance, VideoFrame, VietnameseInputMode,
};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId, WindowLevel};

pub(super) struct PressState {
    win_start: (f64, f64),
    ios_start: Point,
    started_at: Instant,
    last_move_sent: Instant,
    ctrl_held: bool,
    pub(super) live_touch_active: bool,
    pub(super) live_pinch_active: bool,
    pub(super) pinch_base_radius: f64,
    pub(super) pinch_last_radius: f64,
}

/// Result of handling a `winit::event::WindowEvent` on a `PhoneWindow`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PhoneWindowEventOutcome {
    pub(crate) closed: bool,
    pub(crate) focused: bool,
}

/// Reusable Floating Transparent Phone Window (shared by standalone CLI mirror and
/// multi-window iDock Control Hub GUI for both iPhone and Android).
pub(crate) struct PhoneWindow {
    pub(crate) options: MirrorWindowOptions,
    pub(super) layout: PhoneFrameLayout,
    pub(super) frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub(super) frame_notifier: FrameReadyNotifier,
    pub(super) shutdown_tx: watch::Sender<bool>,
    pub(super) input: Arc<dyn InputBackend>,
    pub(super) input_dispatcher: OrderedInputDispatcher,
    pub(crate) telemetry: TelemetryTracker,
    pub(super) window: Arc<Window>,
    pub(super) gpu: GpuRenderer,
    last_frame: Option<VideoFrame>,
    pub(super) last_uploaded_id: Option<MediaId>,
    pub(super) pending_present_id: Option<MediaId>,
    pub(super) pending_present_ingress: Option<Instant>,
    pub(super) pending_present_ntp_us: Option<i64>,
    pub(super) pending_present_provenance: TimestampProvenance,
    pub(super) pending_present_source_ts: Option<(i64, u32)>,
    pub(super) last_presented_source_ts: Option<(i64, u32)>,
    pub(super) av_sync: Option<AvSyncTracker>,
    pub(super) frame_pacer: FramePacer,
    adaptive_ctrl: HostAdaptiveController,
    last_adaptive_eval: Instant,
    last_perf_log: Instant,
    prev_c_drops: u64,
    prev_d_drops: u64,
    last_title_update: Instant,
    last_title: String,
    pub(super) last_cursor: CursorIcon,
    pub(super) cursor_pos: (f64, f64),
    pub(super) modifiers: ModifiersState,
    left_press: Option<PressState>,
    pub(crate) always_on_top: bool,
    pub(crate) display_power_on: bool,
    pub(crate) orientation: PhoneOrientation,
    pub(super) last_frame_landscape: bool,
    pub(super) frame_portrait_size: ScreenSize,
    pub(super) current_video_size: ScreenSize,
    pub(super) long_edge_logical: f64,
    pub(super) hover_close: f32,
    pub(super) hover_button: f32,
    pub(super) pressed_button: f32,
    pub(super) hud_overlay_enabled: bool,
    pub(super) hud_lines: Vec<String>,
    pub(super) min_present_interval: Option<Duration>,
    pub(super) last_present_at: Instant,
}

impl PhoneWindow {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create(
        event_loop: &ActiveEventLoop,
        options: MirrorWindowOptions,
        frame_rx: watch::Receiver<Option<VideoFrame>>,
        shutdown_tx: watch::Sender<bool>,
        input: Arc<dyn InputBackend>,
        telemetry: TelemetryTracker,
        rt_handle: Handle,
        frame_notifier: FrameReadyNotifier,
    ) -> Result<Self> {
        let init_long = options.default_height.clamp(520.0, 1180.0);
        let orientation = PhoneOrientation::Portrait;
        let (init_w, init_h) = PhoneFrameLayout::window_size_for_orientation(
            options.ios_logical_size,
            init_long,
            orientation,
        );

        let mut attrs = WindowAttributes::default()
            .with_title(&options.title)
            .with_inner_size(LogicalSize::new(init_w, init_h))
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_window_level(if options.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            });
        if let Some(ic) = create_winit_icon() {
            attrs = attrs.with_window_icon(Some(ic));
        }

        let win = Arc::new(
            event_loop
                .create_window(attrs)
                .map_err(|e| IdockError::Window(format!("create phone window: {e}")))?,
        );
        // Enable OS-native IME (Windows Vietnamese Telex/VNI, CJK, etc.) alongside UniKey/EVKey.
        win.set_ime_allowed(true);
        let refresh_hz = win
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .map(|mh| mh as f32 / 1000.0);
        let effective_present_policy = options.present_policy.resolve_for_monitor(refresh_hz);
        let gpu = pollster::block_on(GpuRenderer::new(Arc::clone(&win), effective_present_policy))?;
        telemetry.set_renderer_gpu_adapter(gpu.adapter_name().to_string());
        if telemetry.snapshot().gpu_adapter == "unknown" {
            telemetry.set_gpu_adapter(gpu.adapter_name());
        }
        telemetry.set_monitor_refresh_hz(refresh_hz);
        let av_sync = options.av_sync.clone();
        if let Some(ref sync) = av_sync {
            sync.set_present_video_clock_active(true);
        }
        let frame_pacer = FramePacer::new(options.streaming_profile, refresh_hz);
        let session_mode = match options.platform {
            DevicePlatform::Ios => SessionMode::CoreDeviceUsb,
            DevicePlatform::Android => SessionMode::AndroidUsb,
        };
        let adaptive_ctrl = HostAdaptiveController::new(session_mode, telemetry.session_epoch());
        let input_dispatcher = OrderedInputDispatcher::spawn_for_session(
            &rt_handle,
            options.session_id,
            Arc::clone(&input),
            telemetry.clone(),
            shutdown_tx.subscribe(),
            options.clipboard_guard.clone(),
        );
        win.request_redraw();
        info!(
            "Floating {} phone window ready (session={}, drag bezel or Alt+drag to move, Ctrl+Shift+R rotate, Ctrl+Shift+F FPS HUD, Ctrl+ +/- resize, Ctrl+Shift+T always-on-top, Ctrl+Q close)",
            options.platform.label(),
            options.session_id
        );

        let init_title = options.title.clone();
        let initial_video_size = options.ios_logical_size;
        let initial_display_power_on = options.initial_display_power_on;
        Ok(Self {
            always_on_top: options.always_on_top,
            display_power_on: initial_display_power_on,
            orientation,
            last_frame_landscape: false,
            frame_portrait_size: ScreenSize::new(
                options
                    .ios_logical_size
                    .width
                    .min(options.ios_logical_size.height),
                options
                    .ios_logical_size
                    .width
                    .max(options.ios_logical_size.height),
            ),
            current_video_size: initial_video_size,
            long_edge_logical: init_long,
            options,
            layout: PhoneFrameLayout::new(),
            frame_rx,
            frame_notifier,
            shutdown_tx,
            input,
            input_dispatcher,
            telemetry,
            window: win,
            gpu,
            last_frame: None,
            last_uploaded_id: None,
            pending_present_id: None,
            pending_present_ingress: None,
            pending_present_ntp_us: None,
            pending_present_provenance: TimestampProvenance::Unavailable,
            pending_present_source_ts: None,
            last_presented_source_ts: None,
            av_sync,
            frame_pacer,
            adaptive_ctrl,
            last_adaptive_eval: Instant::now(),
            last_perf_log: Instant::now(),
            prev_c_drops: 0,
            prev_d_drops: 0,
            last_title_update: Instant::now(),
            last_title: init_title,
            last_cursor: CursorIcon::Default,
            cursor_pos: (0.0, 0.0),
            modifiers: ModifiersState::empty(),
            left_press: None,
            hover_close: 0.0,
            hover_button: 0.0,
            pressed_button: 0.0,
            hud_overlay_enabled: false,
            hud_lines: Vec::new(),
            min_present_interval: None,
            last_present_at: Instant::now() - Duration::from_secs(1),
        })
    }

    pub(crate) fn id(&self) -> WindowId {
        self.window.id()
    }

    pub(crate) fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub(crate) fn focus_window(&self) {
        if self.window.is_minimized().unwrap_or(false) {
            self.window.set_minimized(false);
        }
        self.window.focus_window();
    }

    pub(crate) fn set_target_fps_budget(&mut self, target_fps: u32) {
        if target_fps >= 60 {
            self.min_present_interval = None;
        } else {
            let hz = target_fps.clamp(15, 59) as f64;
            self.min_present_interval = Some(Duration::from_secs_f64(1.0 / hz));
        }
    }

    pub(crate) fn toggle_display_power(&mut self) -> bool {
        self.display_power_on = !self.display_power_on;
        self.input_dispatcher
            .send(InputCommand::SetDisplayPower(self.display_power_on));
        self.display_power_on
    }

    /// Releases any active live touch or pinch gesture immediately so closing, switching,
    /// or losing window focus never leaves a stuck touch on iPhone or Android.
    pub(crate) fn release_active_touch(&mut self) {
        if let Some(press) = self.left_press.take() {
            if press.live_touch_active {
                let pt = self.window_to_ios_clamped(self.cursor_pos.0, self.cursor_pos.1);
                self.input_dispatcher.send(InputCommand::TouchUp(pt));
            } else if press.live_pinch_active {
                self.input_dispatcher.send(InputCommand::PinchEnd {
                    center: press.ios_start,
                    radius: press.pinch_last_radius,
                });
            }
        }
    }

    pub(crate) fn shutdown(&mut self) {
        self.release_active_touch();
        let _ = self.shutdown_tx.send_replace(true);
    }

    pub(crate) fn press_hardware_button(&mut self, button: HardwareButton) {
        if button == HardwareButton::ToggleDisplayPower {
            self.toggle_display_power();
            return;
        }
        self.input_dispatcher
            .send(InputCommand::PressButton(button));
    }

    pub(crate) fn set_vietnamese_input_mode(&self, mode: VietnameseInputMode) {
        self.input.set_vietnamese_input_mode(mode);
    }

    pub(crate) fn toggle_hud_overlay(&mut self) -> bool {
        self.hud_overlay_enabled = !self.hud_overlay_enabled;
        info!(
            "Advanced FPS HUD overlay: {}",
            if self.hud_overlay_enabled {
                "ON"
            } else {
                "OFF"
            }
        );
        self.last_title_update = Instant::now() - Duration::from_secs(2);
        self.refresh_title();
        self.window.request_redraw();
        self.hud_overlay_enabled
    }

    pub(super) fn refresh_monitor_refresh_rate(&self) {
        let refresh_hz = self
            .window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .map(|mh| mh as f32 / 1000.0);
        self.telemetry.set_monitor_refresh_hz(refresh_hz);
    }

    pub(crate) fn toggle_always_on_top(&mut self) -> bool {
        self.always_on_top = !self.always_on_top;
        self.window.set_window_level(if self.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        });
        info!("Always-on-top: {}", self.always_on_top);
        self.always_on_top
    }

    pub(crate) fn set_orientation(&mut self, new_orient: PhoneOrientation) {
        if self.orientation == new_orient {
            return;
        }
        self.orientation = new_orient;
        let (w, h) = PhoneFrameLayout::window_size_for_orientation(
            self.frame_portrait_size,
            self.long_edge_logical,
            new_orient,
        );
        info!(
            "Phone orientation -> {} ({}x{})",
            new_orient.label_vi(),
            w,
            h
        );
        let _ = self.window.request_inner_size(LogicalSize::new(w, h));
        self.window.request_redraw();
    }

    pub(crate) fn rotate_next(&mut self) -> PhoneOrientation {
        if self.options.platform == DevicePlatform::Android {
            // Request real Android device rotation; PhoneWindow auto-rotates seamlessly when
            // the rotated video frame arrives from scrcpy-server.
            self.input_dispatcher.send(InputCommand::RotateDevice);
            return self.orientation;
        }
        let next = self.orientation.next_manual();
        self.set_orientation(next);
        next
    }

    pub(crate) fn apply_phone_scale(&mut self, delta_long: f64) {
        self.long_edge_logical = (self.long_edge_logical + delta_long).clamp(520.0, 1180.0);
        let (w, h) = PhoneFrameLayout::window_size_for_orientation(
            self.frame_portrait_size,
            self.long_edge_logical,
            self.orientation,
        );
        let _ = self.window.request_inner_size(LogicalSize::new(w, h));
    }

    pub(super) fn window_to_ios(&self, wx: f64, wy: f64) -> Option<Point> {
        let sz = self.window.inner_size();
        self.layout.window_to_device(
            wx,
            wy,
            sz.width,
            sz.height,
            self.options.ios_logical_size,
            self.current_video_size,
            self.orientation,
            self.options.touch_space,
        )
    }

    pub(super) fn window_to_ios_clamped(&self, wx: f64, wy: f64) -> Point {
        let sz = self.window.inner_size();
        self.layout.window_to_device_clamped(
            wx,
            wy,
            sz.width,
            sz.height,
            self.options.ios_logical_size,
            self.current_video_size,
            self.orientation,
            self.options.touch_space,
        )
    }

    pub(super) fn hit_test(&self, wx: f64, wy: f64) -> ChassisHit {
        let sz = self.window.inner_size();
        self.layout.hit_test_for_platform(
            wx,
            wy,
            sz.width,
            sz.height,
            self.orientation,
            self.options.platform,
        )
    }

    pub(super) fn refresh_title(&mut self) {
        if self.last_title_update.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.last_title_update = Instant::now();
        let snap = self.telemetry.snapshot();
        // Evaluate receiver-side adaptive pressure at ~1Hz (off the 60fps hot path)
        if self.last_adaptive_eval.elapsed() >= Duration::from_secs(1) {
            let dt = self.last_adaptive_eval.elapsed();
            self.last_adaptive_eval = Instant::now();
            let signals =
                RollingPressureSignals::from_snapshot(&snap, self.prev_c_drops, self.prev_d_drops);
            self.prev_c_drops = snap.compressed_drops;
            self.prev_d_drops = snap.decoded_drops;
            let _ = self.adaptive_ctrl.evaluate(signals, dt);
        }
        if self.last_perf_log.elapsed()
            >= Duration::from_secs(if self.hud_overlay_enabled { 2 } else { 5 })
            && snap.unique_frames_presented > 0
        {
            self.last_perf_log = Instant::now();
            info!(
                "PhoneWindow perf: req={} cfg={} cap={:?} neg={:?} src={:.1} recv={:.1} dec={:.1} uniq_pres={:.1} gpu={:.1} hz={:?} (1%low={:.1} raw={:.1}) | ft_act(p50/p95/p99)={:.1}/{:.1}/{:.1}ms | ft_raw(p50/p95/p99)={:.1}/{:.1}/{:.1}ms | dec_p95={:.1}ms | age(p50/p95/p99)={:.1}/{:.1}/{:.1}ms | pres_p95={:.1}ms | hid(q95={:.1} wq95={:.1} mv={:.1}/{:.1}/{:.1}ms h2s={} ro={} rtx={} i2p={:?}ms) | dup={} drops(c/d)={}/{} | cpu={:?}% | aud(u/o)={}/{} occ={:.1}ms | av={}({:?}ms, {:?}ppm) | mode={:?} | dec_gpu={} | ren_gpu={}",
                snap.requested_fps,
                snap.configured_fps,
                snap.effective_fps_cap,
                snap.negotiated_fps,
                snap.source_fps,
                snap.received_fps,
                snap.fps,
                snap.unique_presented_fps,
                snap.gpu_render_fps,
                snap.monitor_refresh_hz,
                snap.fps_1pct_low,
                snap.raw_fps_1pct_low,
                snap.frame_time_p50_ms,
                snap.frame_time_p95_ms,
                snap.frame_time_p99_ms,
                snap.raw_frame_time_p50_ms,
                snap.raw_frame_time_p95_ms,
                snap.raw_frame_time_p99_ms,
                snap.decode_p95_ms,
                snap.frame_age_p50_ms,
                snap.frame_age_p95_ms,
                snap.frame_age_p99_ms,
                snap.present_p95_ms,
                snap.hid_queue_p95_ms,
                snap.hid_worker_queue_p95_ms,
                snap.hid_move_send_p50_ms,
                snap.hid_move_send_p95_ms,
                snap.hid_move_send_p99_ms,
                snap.hid_http2_stalls,
                snap.hid_reopen_count,
                snap.tunnel_retransmits,
                snap.input_to_photon_est_ms.map(|v| (v * 10.0).round() / 10.0),
                snap.duplicate_presents,
                snap.compressed_drops,
                snap.decoded_drops,
                snap.cpu_usage_pct.map(|v| (v * 10.0).round() / 10.0),
                snap.audio_underruns,
                snap.audio_overruns,
                snap.audio_buffer_ms,
                snap.av_sync_state,
                snap.av_offset_ms.map(|v| (v * 10.0).round() / 10.0),
                snap.av_drift_ppm.map(|v| (v * 10.0).round() / 10.0),
                self.gpu.present_mode(),
                snap.gpu_adapter,
                snap.renderer_gpu_adapter,
            );
        }
        let next_title = if self.hud_overlay_enabled {
            let hz_s = snap
                .monitor_refresh_hz
                .map(|h| format!("{h:.0}Hz"))
                .unwrap_or_else(|| "?Hz".into());
            let cpu_s = snap
                .cpu_usage_pct
                .map(|c| format!("{c:.1}%"))
                .unwrap_or_else(|| "n/a".into());
            let drift_s = snap
                .av_offset_ms
                .map(|o| format!("{o:+.1}ms"))
                .unwrap_or_else(|| "n/a".into());
            let ppm_s = snap
                .av_drift_ppm
                .map(|p| format!("{p:+.0}ppm"))
                .unwrap_or_else(|| "n/a".into());
            let range_s = match self.gpu.active_color_range() {
                idock_core::ColorRange::Limited => "420v Ltd",
                idock_core::ColorRange::Full => "420f Full",
            };
            let mbps = snap.bitrate_kbps as f32 / 1000.0;
            self.hud_lines = vec![
                format!(
                    "FPS  src {:.1} | dec {:.1} | pres {:.1} | 1%L {:.1}/{:.1} ({})",
                    snap.source_fps,
                    snap.fps,
                    snap.unique_presented_fps,
                    snap.fps_1pct_low,
                    snap.raw_fps_1pct_low,
                    hz_s
                ),
                format!(
                    "VID  {}x{} | {:.1} Mbps | {} | {:?}",
                    snap.frame_width,
                    snap.frame_height,
                    mbps,
                    range_s,
                    self.gpu.present_mode()
                ),
                format!(
                    "LAT  dec {:.1}/{:.1}/{:.1}ms | ft95 {:.1}/{:.1}ms | pr {:.1}ms",
                    snap.decode_p50_ms,
                    snap.decode_p95_ms,
                    snap.decode_p99_ms,
                    snap.frame_time_p95_ms,
                    snap.raw_frame_time_p95_ms,
                    snap.present_p95_ms
                ),
                format!(
                    "SYS  drop {}/{} | dup {} | CPU {} | aud {}/{}",
                    snap.compressed_drops,
                    snap.decoded_drops,
                    snap.duplicate_presents,
                    cpu_s,
                    snap.audio_underruns,
                    snap.audio_overruns
                ),
                format!(
                    "HID  q95 {:.1}/{:.1}ms | mv {:.1}/{:.1}/{:.1}ms | h2s {} ro {} rtx {}",
                    snap.hid_queue_p95_ms,
                    snap.hid_worker_queue_p95_ms,
                    snap.hid_move_send_p50_ms,
                    snap.hid_move_send_p95_ms,
                    snap.hid_move_send_p99_ms,
                    snap.hid_http2_stalls,
                    snap.hid_reopen_count,
                    snap.tunnel_retransmits,
                ),
                format!(
                    "AV   {} ({}, {})  [Ctrl+Shift+F]",
                    snap.av_sync_state, drift_s, ppm_s
                ),
            ];
            if !snap.adaptive_hud_summary.is_empty() {
                self.hud_lines.push(snap.adaptive_hud_summary.clone());
            } else {
                self.hud_lines.push(format!(
                    "ADP  {} | net {:.1}ms {:.1}% ({}) | abuf {:.0}ms | rec {}",
                    snap.adaptive_workload,
                    snap.network_jitter_ms,
                    snap.packet_loss_pct,
                    snap.network_health,
                    snap.adaptive_audio_target_ms,
                    snap.freeze_recoveries,
                ));
            }
            format!(
                "{} [HUD] req:{} neg:{} src:{:.1} dec:{:.1} pres:{:.1} 1%low:{:.1} {} | ft95:{:.1}ms dec95:{:.1}ms | drop:{} dup:{} | cpu:{} | av:{}",
                self.options.title,
                snap.requested_fps,
                snap.negotiated_fps.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                snap.source_fps,
                snap.fps,
                snap.unique_presented_fps,
                snap.fps_1pct_low,
                hz_s,
                snap.frame_time_p95_ms,
                snap.decode_p95_ms,
                snap.frames_dropped,
                snap.duplicate_presents,
                cpu_s,
                drift_s,
            )
        } else {
            self.hud_lines.clear();
            format!(
                "{} — {:.1} FPS | dec {:.1}ms | {}",
                self.options.title, snap.fps, snap.decode_ms, snap.active_video_backend
            )
        };
        if next_title != self.last_title {
            self.last_title = next_title;
            self.window.set_title(&self.last_title);
        }
    }

    pub(super) fn poll_latest_frame(&mut self) {
        // Clear pending wake bit BEFORE sampling the latest watch slot so concurrent
        // frame arrivals always re-arm a fresh wakeup (T05 zero-missed-wake invariant).
        self.frame_notifier.acknowledge_wake();
        let maybe_new = {
            let borrowed = self.frame_rx.borrow();
            borrowed.as_ref().and_then(|f| {
                let candidate_id = if f.meta.id.sequence != 0 {
                    f.meta.id
                } else {
                    MediaId::new(f.meta.id.epoch, f.frame_seq)
                };
                match self.last_uploaded_id {
                    // Reject stale epoch frames or already-uploaded frames (T01 / T02 / T05)
                    Some(prev) if candidate_id.epoch < prev.epoch => None,
                    Some(prev) if candidate_id == prev => None,
                    _ => Some((f.clone(), candidate_id)),
                }
            })
        };

        if let Some((frame, candidate_id)) = maybe_new {
            if let Some(prev) = self.last_uploaded_id {
                if candidate_id.epoch == prev.epoch && candidate_id.sequence > prev.sequence + 1 {
                    self.telemetry
                        .record_decoded_drop(candidate_id.sequence - prev.sequence - 1);
                }
            }
            self.last_uploaded_id = Some(candidate_id);
            let now = Instant::now();
            if let Some(decoded_at) = frame.meta.decoded_at {
                self.telemetry.record_queue_wait(
                    now.saturating_duration_since(decoded_at).as_secs_f32() * 1000.0,
                );
            }
            let frame_is_landscape = frame.width > frame.height;
            let frame_sz = ScreenSize::new(frame.width.max(2), frame.height.max(2));
            if self.current_video_size != frame_sz {
                self.current_video_size = frame_sz;
                self.input.update_video_dimensions(frame_sz);
            }

            // Keep chassis aspect ratio locked 1:1 to exact cropped incoming video proportions
            // so AirPlay / CoreDevice frames fill the OLED cutout with zero stretching or margins.
            let short_px = frame.width.min(frame.height).max(2);
            let long_px = frame.width.max(frame.height).max(2);
            let cur_aspect = self.frame_portrait_size.width as f64
                / self.frame_portrait_size.height.max(1) as f64;
            let new_aspect = short_px as f64 / long_px as f64;
            let aspect_changed = (new_aspect - cur_aspect).abs() > 0.005;
            if aspect_changed {
                self.frame_portrait_size = ScreenSize::new(short_px, long_px);
            }

            let mut resized_for_orient = false;
            if frame_is_landscape != self.last_frame_landscape {
                self.last_frame_landscape = frame_is_landscape;
                self.telemetry.set_landscape(frame_is_landscape);
                if frame_is_landscape && !self.orientation.is_landscape() {
                    self.set_orientation(PhoneOrientation::LandscapeLeft);
                    resized_for_orient = true;
                } else if !frame_is_landscape && self.orientation.is_landscape() {
                    self.set_orientation(PhoneOrientation::Portrait);
                    resized_for_orient = true;
                }
            }
            if aspect_changed && !resized_for_orient {
                let (w, h) = PhoneFrameLayout::window_size_for_orientation(
                    self.frame_portrait_size,
                    self.long_edge_logical,
                    self.orientation,
                );
                info!(
                    "Auto-fitted floating iPhone chassis to video {}x{} -> window {}x{}",
                    frame.width, frame.height, w, h
                );
                let _ = self.window.request_inner_size(LogicalSize::new(w, h));
            }
            let upload_t0 = Instant::now();
            self.gpu.upload_frame(&frame);
            self.telemetry
                .record_gpu_upload(upload_t0.elapsed().as_secs_f32() * 1000.0);
            if let (Some(src_ts), TimestampProvenance::SourceTicks { clock_hz }) =
                (frame.meta.source_timestamp, frame.meta.pts_provenance)
            {
                self.frame_pacer.observe_source_timestamp(src_ts, clock_hz);
                self.pending_present_source_ts = Some((src_ts, clock_hz));
            } else {
                self.pending_present_source_ts = None;
            }
            self.pending_present_id = Some(candidate_id);
            self.pending_present_ingress = frame.meta.ingress_at.or(frame.meta.decoded_at);
            self.pending_present_ntp_us = frame.meta.ntp_media_time_us;
            self.pending_present_provenance = frame.meta.pts_provenance;
            self.last_frame = Some(frame);
        }
    }
}

impl Drop for PhoneWindow {
    fn drop(&mut self) {
        if let Some(ref sync) = self.av_sync {
            sync.set_present_video_clock_active(false);
        }
    }
}

pub(crate) struct StandaloneMirrorPending {
    pub(crate) options: MirrorWindowOptions,
    pub(crate) frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub(crate) shutdown_tx: watch::Sender<bool>,
    pub(crate) input: Arc<dyn InputBackend>,
    pub(crate) telemetry: TelemetryTracker,
    pub(crate) rt_handle: Handle,
    pub(crate) frame_notifier: FrameReadyNotifier,
}

pub(crate) struct StandaloneMirrorApp {
    pub(crate) pending: Option<StandaloneMirrorPending>,
    pub(crate) phone: Option<PhoneWindow>,
}

impl ApplicationHandler<()> for StandaloneMirrorApp {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: ()) {
        if let Some(phone) = &mut self.phone {
            phone.present_frame(false);
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.phone.is_some() {
            return;
        }
        if let Some(p) = self.pending.take() {
            match PhoneWindow::create(
                event_loop,
                p.options,
                p.frame_rx,
                p.shutdown_tx,
                p.input,
                p.telemetry,
                p.rt_handle,
                p.frame_notifier,
            ) {
                Ok(phone) => self.phone = Some(phone),
                Err(e) => {
                    warn!("Failed creating floating iPhone window: {e}");
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some(phone) = &mut self.phone {
            if phone.id() == window_id && phone.handle_event(event).closed {
                event_loop.exit();
            }
        }
    }
}
