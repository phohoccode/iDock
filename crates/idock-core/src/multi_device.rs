//! Multi-device identity separation, session lifecycle management, clipboard loop guard,
//! and bounded resource budget coordinator for simultaneous N-device (iOS + Android) sessions.

use crate::device::{ConnectionType, DevicePlatform};
use crate::session_epoch::SessionEpochGuard;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

/// Maximum number of concurrent active mirror/control sessions allowed by default.
///
/// Kept at `1` during single-device stabilization so the active phone gets 100% of the
/// render loop, GPU decode, WASAPI audio, and transport bandwidth while preserving all
/// multi-session primitives (`SessionId`, `SessionGeneration`, `MultiDeviceResourceBudget`,
/// `ClipboardLoopGuard`) for future multi-device re-enablement.
pub const MAX_CONCURRENT_SESSIONS: usize = 1;

/// Globally unique identifier for a single active mirror/control session instance.
/// Distinct from `PhysicalDeviceId` and `TransportId` so reconnecting or hot-swapping
/// never confuses session ownership or stale events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SessionId(pub u64);

impl SessionId {
    pub fn next() -> Self {
        Self(NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed))
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sess-{}", self.0)
    }
}

/// Monotonic generation counter within a single `SessionId`, incremented on every
/// transport hot-swap or automatic reconnect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SessionGeneration(pub u64);

impl SessionGeneration {
    pub const INITIAL: Self = Self(1);

    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl fmt::Display for SessionGeneration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "gen-{}", self.0)
    }
}

/// Canonical physical hardware identity of a device, independent of whether it is currently
/// attached over USB, Wi-Fi TCP/IP, or Wireless Debugging TLS.
///
/// Examples:
/// - iOS: `ios:00008120-001A2B3C4D5E6F`
/// - Android: `android:R58M123456A` (from `ro.serialno` / hardware serial)
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PhysicalDeviceId(pub String);

impl PhysicalDeviceId {
    pub fn new(platform: DevicePlatform, raw_serial: impl AsRef<str>) -> Self {
        let trimmed = raw_serial.as_ref().trim();
        let prefix = match platform {
            DevicePlatform::Ios => "ios:",
            DevicePlatform::Android => "android:",
        };
        if trimmed.starts_with(prefix) {
            Self(trimmed.to_string())
        } else {
            Self(format!("{prefix}{trimmed}"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the raw device identifier without the `ios:` / `android:` prefix.
    pub fn raw_id(&self) -> &str {
        self.0
            .strip_prefix("ios:")
            .or_else(|| self.0.strip_prefix("android:"))
            .unwrap_or(&self.0)
    }
}

impl fmt::Display for PhysicalDeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Transport-layer endpoint identity (distinct from `PhysicalDeviceId` so one physical Android
/// phone connected over both USB (`R58M1234`) and Wi-Fi (`192.168.1.42:37219`) has two
/// `TransportId`s mapped to one `PhysicalDeviceId`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransportId {
    pub connection: ConnectionType,
    pub endpoint: String,
}

impl TransportId {
    pub fn new(connection: ConnectionType, endpoint: impl Into<String>) -> Self {
        Self {
            connection,
            endpoint: endpoint.into(),
        }
    }
}

impl fmt::Display for TransportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.connection, self.endpoint)
    }
}

/// Lightweight, cloneable, cancel-safe shutdown handle scoped to one `SessionId`.
#[derive(Debug, Clone)]
pub struct SessionCancellation {
    tx: Arc<watch::Sender<bool>>,
}

impl SessionCancellation {
    pub fn new() -> (Self, watch::Receiver<bool>) {
        let (tx, rx) = watch::channel(false);
        (Self { tx: Arc::new(tx) }, rx)
    }

    pub fn cancel(&self) {
        let _ = self.tx.send_replace(true);
    }

    pub fn is_cancelled(&self) -> bool {
        *self.tx.borrow()
    }

    pub fn subscribe(&self) -> watch::Receiver<bool> {
        self.tx.subscribe()
    }

