use super::{PhoneWindow, PhoneWindowEventOutcome, PressState};
use crate::input_dispatch::InputCommand;
use crate::layout::{ChassisHit, PhoneOrientation};
use idock_core::config::RightClickAction;
use idock_core::{ClockAnchor, DevicePlatform, HardwareButton, KeyAction, Point, RenderOutcome};
use idock_input::DesktopClipboard;
use std::time::{Duration, Instant};
use tracing::warn;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key, NamedKey};
use winit::window::CursorIcon;

impl PhoneWindow {
    /// Handles a `WindowEvent` directed at this phone window.
    pub(crate) fn handle_event(&mut self, event: WindowEvent) -> PhoneWindowEventOutcome {
        let mut outcome = PhoneWindowEventOutcome::default();
        match event {
            WindowEvent::CloseRequested => {
                self.shutdown();
                outcome.closed = true;
                return outcome;
            }
            WindowEvent::Resized(new_size) => {
                self.gpu.resize(new_size.width, new_size.height);
                self.refresh_monitor_refresh_rate();
                self.window.request_redraw();
            }
            WindowEvent::Moved(_) => {
                self.refresh_monitor_refresh_rate();
            }
            WindowEvent::Focused(true) => {
                outcome.focused = true;
            }
            WindowEvent::Focused(false) => {
                // Release any active press or live pinch when window loses focus so touch never sticks (T04)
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
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x, position.y);

                // Skip bezel/button hit-testing while actively dragging inside the screen so
                // 250-1000 Hz mouse moves pay zero unnecessary layout/cursor work.
                if self.left_press.is_none() {
                    let hit = self.hit_test(position.x, position.y);
                    let new_hover_close = if hit == ChassisHit::CloseButton {
                        1.0
                    } else {
                        0.0
                    };
                    let new_hover_button = match hit {
                        ChassisHit::VolumeUp => 1.0,
                        ChassisHit::VolumeDown => 2.0,
                        ChassisHit::PowerLock => 3.0,
                        ChassisHit::MuteSwitch => 4.0,
                        _ => 0.0,
                    };
                    let visual_changed = (new_hover_close - self.hover_close).abs() > 0.01
                        || (new_hover_button - self.hover_button).abs() > 0.01;
                    self.hover_close = new_hover_close;
                    self.hover_button = new_hover_button;

                    let cursor = match hit {
                        ChassisHit::CloseButton
                        | ChassisHit::MuteSwitch
                        | ChassisHit::VolumeUp
                        | ChassisHit::VolumeDown
                        | ChassisHit::PowerLock => CursorIcon::Pointer,
                        ChassisHit::BezelDrag => CursorIcon::Grab,
                        _ => CursorIcon::Default,
                    };
                    if cursor != self.last_cursor {
                        self.last_cursor = cursor;
                        self.window.set_cursor(cursor);
                    }
                    if visual_changed {
                        self.window.request_redraw();
                    }
                }

                let move_interval = Duration::from_millis(touch_move_interval_ms(
                    self.options.platform,
                    self.options.is_wifi,
                ));
                if let Some(press) = self.left_press.as_mut() {
                    if press.live_touch_active && press.last_move_sent.elapsed() >= move_interval {
                        press.last_move_sent = Instant::now();
                        let pos = self.cursor_pos;
                        let ios_pt = self.window_to_ios_clamped(pos.0, pos.1);
                        self.telemetry.record_pointer_input();
                        self.input_dispatcher.send(InputCommand::TouchMove(ios_pt));
                    } else if press.live_pinch_active
                        && press.last_move_sent.elapsed() >= Duration::from_millis(8)
                    {
                        press.last_move_sent = Instant::now();
                        let dy = press.win_start.1 - self.cursor_pos.1;
                        let scale = (1.0 + dy / 160.0).clamp(0.25, 2.8);
                        let radius = press.pinch_base_radius * scale;
                        press.pinch_last_radius = radius;
                        self.input_dispatcher.send(InputCommand::PinchUpdate {
                            center: press.ios_start,
                            radius,
                        });
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    if self.modifiers.alt_key() {
                        let _ = self.window.drag_window();
                        return outcome;
                    }

                    match self.hit_test(self.cursor_pos.0, self.cursor_pos.1) {
                        ChassisHit::CloseButton => {
                            self.shutdown();
                            outcome.closed = true;
                            return outcome;
                        }
                        ChassisHit::MuteSwitch => {
                            self.pressed_button = 4.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::Mute);
                        }
                        ChassisHit::VolumeUp => {
                            self.pressed_button = 1.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::VolumeUp);
                        }
                        ChassisHit::VolumeDown => {
                            self.pressed_button = 2.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::VolumeDown);
                        }
                        ChassisHit::PowerLock => {
                            self.pressed_button = 3.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::Lock);
                        }
                        ChassisHit::BezelDrag => {
                            let _ = self.window.drag_window();
                        }
                        ChassisHit::Screen(_, _) => {
                            if let Some(ios_pt) =
                                self.window_to_ios(self.cursor_pos.0, self.cursor_pos.1)
                            {
                                let ctrl_held = self.modifiers.control_key();
                                let live_touch_active =
                                    self.input.supports_live_touch() && !ctrl_held;
                                let live_pinch_active =
                                    ctrl_held && self.options.platform == DevicePlatform::Android;
                                let base_r = (self
                                    .current_video_size
                                    .width
                                    .min(self.current_video_size.height)
                                    .max(200) as f64)
                                    * 0.14;

                                if live_touch_active {
                                    self.telemetry.record_pointer_input();
                                    self.input_dispatcher.send(InputCommand::TouchDown(ios_pt));
                                } else if live_pinch_active {
                                    self.telemetry.record_pointer_input();
                                    self.input_dispatcher.send(InputCommand::PinchStart {
                                        center: ios_pt,
                                        radius: base_r,
                                    });
                                }

                                self.left_press = Some(PressState {
                                    win_start: self.cursor_pos,
                                    ios_start: ios_pt,
                                    started_at: Instant::now(),
                                    last_move_sent: Instant::now(),
                                    ctrl_held,
                                    live_touch_active,
                                    live_pinch_active,
                                    pinch_base_radius: base_r,
                                    pinch_last_radius: base_r,
                                });
                            }
                        }
                        ChassisHit::Outside => {}
                    }
                }
                (MouseButton::Left, ElementState::Released) => {
                    if self.pressed_button != 0.0 {
                        self.pressed_button = 0.0;
                        self.window.request_redraw();
                    }
                    if let Some(press) = self.left_press.take() {
                        let end_pt =
                            self.window_to_ios_clamped(self.cursor_pos.0, self.cursor_pos.1);
                        let dx = self.cursor_pos.0 - press.win_start.0;
                        let dy = self.cursor_pos.1 - press.win_start.1;
                        let dist = (dx * dx + dy * dy).sqrt();
                        let elapsed_ms = press.started_at.elapsed().as_millis() as u64;
                        if press.live_touch_active {
                            self.input_dispatcher.send(InputCommand::TouchUp(end_pt));
                        } else if press.live_pinch_active {
                            self.input_dispatcher.send(InputCommand::PinchEnd {
                                center: press.ios_start,
                                radius: press.pinch_last_radius,
                            });
                        } else if press.ctrl_held && dist >= 10.0 {
                            let scale = if dy < 0.0 {
                                (1.0 + (dist / 150.0)).min(2.5)
                            } else {
                                (1.0 - (dist / 220.0)).max(0.35)
                            };
                            self.input_dispatcher.send(InputCommand::Pinch {
                                center: press.ios_start,
                                scale,
                                velocity: 1.0,
                            });
                        } else if dist < 8.0 && elapsed_ms < 250 {
                            self.input_dispatcher
                                .send(InputCommand::Tap(press.ios_start));
                        } else {
                            self.input_dispatcher.send(InputCommand::Drag {
                                from: press.ios_start,
                                to: end_pt,
                                duration_ms: elapsed_ms.clamp(60, 1200),
                            });
                        }
                    }
                }
                (MouseButton::Right, ElementState::Pressed) => {
                    if self.options.platform == DevicePlatform::Android {
                        match self.options.right_click_action {
                            RightClickAction::EdgeSwipeBack => {
                                self.press_hardware_button(HardwareButton::Back);
                            }
                            RightClickAction::Home => {
                                self.press_hardware_button(HardwareButton::Home);
                            }
                            RightClickAction::None => {}
                        }
                    } else {
                        let h = self.options.ios_logical_size.height as f64;
                        match self.options.right_click_action {
                            RightClickAction::EdgeSwipeBack => {
                                self.input_dispatcher.send(InputCommand::Drag {
                                    from: Point::new(4.0, h * 0.5),
                                    to: Point::new(180.0, h * 0.5),
                                    duration_ms: 140,
                                });
                            }
                            RightClickAction::Home => {
                                self.press_hardware_button(HardwareButton::Home);
                            }
                            RightClickAction::None => {}
                        }
                    }
                }
                (MouseButton::Middle, ElementState::Pressed) => {
                    self.press_hardware_button(HardwareButton::Home);
                }
                (MouseButton::Back, ElementState::Pressed) => {
                    self.press_hardware_button(HardwareButton::Back);
                }
                (MouseButton::Forward, ElementState::Pressed) => {
                    self.press_hardware_button(HardwareButton::AppSwitcher);
                }
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64 * 45.0, y as f64 * 75.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x, pos.y),
                };
                if let Some(center) = self.window_to_ios(self.cursor_pos.0, self.cursor_pos.1) {
                    if self.modifiers.control_key() {
                        let scale = if dy > 0.0 { 1.45 } else { 0.65 };
                        self.input_dispatcher.send(InputCommand::Pinch {
                            center,
                            scale,
                            velocity: 1.0,
                        });
                    } else if self.input.supports_native_scroll() {
                        let (h_sc, v_sc) = match delta {
                            MouseScrollDelta::LineDelta(x, y) => (x * 1.5, y * 1.5),
                            MouseScrollDelta::PixelDelta(pos) => {
                                ((pos.x / 28.0) as f32, (pos.y / 28.0) as f32)
                            }
                        };
                        self.input_dispatcher.send(InputCommand::Scroll {
                            center,
                            h_scroll: h_sc.clamp(-16.0, 16.0),
                            v_scroll: v_sc.clamp(-16.0, 16.0),
                        });
                    } else {
                        let (ios_dx, ios_dy) = match self.orientation {
                            PhoneOrientation::Portrait => (dx, dy),
                            PhoneOrientation::LandscapeLeft => (-dy, dx),
                            PhoneOrientation::LandscapeRight => (dy, -dx),
                        };
                        let short_w = self
                            .options
                            .ios_logical_size
                            .width
                            .min(self.options.ios_logical_size.height)
                            as f64;
                        let long_h = self
                            .options
                            .ios_logical_size
                            .width
                            .max(self.options.ios_logical_size.height)
                            as f64;
                        let target = Point::new(
                            (center.x + ios_dx).clamp(5.0, short_w - 5.0),
                            (center.y + ios_dy).clamp(5.0, long_h - 5.0),
                        );
                        self.input_dispatcher.send(InputCommand::Drag {
                            from: center,
                            to: target,
                            duration_ms: 120,
                        });
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if !text.is_empty() && !text.chars().all(|c| c.is_control()) {
                    self.input_dispatcher.send(InputCommand::TypeText(text));
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let ctrl = self.modifiers.control_key();
                let shift = self.modifiers.shift_key();
                let alt = self.modifiers.alt_key();

                if ctrl && !shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("q") => {
                            self.shutdown();
                            outcome.closed = true;
                            return outcome;
                        }
                        Key::Character(c) if c == "=" || c == "+" => {
                            self.apply_phone_scale(70.0);
                            return outcome;
                        }
                        Key::Character(c) if c == "-" => {
                            self.apply_phone_scale(-70.0);
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("a") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::SelectAll));
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("x") => {
                            if self.options.enable_clipboard_sync {
                                self.input_dispatcher
                                    .send(InputCommand::ClipboardCutFromPhone);
                            } else {
                                self.input_dispatcher
                                    .send(InputCommand::KeyAction(KeyAction::Cut));
                            }
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("z") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Undo));
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("y") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Redo));
                            return outcome;
                        }
                        _ => {}
                    }
                }

                if ctrl && shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("r") => {
                            self.rotate_next();
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("t") => {
                            self.toggle_always_on_top();
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("f") => {
                            self.toggle_hud_overlay();
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("b") => {
                            self.press_hardware_button(HardwareButton::Back);
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("o") => {
                            if self.options.platform == DevicePlatform::Android {
                                self.toggle_display_power();
                            }
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("n") => {
                            if self.options.platform == DevicePlatform::Android {
                                self.press_hardware_button(HardwareButton::ExpandNotifications);
                            }
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("h") => {
                            self.press_hardware_button(HardwareButton::Home);
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("a") => {
                            self.press_hardware_button(HardwareButton::AppSwitcher);
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("l") => {
                            self.press_hardware_button(HardwareButton::Lock);
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("s") => {
                            self.save_screenshot();
                            return outcome;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("z") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Redo));
                            return outcome;
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            self.press_hardware_button(HardwareButton::VolumeUp);
                            return outcome;
                        }
                        Key::Named(NamedKey::ArrowDown) => {
                            self.press_hardware_button(HardwareButton::VolumeDown);
                            return outcome;
                        }
                        _ => {}
                    }
                }

                if ctrl && !shift && self.options.enable_clipboard_sync {
                    if let Key::Character(c) = &event.logical_key {
                        if c.eq_ignore_ascii_case("c") && self.input.supports_clipboard() {
                            self.input_dispatcher
                                .send(InputCommand::ClipboardCopyFromPhone);
                            return outcome;
                        } else if c.eq_ignore_ascii_case("v") {
                            if let Ok(text) = DesktopClipboard::get_text() {
                                self.telemetry.record_typing_input();
                                self.input_dispatcher
                                    .send(InputCommand::ClipboardPasteToPhone(text));
                            }
                            return outcome;
                        }
                    }
                }

                match &event.logical_key {
                    Key::Named(NamedKey::Backspace) => {
                        self.telemetry.record_typing_input();
                        self.input_dispatcher
                            .send(InputCommand::TypeText("\u{0008}".to_string()));
                    }
                    Key::Named(NamedKey::Enter) => {
                        self.telemetry.record_typing_input();
                        self.input_dispatcher
                            .send(InputCommand::TypeText("\n".to_string()));
                    }
                    Key::Named(NamedKey::Tab) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::Tab));
                    }
                    Key::Named(NamedKey::Delete) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::Delete));
                    }
                    Key::Named(NamedKey::Home) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::Home));
                    }
                    Key::Named(NamedKey::End) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::End));
                    }
                    Key::Named(NamedKey::PageUp) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::PageUp));
                    }
                    Key::Named(NamedKey::PageDown) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::PageDown));
                    }
                    Key::Named(NamedKey::ArrowLeft) if !ctrl => {
                        let act = if shift {
                            KeyAction::SelectLeft
                        } else {
                            KeyAction::ArrowLeft
                        };
                        self.input_dispatcher.send(InputCommand::KeyAction(act));
                    }
                    Key::Named(NamedKey::ArrowRight) if !ctrl => {
                        let act = if shift {
                            KeyAction::SelectRight
                        } else {
                            KeyAction::ArrowRight
                        };
                        self.input_dispatcher.send(InputCommand::KeyAction(act));
                    }
                    Key::Named(NamedKey::ArrowUp) if !ctrl => {
                        let act = if shift {
                            KeyAction::SelectUp
                        } else {
                            KeyAction::ArrowUp
                        };
                        self.input_dispatcher.send(InputCommand::KeyAction(act));
                    }
                    Key::Named(NamedKey::ArrowDown) if !ctrl => {
                        let act = if shift {
                            KeyAction::SelectDown
                        } else {
                            KeyAction::ArrowDown
                        };
                        self.input_dispatcher.send(InputCommand::KeyAction(act));
                    }
                    Key::Named(NamedKey::Escape) => {
                        if self.options.platform == DevicePlatform::Android {
                            self.press_hardware_button(HardwareButton::Back);
                        } else {
                            self.press_hardware_button(HardwareButton::Home);
                        }
                    }
                    Key::Named(NamedKey::F3) => {
                        self.press_hardware_button(HardwareButton::AppSwitcher);
                    }
                    _ => {
                        if !ctrl && !alt {
                            if let Some(text) = &event.text {
                                let s = text.to_string();
                                if !s.is_empty() && !s.chars().all(|c| c.is_control()) {
                                    self.telemetry.record_typing_input();
                                    self.input_dispatcher.send(InputCommand::TypeText(s));
                                }
                            }
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.present_frame(true);
            }
            _ => {}
        }
        outcome
    }

    /// Presents the latest decoded video frame (or forces a UI/chrome redraw when `force_redraw`
    /// is true). Calling `present_frame(false)` directly from `UserEvent::PhoneFrameReady`
    /// bypasses Windows `WM_PAINT` starvation during 250-1000 Hz `WM_MOUSEMOVE` pointer drags.
    pub(crate) fn present_frame(&mut self, force_redraw: bool) -> bool {
        if let Some(min_dt) = self.min_present_interval {
            if self.last_present_at.elapsed() < min_dt {
                return false;
            }
        }
        self.poll_latest_frame();
        if !force_redraw && self.pending_present_id.is_none() {
            return false;
        }
        self.refresh_title();

        let present_t0 = Instant::now();
        let hud_lines = if self.hud_overlay_enabled {
            Some(self.hud_lines.as_slice())
        } else {
            None
        };
        let scale_factor = self.window.scale_factor() as f32;
        let is_android = self.options.platform == DevicePlatform::Android;
        match self.gpu.render(
            self.layout,
            self.orientation,
            self.hover_close,
            self.hover_button,
            self.pressed_button,
            self.pending_present_id,
            self.last_uploaded_id.is_some(),
            hud_lines,
            scale_factor,
            is_android,
        ) {
            Ok(render_outcome) => {
                let present_done = Instant::now();
                self.last_present_at = present_done;
                let present_ms = present_done.duration_since(present_t0).as_secs_f32() * 1000.0;
                let mut source_dt_ms: Option<f32> = None;
                if let RenderOutcome::NewFrameSubmitted(media_id) = render_outcome {
                    self.frame_pacer.on_presented(present_done);
                    if let Some((cur_ts, cur_hz)) = self.pending_present_source_ts.take() {
                        if let Some((prev_ts, prev_hz)) = self.last_presented_source_ts {
                            if prev_hz == cur_hz && cur_hz > 0 {
                                let delta = cur_ts.wrapping_sub(prev_ts);
                                if delta > 0 && delta < (cur_hz as i64) * 2 {
                                    source_dt_ms =
                                        Some((delta as f64 / cur_hz as f64 * 1000.0) as f32);
                                }
                            }
                        }
                        self.last_presented_source_ts = Some((cur_ts, cur_hz));
                    }
                    if let Some(ingress_at) = self.pending_present_ingress.take() {
                        self.telemetry.record_frame_age(
                            present_done
                                .saturating_duration_since(ingress_at)
                                .as_secs_f32()
                                * 1000.0,
                        );
                    }
                    if let (Some(ref sync), Some(ntp_us)) =
                        (&self.av_sync, self.pending_present_ntp_us.take())
                    {
                        let dec = sync.update_video(ClockAnchor {
                            epoch: media_id.epoch.max(1),
                            provenance: self.pending_present_provenance,
                            media_time_us: ntp_us,
                            host_time_us: sync.host_time_us_at(present_done),
                        });
                        self.telemetry.set_av_sync_full(
                            dec.state.as_str(),
                            dec.offset_ms,
                            Some(dec.drift_ppm),
                        );
                    }
                    self.pending_present_id = None;
                }
                self.telemetry.record_render_outcome_with_source_dt(
                    render_outcome,
                    present_ms,
                    source_dt_ms,
                );
                true
            }
            Err(e) => {
                warn!("GPU render warning: {e}");
                false
            }
        }
    }
}

/// Adaptive `TouchMove` send cadence in milliseconds:
/// - iOS direct HID: `4 ms` (250 Hz)
/// - Android USB ADB multiplex: `8 ms` (125 Hz — sub-frame at 90/120 Hz without saturating ADB)
/// - Android Wi-Fi ADB TCP: `11 ms` (~90 Hz — avoids TCP head-of-line blocking with video)
#[inline]
pub(crate) const fn touch_move_interval_ms(platform: DevicePlatform, is_wifi: bool) -> u64 {
    match (platform, is_wifi) {
        (DevicePlatform::Ios, _) => 4,
        (DevicePlatform::Android, false) => 8,
        (DevicePlatform::Android, true) => 11,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_touch_move_cadence_balances_smoothness_and_adb_headroom() {
        assert_eq!(touch_move_interval_ms(DevicePlatform::Ios, false), 4);
        assert_eq!(touch_move_interval_ms(DevicePlatform::Ios, true), 4);
        assert_eq!(touch_move_interval_ms(DevicePlatform::Android, false), 8);
        assert_eq!(touch_move_interval_ms(DevicePlatform::Android, true), 11);
    }
}
