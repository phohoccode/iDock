use super::ControlHubApp;
use crate::hub::model::{HubEvent, LiveSessionSummary};
use crate::hub::surface::HubGpuSurface;
use crate::hub::views::draw_ios_control_hub;
use crate::ios_ui::{is_transient_backend, IosPalette};
use idock_core::{DevicePlatform, SessionState};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tracing::warn;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

impl ApplicationHandler<HubEvent> for ControlHubApp {
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HubEvent) {
        self.handle_user_event(event_loop, event);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.hub.is_some() {
            return;
        }
        match HubGpuSurface::create(event_loop, self.config.ui_theme) {
            Ok(hub) => {
                self.hub = Some(hub);
                self.trigger_scan();
            }
            Err(e) => {
                warn!("Failed creating iDock Control Hub window: {e}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some(sess) = self.phones.get_mut(&window_id) {
            let sess_id = sess.session_id;
            let sess_phys = sess.physical_id.clone();
            // Support AirDrop-style drag-and-drop directly onto floating iPhone AND Android windows
            match &event {
                WindowEvent::HoveredFile(_) => {
                    self.files_state.drag_hovering = true;
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                WindowEvent::HoveredFileCancelled => {
                    self.files_state.drag_hovering = false;
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                WindowEvent::DroppedFile(path) => {
                    self.files_state.drag_hovering = false;
                    self.pending_drops.push(path.clone());
                    self.last_drop_at = Some(Instant::now());
                    self.last_drop_from_phone_window = true;
                    self.last_drop_target_phys = Some(sess_phys);
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                _ => {}
            }
            let outcome = sess.window.handle_event(event);
            if outcome.closed {
                self.close_session_by_window(window_id);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            } else if outcome.focused && self.active_session_id != Some(sess_id) {
                self.active_session_id = Some(sess_id);
                self.rebalance_window_budgets();
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            return;
        }

        let Some(hub) = &mut self.hub else { return };
        if hub.window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                self.shutdown_all_phones();
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(new_size) => {
                hub.resize(new_size.width, new_size.height);
                return;
            }
            WindowEvent::HoveredFile(_) => {
                self.files_state.drag_hovering = true;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::HoveredFileCancelled => {
                self.files_state.drag_hovering = false;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::DroppedFile(path) => {
                self.files_state.drag_hovering = false;
                self.pending_drops.push(path);
                self.last_drop_at = Some(Instant::now());
                self.last_drop_from_phone_window = false;
                self.last_drop_target_phys = None;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::RedrawRequested => {
                let mut intents = Vec::new();
                // Throttle full telemetry snapshots to <= 4 Hz per session so 60 Hz Hub animations
                // never contend on TelemetryTracker Mutexes even with 8 concurrent devices.
                let mut live_sessions: Vec<LiveSessionSummary> =
                    Vec::with_capacity(self.phones.len());
                for sess in self.phones.values_mut() {
                    let stale = sess
                        .cached_snap
                        .as_ref()
                        .map(|(t, _)| t.elapsed() >= Duration::from_millis(250))
                        .unwrap_or(true);
                    let snap = if stale {
                        let fresh = sess.window.telemetry.snapshot();
                        sess.cached_snap = Some((Instant::now(), fresh.clone()));
                        fresh
                    } else {
                        sess.cached_snap
                            .as_ref()
                            .map(|(_, s)| s.clone())
                            .unwrap_or_else(|| sess.window.telemetry.snapshot())
                    };
                    let recovery_note = if is_transient_backend(&snap.active_video_backend)
                        || snap.state == SessionState::Recovering
                        || snap.state == SessionState::Error
                    {
                        snap.last_error
                            .as_deref()
                            .map(|e| idock_core::localize_error_str(e).message_vi)
                    } else {
                        None
                    };
                    live_sessions.push(LiveSessionSummary {
                        session_id: sess.session_id,
                        physical_id: sess.physical_id.clone(),
                        udid: sess.udid.clone(),
                        platform: sess.platform,
                        title: sess.window.options.title.clone(),
                        fps: if snap.unique_presented_fps > 0.0 {
                            snap.unique_presented_fps
                        } else {
                            snap.fps
                        },
                        decode_ms: snap.decode_ms,
                        bitrate_kbps: snap.bitrate_kbps,
                        backend: snap.active_video_backend.clone(),
                        always_on_top: sess.window.always_on_top,
                        is_landscape: sess.window.orientation.is_landscape(),
                        display_power_on: sess.window.display_power_on,
                        audio_enabled: sess.audio_state.enabled,
                        audio_muted: sess.audio_state.muted,
                        audio_volume: sess.audio_state.volume,
                        has_audio_ctrl: sess.audio_ctrl.is_some(),
                        can_retry_wifi: sess.retry_wifi_notify.is_some(),
                        recovery_note,
                        snap,
                    });
                }
                live_sessions.sort_by_key(|s| s.session_id);

                let connect_error = self.connect_error.as_ref();
                let merged = &self.merged_devices;
                let connecting_keys = &self.connecting_keys;
                let scanning = self.scanning;
                let busy_label = self.busy_label.as_deref();
                let toast = self
                    .toast
                    .as_ref()
                    .filter(|t| Instant::now() < t.expires_at)
                    .map(|t| (t.is_error, t.text.as_str()));
                let active_session_id = self.active_session_id;
                let doctor = self.doctor.as_ref();
                let doctor_running = self.doctor_running;
                let mut tab = self.tab;
                let mini_mode = self.mini_mode;
                let mut config = self.config.clone();
                let audio_devices = &self.audio_devices;

                let files_state = &mut self.files_state;
                hub.ensure_theme(config.ui_theme);
                let repaint_after = hub.render(|ctx| {
                    let pal = IosPalette::for_mode(config.ui_theme);
                    draw_ios_control_hub(
                        ctx,
                        pal,
                        &mut tab,
                        mini_mode,
                        merged,
                        connecting_keys,
                        scanning,
                        busy_label,
                        toast,
                        &live_sessions,
                        active_session_id,
                        connect_error,
                        doctor,
                        doctor_running,
                        files_state,
                        audio_devices,
                        &mut config,
                        &mut intents,
                    );
                });

                // Drive animation pacing ONLY while egui actively requests fast repaints
                if repaint_after <= Duration::from_millis(25) {
                    if !self.hub_anim_active.swap(true, Ordering::Relaxed) {
                        self.hub_anim_notify.notify_one();
                    }
                } else {
                    self.hub_anim_active.store(false, Ordering::Relaxed);
                }

                let output_dev_changed =
                    config.audio_output_device != self.config.audio_output_device;
                let auto_mute_changed =
                    config.auto_mute_iphone_on_connect != self.config.auto_mute_iphone_on_connect;
                let vn_mode_changed =
                    config.vietnamese_input_mode != self.config.vietnamese_input_mode;
                self.tab = tab;
                self.config = config;
                if output_dev_changed || auto_mute_changed {
                    for sess in self.phones.values_mut() {
                        if let Some(ref ctrl) = sess.audio_ctrl {
                            if output_dev_changed {
                                ctrl.set_device(self.config.audio_output_device.clone());
                            }
                            if auto_mute_changed && sess.platform == DevicePlatform::Ios {
                                ctrl.set_auto_mute_iphone_on_connect(
                                    self.config.auto_mute_iphone_on_connect,
                                );
                            }
                        }
                    }
                }
                if vn_mode_changed {
                    for sess in self.phones.values() {
                        if sess.platform == DevicePlatform::Ios {
                            sess.window
                                .set_vietnamese_input_mode(self.config.vietnamese_input_mode);
                        }
                    }
                }
                if !intents.is_empty() {
                    self.apply_intents(event_loop, intents);
                }
                self.maybe_spawn_thumb_batch();
                return;
            }
            other => {
                let resp = hub.egui_state.on_window_event(hub.window.as_ref(), &other);
                if resp.repaint {
                    hub.window.request_redraw();
                }
            }
        }
    }
}