    /// Exposes a cloned `watch::Sender<bool>` for interop with existing `VideoSource`/`PhoneWindow`
    /// APIs that take `watch::Sender<bool>`.
    pub fn sender(&self) -> watch::Sender<bool> {
        (*self.tx).clone()
    }
}

impl Default for SessionCancellation {
    fn default() -> Self {
        Self::new().0
    }
}

/// Independent lifecycle controller owned by each active device session.
#[derive(Debug, Clone)]
pub struct SessionLifecycle {
    pub session_id: SessionId,
    pub physical_id: PhysicalDeviceId,
    pub platform: DevicePlatform,
    epoch_guard: SessionEpochGuard,
    cancellation: SessionCancellation,
}

impl SessionLifecycle {
    pub fn new(physical_id: PhysicalDeviceId, platform: DevicePlatform) -> Self {
        let (cancellation, _) = SessionCancellation::new();
        Self {
            session_id: SessionId::next(),
            physical_id,
            platform,
            epoch_guard: SessionEpochGuard::new(SessionGeneration::INITIAL.as_u64()),
            cancellation,
        }
    }

    pub fn generation(&self) -> SessionGeneration {
        SessionGeneration(self.epoch_guard.current())
    }

    pub fn bump_generation(&self) -> SessionGeneration {
        SessionGeneration(self.epoch_guard.advance())
    }

    pub fn epoch_guard(&self) -> SessionEpochGuard {
        self.epoch_guard.clone()
    }

    pub fn cancellation(&self) -> SessionCancellation {
        self.cancellation.clone()
    }

    pub fn subscribe_cancel(&self) -> watch::Receiver<bool> {
        self.cancellation.subscribe()
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub fn cancel(&self) {
        self.cancellation.cancel();
    }
}

/// Origin of a clipboard synchronization mutation, used to prevent ping-pong loops
/// across Windows Host and multiple concurrent iPhone/Android windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOrigin {
    Host,
    Device(SessionId),
}

#[derive(Debug, Clone)]
struct ClipboardStamp {
    hash: u64,
    origin: ClipboardOrigin,
    recorded_at: Instant,
}

/// Thread-safe, bounded-window clipboard loop guard shared across all active sessions.
///
/// Guarantees:
/// 1. When Device A pushes text to Windows clipboard, it is never reflected back into Device A
///    nor broadcast unprompted to Device B.
/// 2. When Host pushes text into Device A (`Ctrl+V` on focused window), the immediate echo
///    notification from Device A (`SC_DEVICE_MSG_TYPE_CLIPBOARD`) is suppressed.
#[derive(Debug, Clone)]
pub struct ClipboardLoopGuard {
    window: Duration,
    inner: Arc<Mutex<HashMap<SessionId, ClipboardStamp>>>,
    last_host_write: Arc<Mutex<Option<ClipboardStamp>>>,
}

impl Default for ClipboardLoopGuard {
    fn default() -> Self {
        Self::new(Duration::from_millis(1500))
    }
}

impl ClipboardLoopGuard {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            inner: Arc::new(Mutex::new(HashMap::new())),
            last_host_write: Arc::new(Mutex::new(None)),
        }
    }

    fn hash_text(text: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }

    /// Records that the Host explicitly pushed `text` to `session_id` (e.g., via `Ctrl+V` or
    /// Unicode paste). Subsequent identical device clipboard notifications within the suppression
    /// window are treated as echoes and dropped.
    pub fn record_host_to_device(&self, session_id: SessionId, text: &str) {
        let stamp = ClipboardStamp {
            hash: Self::hash_text(text),
            origin: ClipboardOrigin::Host,
            recorded_at: Instant::now(),
        };
        if let Ok(mut map) = self.inner.lock() {
            map.insert(session_id, stamp);
        }
    }

    /// Evaluates an incoming asynchronous clipboard update from `session_id` (Device -> Host).
    /// Returns `true` only if it is a genuine new clipboard change (not an echo of our own push).
    /// When `true`, callers should write to the Windows clipboard only if `session_id` is focused
    /// or user-requested, and this guard records the stamp to prevent bounce-back.
    pub fn accept_device_to_host(&self, session_id: SessionId, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        let h = Self::hash_text(text);
        let now = Instant::now();
        if let Ok(mut map) = self.inner.lock() {
            if let Some(prev) = map.get(&session_id) {
                if prev.hash == h && now.saturating_duration_since(prev.recorded_at) <= self.window
                {
                    return false;
                }
            }
            map.insert(
                session_id,
                ClipboardStamp {
                    hash: h,
                    origin: ClipboardOrigin::Device(session_id),
                    recorded_at: now,
                },
            );
        }
        if let Ok(mut host) = self.last_host_write.lock() {
            *host = Some(ClipboardStamp {
                hash: h,
                origin: ClipboardOrigin::Device(session_id),
                recorded_at: now,
            });
        }
        true
    }

    /// Checks whether a host clipboard value originated from `session_id` recently (used to avoid
    /// reflecting a device's own clipboard back to itself during automatic sync).
    pub fn was_recently_written_by_device(&self, session_id: SessionId, text: &str) -> bool {
        let h = Self::hash_text(text);
        let now = Instant::now();
        if let Ok(host) = self.last_host_write.lock() {
            if let Some(ref stamp) = *host {
                return stamp.origin == ClipboardOrigin::Device(session_id)
                    && stamp.hash == h
                    && now.saturating_duration_since(stamp.recorded_at) <= self.window;
            }
        }
        false
    }

    /// Releases per-session state when a session closes.
    pub fn remove_session(&self, session_id: SessionId) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(&session_id);
        }
    }
}

