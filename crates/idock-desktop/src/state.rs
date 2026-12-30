use crate::dto::{
    LiveSessionDto, LocalizedErrorDto, MergedDeviceDto, ResolvedFileTargetDto, SessionsPayloadDto,
};
use idock_cli::CliHubCallbacks;
use idock_core::{
    default_file_bridge_export_dir, localize_error_str, ClipboardLoopGuard, DevicePlatform,
    FileBridgeTransportMode, IdockConfig, LiveAudioController, MultiDeviceResourceBudget,
    ResolvedLanguage, ResourceLease, SessionBudgetAllocation, SessionId, TelemetryTracker,
};
use idock_window::{
    merge_devices_by_udid, FileBridgeTransportMismatch, HubBackendCallbacks, HubDeviceEntry,
    MergedDevice, PhoneWindowManagerHandle,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::sync::{watch, Semaphore};

/// Metadata tracked on the Tauri side for each live native `PhoneWindow` session.
pub struct ActiveSessionMeta {
    pub session_id: SessionId,
    pub physical_id: String,
    pub udid: String,
    pub platform: DevicePlatform,
    pub title: String,
    pub telemetry: TelemetryTracker,
    pub audio_ctrl: Option<LiveAudioController>,
    pub retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    pub budget_tx: Option<watch::Sender<SessionBudgetAllocation>>,
    pub _resource_lease: Option<ResourceLease>,
    pub always_on_top: bool,
    pub is_landscape: bool,
    pub display_power_on: bool,
}

pub struct DesktopAppState {
    pub rt: Arc<tokio::runtime::Runtime>,
    pub callbacks: Arc<CliHubCallbacks>,
    pub mirror_mgr: PhoneWindowManagerHandle,
    pub clipboard_guard: ClipboardLoopGuard,
    pub config: Mutex<IdockConfig>,
    pub devices: Mutex<Vec<MergedDevice>>,
    pub sessions: Mutex<HashMap<SessionId, ActiveSessionMeta>>,
    pub active_session_id: Mutex<Option<SessionId>>,
    pub connecting_keys: Mutex<HashSet<String>>,
    /// Serializes connect / auto-switch / disconnect transitions so rapid user clicks never
    /// race teardown against a new mirror launch.
    pub session_transition_lock: tokio::sync::Mutex<()>,
    pub transfer_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub thumb_semaphore: Arc<Semaphore>,
}

impl DesktopAppState {
    pub fn config_clone(&self) -> IdockConfig {
        self.config
            .lock()
            .map(|c| c.clone())
            .unwrap_or_else(|_| IdockConfig::default())
    }

    pub fn resolved_lang(&self) -> ResolvedLanguage {
        self.config_clone().language.resolve()
    }

    pub fn export_dir_path(&self) -> PathBuf {
        let cfg = self.config_clone();
        cfg.file_bridge_export_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_file_bridge_export_dir)
    }

    pub fn update_devices(&self, raw: &[HubDeviceEntry]) -> Vec<MergedDeviceDto> {
        let merged = merge_devices_by_udid(raw);
        let dtos: Vec<MergedDeviceDto> = merged.iter().map(MergedDeviceDto::from).collect();
        if let Ok(mut guard) = self.devices.lock() {
            *guard = merged;
        }
        dtos
    }

    pub fn devices_dto(&self) -> Vec<MergedDeviceDto> {
        self.devices
            .lock()
            .map(|d| d.iter().map(MergedDeviceDto::from).collect())
            .unwrap_or_default()
    }

    pub fn active_session_count(&self) -> usize {
        self.sessions.lock().map(|s| s.len()).unwrap_or(0)
    }

    /// Removes a closed/failed session from state maps, clears its clipboard loop guard entry,
    /// and updates `active_session_id` cleanly.
    pub fn cleanup_session_meta(&self, sid: SessionId) {
        self.clipboard_guard.remove_session(sid);
        if let Ok(mut map) = self.sessions.lock() {
            map.remove(&sid);
        }
        if let Ok(mut active) = self.active_session_id.lock() {
            if *active == Some(sid) {
                *active = self
                    .sessions
                    .lock()
                    .ok()
                    .and_then(|m| m.keys().next().copied());
            }
        }
    }

    /// Clears all tracked session metadata and clipboard guard entries (used before auto-switching
    /// in single-active-session mode). Returns the removed `SessionId`s.
    pub fn drain_all_session_meta(&self) -> Vec<SessionId> {
        let removed: Vec<SessionId> = self
            .sessions
            .lock()
            .map(|mut map| map.drain().map(|(sid, _)| sid).collect())
            .unwrap_or_default();
        for sid in &removed {
            self.clipboard_guard.remove_session(*sid);
        }
        if let Ok(mut active) = self.active_session_id.lock() {
            *active = None;
        }
        removed
    }

    /// Recomputes and broadcasts per-session resource & presentation FPS budgets across all live
    /// windows whenever sessions open, close, change focus, or update streaming settings.
    /// Keeps the focused Android window uncapped (up to 90/120 FPS) while throttling unfocused
    /// background windows (when 2+ sessions are active) so they never contend on the shared GPU
    /// & `idock-mirror-loop` thread.
    pub fn rebalance_budgets(&self) {
        let cfg = self.config_clone();
        let active_id = self.active_session_id.lock().ok().and_then(|g| *g);
        let updates: Vec<(SessionId, u32)> = {
            let Ok(map) = self.sessions.lock() else {
                return;
            };
            let count = map.len();
            if count == 0 {
                return;
            }
            let req_br = cfg.android_budget_bitrate_ceiling_mbps();
            let mut present_updates = Vec::with_capacity(count);
            for (sid, meta) in map.iter() {
                let focused = active_id.is_none_or(|a| a == *sid);
                let req_fps = match meta.platform {
                    DevicePlatform::Android => cfg.android_target_fps.budget_request_fps(),
                    DevicePlatform::Ios => cfg.target_fps,
                };
                let alloc = MultiDeviceResourceBudget::compute_allocation_for_platform(
                    meta.platform,
                    count,
                    focused,
                    req_fps,
                    req_br,
                );
                if let Some(ref tx) = meta.budget_tx {
                    let _ = tx.send_if_modified(|cur| {
                        if *cur != alloc {
                            *cur = alloc;
                            true
                        } else {
                            false
                        }
                    });
                }
                let present_budget = if count >= 2 && !focused {
                    30
                } else {
                    alloc.target_fps
                };
                present_updates.push((*sid, present_budget));
            }
            present_updates
        };
        for (sid, fps_cap) in updates {
            self.mirror_mgr.set_target_fps_budget(sid, fps_cap);
        }
    }

    pub fn sessions_payload(&self) -> SessionsPayloadDto {
        let active = self.active_session_id.lock().ok().and_then(|g| *g);
        let mut list: Vec<LiveSessionDto> = self
            .sessions
            .lock()
            .map(|map| {
                map.values()
                    .map(|m| {
                        let snap = m.telemetry.snapshot();
                        let audio_st = m.audio_ctrl.as_ref().map(|c| c.snapshot());
                        let backend_lc = snap.active_video_backend.to_lowercase();
                        let is_airplay = m.physical_id == "__airplay__" || m.udid == "__airplay__";
                        let is_wifi = is_airplay
                            || backend_lc.contains("wi-fi")
                            || backend_lc.contains("wifi")
                            || backend_lc.contains("airplay");
                        let is_recovering = matches!(
                            snap.state,
                            idock_core::SessionState::Recovering | idock_core::SessionState::Error
                        ) || backend_lc.contains("reconnect")
                            || backend_lc.contains("recover")
                            || backend_lc.contains("nối lại");
                        LiveSessionDto {
                            session_id: m.session_id.0,
                            physical_id: m.physical_id.clone(),
                            udid: m.udid.clone(),
                            platform: m.platform,
                            title: m.title.clone(),
                            state: snap.state,
                            fps: if snap.unique_frames_presented > 0 {
                                snap.unique_presented_fps.round() as u32
                            } else {
                                snap.fps.round() as u32
                            },
                            decode_ms: (snap.decode_ms * 10.0).round() / 10.0,
                            bitrate_kbps: snap.bitrate_kbps,
                            backend: snap.active_video_backend.clone(),
                            always_on_top: m.always_on_top,
                            is_landscape: m.is_landscape,
                            display_power_on: m.display_power_on,
                            audio_enabled: audio_st.as_ref().map(|a| a.enabled).unwrap_or(false),
                            audio_muted: audio_st.as_ref().map(|a| a.muted).unwrap_or(false),
                            audio_volume: audio_st.as_ref().map(|a| a.volume).unwrap_or(0.9),
                            has_audio_ctrl: m.audio_ctrl.is_some(),
                            can_retry_wifi: is_recovering && m.retry_wifi_notify.is_some(),
                            is_recovering,
                            is_airplay,
                            recovery_note: snap.last_error.clone(),
                            is_wifi,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        list.sort_by_key(|s| s.session_id);
        let effective_active = active
            .filter(|id| list.iter().any(|s| s.session_id == id.0))
            .map(|id| id.0)
            .or_else(|| list.first().map(|s| s.session_id));
        SessionsPayloadDto {
            sessions: list,
            active_session_id: effective_active,
            notice: None,
        }
    }

    pub fn resolve_file_bridge_target(
        &self,
        selected_physical_id: Option<&str>,
        mode: FileBridgeTransportMode,
    ) -> Result<ResolvedFileTargetDto, String> {
        let lang = self.resolved_lang();
        let devices = self.devices.lock().map(|d| d.clone()).unwrap_or_default();

        // Pick explicitly requested device, else active mirrored device, else first discovered device.
        let picked = selected_physical_id
            .and_then(|key| devices.iter().find(|d| d.physical_id == key))
            .or_else(|| {
                let active_id = self.active_session_id.lock().ok().and_then(|g| *g)?;
                let phys = self
                    .sessions
                    .lock()
                    .ok()?
                    .get(&active_id)
                    .map(|s| s.physical_id.clone())?;
                devices.iter().find(|d| d.physical_id == phys)
            })
            .or_else(|| devices.first());

        let Some(dev) = picked else {
            return Err(lang
                .pick(
                    "Chưa tìm thấy iPhone hoặc Android nào. Hãy cắm cáp USB hoặc kết nối Wi-Fi rồi bấm Làm mới.",
                    "No iPhone or Android device found. Connect via USB or Wi-Fi and click Refresh.",
                )
                .to_string());
        };

        if dev.platform == DevicePlatform::Android && dev.android_unauthorized {
            return Err(lang
                .pick(
                    "Thiết bị Android chưa cấp quyền Gỡ lỗi USB (USB Debugging). Hãy bấm Cho phép trên màn hình điện thoại.",
                    "Android device is unauthorized. Tap Allow on the USB Debugging prompt on your phone.",
                )
                .to_string());
        }

        match dev.file_bridge_transport_id(mode) {
            Ok((transport_id, is_wifi)) => Ok(ResolvedFileTargetDto {
                platform: dev.platform,
                physical_id: dev.physical_id.clone(),
                transport_id,
                display_name: dev.name.clone(),
                is_wifi,
            }),
            Err(FileBridgeTransportMismatch::NeedUsb) => Err(lang
                .pick(
                    "Bạn đang chọn chế độ USB nhưng thiết bị này hiện chỉ kết nối qua Wi-Fi. Hãy cắm cáp USB hoặc chuyển sang Tự động / Wi-Fi.",
                    "USB mode is selected, but this device is currently connected over Wi-Fi only. Plug in USB or switch to Auto / Wi-Fi.",
                )
                .to_string()),
            Err(FileBridgeTransportMismatch::NeedWifi) => Err(lang
                .pick(
                    "Bạn đang chọn chế độ Wi-Fi nhưng thiết bị Android này hiện chỉ kết nối qua USB. Hãy bật Gỡ lỗi không dây / Wi-Fi hoặc chuyển sang Tự động / USB.",
                    "Wi-Fi mode is selected, but this Android device is connected over USB only. Enable Wireless Debugging / Wi-Fi or switch to Auto / USB.",
                )
                .to_string()),
        }
    }

    pub fn localize_err(&self, raw: &str) -> LocalizedErrorDto {
        let lang = self.resolved_lang();
        let loc = localize_error_str(raw);
        LocalizedErrorDto::from_localized(&loc, lang)
    }

    pub fn list_audio_devices(&self) -> Vec<String> {
        self.callbacks.list_audio_devices()
    }
}
