use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub(super) const STAGE_SAMPLE_WINDOW: usize = 300;
pub(super) const STAGE_SAMPLE_MAX_AGE: Duration = Duration::from_secs(2);

#[cfg(target_os = "windows")]
pub(super) fn sample_process_cpu_time_100ns() -> Option<u64> {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn GetProcessTimes(
            process: *mut std::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let mut create = FileTime::default();
    let mut exit = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut create,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return None;
    }
    let k = ((kernel.high as u64) << 32) | (kernel.low as u64);
    let u = ((user.high as u64) << 32) | (user.low as u64);
    Some(k.saturating_add(u))
}

#[cfg(not(target_os = "windows"))]
pub(super) fn sample_process_cpu_time_100ns() -> Option<u64> {
    None
}

#[inline]
pub(super) fn ewma(prev: f32, sample: f32, alpha: f32) -> f32 {
    if prev == 0.0 {
        sample
    } else {
        prev * (1.0 - alpha) + sample * alpha
    }
}

pub(super) fn push_sample(ring: &mut VecDeque<(Instant, f32)>, value: f32) {
    push_sample_at(ring, value, Instant::now());
}

pub(super) fn push_sample_at(ring: &mut VecDeque<(Instant, f32)>, value: f32, now: Instant) {
    if !value.is_finite() || value < 0.0 {
        return;
    }
    while let Some(&(ts, _)) = ring.front() {
        if ring.len() >= STAGE_SAMPLE_WINDOW
            || now.saturating_duration_since(ts) > STAGE_SAMPLE_MAX_AGE
        {
            ring.pop_front();
        } else {
            break;
        }
    }
    ring.push_back((now, value));
}

fn collect_window_samples(
    samples: &VecDeque<(Instant, f32)>,
    now: Instant,
    buf: &mut [f32; STAGE_SAMPLE_WINDOW],
) -> usize {
    let mut n = 0usize;
    for &(ts, val) in samples.iter() {
        if now.saturating_duration_since(ts) <= STAGE_SAMPLE_MAX_AGE && n < STAGE_SAMPLE_WINDOW {
            buf[n] = val;
            n += 1;
        }
    }
    // If all samples aged out during a static screen pause, fall back to the most recent samples
    // so HUD/snapshots don't abruptly drop to 0.0 while waiting for the next motion frame.
    if n == 0 && !samples.is_empty() {
        for &(_, val) in samples.iter().rev().take(32) {
            buf[n] = val;
            n += 1;
        }
    }
    n
}

pub(super) fn compute_quantile(samples: &VecDeque<(Instant, f32)>, q: f32, now: Instant) -> f32 {
    let mut buf = [0.0_f32; STAGE_SAMPLE_WINDOW];
    let n = collect_window_samples(samples, now, &mut buf);
    if n == 0 {
        return 0.0;
    }
    let slice = &mut buf[..n];
    slice.sort_by(|a, b| a.total_cmp(b));
    let idx = ((n as f32 * q).ceil() as usize)
        .saturating_sub(1)
        .min(n - 1);
    slice[idx]
}

pub(super) fn compute_quantiles(
    samples: &VecDeque<(Instant, f32)>,
    now: Instant,
) -> (f32, f32, f32, f32) {
    let mut buf = [0.0_f32; STAGE_SAMPLE_WINDOW];
    let n = collect_window_samples(samples, now, &mut buf);
    if n == 0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let slice = &mut buf[..n];
    slice.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f32| {
        let idx = ((n as f32 * q).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1);
        slice[idx]
    };
    (at(0.50), at(0.95), at(0.99), slice[n - 1])
}