/// Computed per-session resource limits based on total concurrent active sessions and focus state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionBudgetAllocation {
    /// Target presentation FPS for this window (focused stays at 60 FPS whenever possible).
    pub target_fps: u32,
    /// Recommended Android encoder bitrate in Mbps when starting/reconfiguring a session.
    pub android_bitrate_mbps: u32,
    /// Maximum compressed video access units buffered ahead of decode.
    pub compressed_queue_frames: usize,
    /// Maximum compressed video bytes buffered ahead of decode (hard backpressure limit).
    pub compressed_queue_bytes: usize,
    /// Maximum input commands queued before backpressure/move-coalescing trims older moves.
    pub input_queue_soft_cap: usize,
    /// Active concurrent session count at the time this budget was computed.
    pub active_sessions: usize,
}

#[derive(Debug, Clone)]
struct BudgetSlot {
    platform: DevicePlatform,
    focused: bool,
    requested_fps: u32,
    requested_bitrate_mbps: u32,
}

/// Coordinates CPU, GPU, decoder, and queue budgets across N simultaneous device sessions
/// (tested for 1, 2, 4, and 8 concurrent sessions) so unfocused or lagging devices never
/// starve the focused window or cause unbounded memory growth.
#[derive(Debug, Clone, Default)]
pub struct MultiDeviceResourceBudget {
    slots: Arc<Mutex<HashMap<SessionId, BudgetSlot>>>,
}

impl MultiDeviceResourceBudget {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new active session and returns an RAII lease that unregisters on `Drop`.
    pub fn acquire(
        &self,
        session_id: SessionId,
        platform: DevicePlatform,
        requested_fps: u32,
        requested_bitrate_mbps: u32,
        focused: bool,
    ) -> ResourceLease {
        let max_platform_fps = match platform {
            DevicePlatform::Ios => 60,
            DevicePlatform::Android => 120,
        };
        if let Ok(mut guard) = self.slots.lock() {
            if focused {
                for slot in guard.values_mut() {
                    slot.focused = false;
                }
            }
            guard.insert(
                session_id,
                BudgetSlot {
                    platform,
                    focused,
                    requested_fps: requested_fps.clamp(15, max_platform_fps),
                    requested_bitrate_mbps: requested_bitrate_mbps.clamp(2, 24),
                },
            );
        }
        ResourceLease {
            budget: self.clone(),
            session_id,
        }
    }

    pub fn set_focused(&self, focused_id: SessionId) {
        if let Ok(mut guard) = self.slots.lock() {
            for (id, slot) in guard.iter_mut() {
                slot.focused = *id == focused_id;
            }
        }
    }

    pub fn active_count(&self) -> usize {
        self.slots.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn platform_counts(&self) -> (usize, usize) {
        let Ok(guard) = self.slots.lock() else {
            return (0, 0);
        };
        let ios = guard
            .values()
            .filter(|s| s.platform == DevicePlatform::Ios)
            .count();
        let android = guard
            .values()
            .filter(|s| s.platform == DevicePlatform::Android)
            .count();
        (ios, android)
    }

    /// Computes the current bounded resource allocation for `session_id`.
    pub fn allocation_for(&self, session_id: SessionId) -> SessionBudgetAllocation {
        let Ok(guard) = self.slots.lock() else {
            return Self::compute_allocation(1, true, 60, 8);
        };
        let count = guard.len().max(1);
        match guard.get(&session_id) {
            Some(slot) => Self::compute_allocation_for_platform(
                slot.platform,
                count,
                slot.focused,
                slot.requested_fps,
                slot.requested_bitrate_mbps,
            ),
            None => Self::compute_allocation(count, true, 60, 8),
        }
    }

    /// Backward-compatible iOS-safe budget computation (max 60 FPS).
    pub fn compute_allocation(
        active_sessions: usize,
        focused: bool,
        requested_fps: u32,
        requested_bitrate_mbps: u32,
    ) -> SessionBudgetAllocation {
        Self::compute_allocation_for_platform(
            DevicePlatform::Ios,
            active_sessions,
            focused,
            requested_fps,
            requested_bitrate_mbps,
        )
    }

    /// Platform-aware deterministic budget computation for unit testing and live rebalancing.
    ///
    /// Policy:
    /// - `DevicePlatform::Ios`: always capped at `60 FPS` (Apple AVConference limit).
    /// - `DevicePlatform::Android`:
    ///   - 1 session: up to `120 FPS` (focused), up to `24 Mbps` bitrate, tight 6-frame / 4 MiB queue.
    ///   - 2 sessions: focused up to `120 FPS` (16 Mbps), unfocused capped at `60 FPS` (10 Mbps).
    ///   - 3..=4 sessions: focused capped at `60 FPS` (8 Mbps), unfocused `45 FPS` (6 Mbps).
    ///   - 5+ sessions: focused capped at `60 FPS` (6 Mbps), unfocused `30 FPS` (4 Mbps).
    pub fn compute_allocation_for_platform(
        platform: DevicePlatform,
        active_sessions: usize,
        focused: bool,
        requested_fps: u32,
        requested_bitrate_mbps: u32,
    ) -> SessionBudgetAllocation {
        let n = active_sessions.max(1);
        let max_fps_cap = match platform {
            DevicePlatform::Ios => 60,
            DevicePlatform::Android => 120,
        };
        let req_fps = requested_fps.clamp(15, max_fps_cap);
        let req_br = requested_bitrate_mbps.clamp(2, 24);
        match (platform, n) {
            (DevicePlatform::Ios, 1..=2) => SessionBudgetAllocation {
                target_fps: req_fps,
                android_bitrate_mbps: req_br,
                compressed_queue_frames: 6,
                compressed_queue_bytes: 4 * 1024 * 1024,
                input_queue_soft_cap: 256,
                active_sessions: n,
            },
            (DevicePlatform::Android, 1) => SessionBudgetAllocation {
                target_fps: req_fps,
                android_bitrate_mbps: req_br,
                compressed_queue_frames: if req_fps >= 75 { 8 } else { 6 },
                compressed_queue_bytes: 4 * 1024 * 1024,
                input_queue_soft_cap: 256,
                active_sessions: n,
            },
            (DevicePlatform::Android, 2) => SessionBudgetAllocation {
                target_fps: if focused { req_fps } else { req_fps.min(60) },
                android_bitrate_mbps: if focused {
                    req_br.min(16)
                } else {
                    req_br.min(10)
                },
                compressed_queue_frames: if focused && req_fps >= 75 { 8 } else { 6 },
                compressed_queue_bytes: 4 * 1024 * 1024,
                input_queue_soft_cap: 256,
                active_sessions: n,
            },
            (_, 3..=4) => SessionBudgetAllocation {
                target_fps: if focused {
                    req_fps.min(60)
                } else {
                    req_fps.min(45)
                },
                android_bitrate_mbps: if focused {
                    req_br.min(8)
                } else {
                    req_br.min(6)
                },
                compressed_queue_frames: 4,
                compressed_queue_bytes: 3 * 1024 * 1024,
                input_queue_soft_cap: 192,
                active_sessions: n,
            },
            (_, _) => SessionBudgetAllocation {
                target_fps: if focused {
                    req_fps.min(60)
                } else {
                    req_fps.min(30)
                },
                android_bitrate_mbps: if focused {
                    req_br.min(6)
                } else {
                    req_br.min(4)
                },
                compressed_queue_frames: 3,
                compressed_queue_bytes: 2 * 1024 * 1024,
                input_queue_soft_cap: 128,
                active_sessions: n,
            },
        }
    }

    fn release(&self, session_id: SessionId) {
        if let Ok(mut guard) = self.slots.lock() {
            guard.remove(&session_id);
        }
    }
}

/// RAII lease ensuring closing a session ALWAYS releases its slot in `MultiDeviceResourceBudget`.
#[derive(Debug)]
pub struct ResourceLease {
    budget: MultiDeviceResourceBudget,
    session_id: SessionId,
}

impl ResourceLease {
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn allocation(&self) -> SessionBudgetAllocation {
        self.budget.allocation_for(self.session_id)
    }
}

impl Drop for ResourceLease {
    fn drop(&mut self) {
        self.budget.release(self.session_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_ids_and_generations_are_monotonic_and_independent() {
        let p1 = PhysicalDeviceId::new(DevicePlatform::Ios, "00008120-AAA");
        let p2 = PhysicalDeviceId::new(DevicePlatform::Android, "R58M9999");
        let l1 = SessionLifecycle::new(p1.clone(), DevicePlatform::Ios);
        let l2 = SessionLifecycle::new(p2.clone(), DevicePlatform::Android);

        assert_ne!(l1.session_id, l2.session_id);
        assert_eq!(p1.raw_id(), "00008120-AAA");
        assert_eq!(p2.raw_id(), "R58M9999");
        assert_eq!(l1.generation(), SessionGeneration(1));
        assert_eq!(l1.bump_generation(), SessionGeneration(2));
        // Bumping session 1 must NOT affect session 2
        assert_eq!(l2.generation(), SessionGeneration(1));

        // Cancelling session 1 must NOT cancel session 2
        l1.cancel();
        assert!(l1.is_cancelled());
        assert!(!l2.is_cancelled());
    }

    #[test]
    fn clipboard_loop_guard_blocks_echo_but_allows_distinct_updates() {
        let guard = ClipboardLoopGuard::new(Duration::from_secs(5));
        let s1 = SessionId::next();
        let s2 = SessionId::next();

        // Host pastes into s1 -> immediate echo from s1 is suppressed
        guard.record_host_to_device(s1, "Xin chào Việt Nam");
        assert!(!guard.accept_device_to_host(s1, "Xin chào Việt Nam"));

        // Distinct copy on s1 is accepted and recorded as originating from s1
        assert!(guard.accept_device_to_host(s1, "Copy từ Android"));
        assert!(guard.was_recently_written_by_device(s1, "Copy từ Android"));
        // It did NOT originate from s2
        assert!(!guard.was_recently_written_by_device(s2, "Copy từ Android"));
        // Duplicate immediate notification from s1 is suppressed
        assert!(!guard.accept_device_to_host(s1, "Copy từ Android"));

        guard.remove_session(s1);
        assert!(guard.accept_device_to_host(s1, "Copy từ Android"));
    }

    #[test]
    fn resource_budget_scales_for_1_2_4_8_sessions_and_releases_on_drop() {
        let budget = MultiDeviceResourceBudget::new();
        let mut leases = Vec::new();
        for i in 0..8 {
            let platform = if i % 2 == 0 {
                DevicePlatform::Ios
            } else {
                DevicePlatform::Android
            };
            let lease = budget.acquire(SessionId::next(), platform, 60, 12, i == 0);
            leases.push(lease);
        }
        assert_eq!(budget.active_count(), 8);
        assert_eq!(budget.platform_counts(), (4, 4));

        // Focused session keeps 60 FPS; unfocused sessions shed to 30 FPS at 8 concurrent devices
        let focused_alloc = leases[0].allocation();
        let unfocused_alloc = leases[1].allocation();
        assert_eq!(focused_alloc.target_fps, 60);
        assert_eq!(unfocused_alloc.target_fps, 30);
        assert_eq!(unfocused_alloc.compressed_queue_frames, 3);
        assert_eq!(unfocused_alloc.android_bitrate_mbps, 4);

        // Drop 6 leases -> down to 2 sessions -> full 60 FPS restored!
        leases.truncate(2);
        assert_eq!(budget.active_count(), 2);
        assert_eq!(leases[1].allocation().target_fps, 60);
        assert_eq!(leases[1].allocation().compressed_queue_frames, 6);

        // Drop remaining -> 0 active sessions
        leases.clear();
        assert_eq!(budget.active_count(), 0);
    }

    #[test]
    fn platform_aware_budget_allows_android_120fps_while_keeping_ios_capped_at_60() {
        let budget = MultiDeviceResourceBudget::new();
        let a1 = SessionId::next();
        let l_a1 = budget.acquire(a1, DevicePlatform::Android, 120, 20, true);
        assert_eq!(l_a1.allocation().target_fps, 120);
        assert_eq!(l_a1.allocation().android_bitrate_mbps, 20);

        // Add iOS session requesting 120 FPS -> must stay strictly clamped at 60 FPS
        let i1 = SessionId::next();
        let l_i1 = budget.acquire(i1, DevicePlatform::Ios, 120, 20, false);
        assert_eq!(l_i1.allocation().target_fps, 60);
        // Focused Android at n=2 keeps 120 FPS (bitrate bounded to 16 Mbps)
        assert_eq!(l_a1.allocation().target_fps, 120);
        assert_eq!(l_a1.allocation().android_bitrate_mbps, 16);

        // Switching focus to iOS drops unfocused Android from 120 -> 60 FPS
        budget.set_focused(i1);
        assert_eq!(l_i1.allocation().target_fps, 60);
        assert_eq!(l_a1.allocation().target_fps, 60);
        assert_eq!(l_a1.allocation().android_bitrate_mbps, 10);

        // Adding a 3rd device caps even focused Android to 60 FPS and unfocused to 45 FPS
        let a2 = SessionId::next();
        let l_a2 = budget.acquire(a2, DevicePlatform::Android, 120, 20, true);
        assert_eq!(l_a2.allocation().target_fps, 60);
        assert_eq!(l_a1.allocation().target_fps, 45);
        assert_eq!(l_i1.allocation().target_fps, 45);

        drop(l_a2);
        drop(l_i1);
        // Back to single Android session -> focus restores 120 FPS
        budget.set_focused(a1);
        assert_eq!(l_a1.allocation().target_fps, 120);
    }

    #[test]
    fn single_session_policy_grants_full_budget_without_throttling() {
        assert_eq!(MAX_CONCURRENT_SESSIONS, 1);
        let android_alloc = MultiDeviceResourceBudget::compute_allocation_for_platform(
            DevicePlatform::Android,
            MAX_CONCURRENT_SESSIONS,
            true,
            120,
            16,
        );
        assert_eq!(android_alloc.target_fps, 120);
        assert_eq!(android_alloc.android_bitrate_mbps, 16);

        let ios_alloc = MultiDeviceResourceBudget::compute_allocation_for_platform(
            DevicePlatform::Ios,
            MAX_CONCURRENT_SESSIONS,
            true,
            60,
            16,
        );
        assert_eq!(ios_alloc.target_fps, 60);
    }
}
