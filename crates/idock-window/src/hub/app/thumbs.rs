use super::ControlHubApp;
use crate::hub::model::{thumbnail_batch_policy, FileBridgeSubTab, HubEvent, HubTab};
use crate::hub::thumb_cache::{decode_square_thumb_rgba, read_cached_thumb, write_cached_thumb};
use idock_core::DevicePlatform;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

impl ControlHubApp {
    pub(super) fn cancel_thumb_worker(&mut self) {
        if let Some(cancel) = self.thumb_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.files_state.clear_thumb_session_state();
    }

    pub(super) fn maybe_spawn_thumb_batch(&mut self) {
        // If the user scrolled completely past the currently downloading batch, cancel the stale
        // off-screen batch immediately so newly visible tiles never wait behind off-screen ones!
        if self.files_state.thumb_viewport_stale && self.files_state.thumb_worker_busy {
            self.files_state.thumb_viewport_stale = false;
            if let Some(cancel) = self.thumb_cancel.take() {
                cancel.store(true, Ordering::Relaxed);
            }
            self.files_state.thumb_in_flight.clear();
            self.files_state.thumb_worker_busy = false;
        }

        if self.tab != HubTab::Files
            || self.files_state.sub_tab != FileBridgeSubTab::Media
            || self.config.file_bridge_media_view != idock_core::MediaViewMode::Grid
            || self.files_state.loading
            || self.files_state.transfer_progress.is_some()
            || self.files_state.thumb_worker_busy
            || self.files_state.thumb_wanted.is_empty()
        {
            return;
        }

        let target = self.resolve_file_bridge_target();
        let is_wifi = target.as_ref().map(|t| t.is_wifi).unwrap_or(false)
            || self
                .files_state
                .overview
                .as_ref()
                .map(|ov| ov.storage.transport == idock_core::FileBridgeTransport::Wifi)
                .unwrap_or(false);
        let mirror_active = !self.phones.is_empty();
        let (batch_limit, scroll_debounce) = thumbnail_batch_policy(is_wifi, mirror_active);

        // Adaptive scroll-settle debounce: avoids firing network requests for rows the user
        // flicked past when scrubbing through large galleries, and yields gently over Wi-Fi.
        if let Some(last_scroll) = self.files_state.thumb_last_scroll_at {
            if last_scroll.elapsed() < scroll_debounce {
                return;
            }
        }

        let batch: Vec<String> = self
            .files_state
            .thumb_wanted
            .drain(..)
            .filter(|p| {
                !self.files_state.thumb_textures.contains_key(p)
                    && !self.files_state.thumb_in_flight.contains(p)
            })
            .take(batch_limit)
            .collect();
        if batch.is_empty() {
            return;
        }
        for p in &batch {
            self.files_state.thumb_in_flight.insert(p.clone());
        }
        self.files_state.thumb_worker_busy = true;
        let cancel = Arc::new(AtomicBool::new(false));
        self.thumb_cancel = Some(Arc::clone(&cancel));

        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let (platform, udid, cache_dev_key) = match target {
            Some(t) => (t.platform, Some(t.transport_id), t.physical_id),
            None => (DevicePlatform::Ios, None, "default".to_string()),
        };
        let proxy = self.proxy.clone();

        std::thread::spawn(move || {
            // 1. Instant 0ms hits from the bounded 50 MB local disk cache (zero device RPCs!)
            let mut misses = Vec::new();
            for path in batch {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(cached_bytes) = read_cached_thumb(&cache_dev_key, &path) {
                    let rgba = decode_square_thumb_rgba(&cached_bytes, 200);
                    let _ = proxy.send_event(HubEvent::MediaThumbReady {
                        remote_path: path,
                        rgba,
                    });
                } else {
                    misses.push(path);
                }
            }

            // 2. Fetch remaining visible misses in a single warm batch; offload disk cache
            // writes, pruning, and CPU JPEG decode/resize to a dedicated parallel decode worker
            // so the download loop runs at full network speed without blocking per tile!
            if !misses.is_empty() && !cancel.load(Ordering::Relaxed) {
                let (dec_tx, dec_rx) =
                    std::sync::mpsc::sync_channel::<(String, Option<Vec<u8>>)>(16);
                let emit_proxy = proxy.clone();
                let emit_key = cache_dev_key.clone();
                let dec_cancel = Arc::clone(&cancel);
                let dec_worker = std::thread::Builder::new()
                    .name("idock-thumb-decode".into())
                    .spawn(move || {
                        while let Ok((remote_path, bytes_opt)) = dec_rx.recv() {
                            if dec_cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            let rgba = bytes_opt.and_then(|bytes| {
                                write_cached_thumb(&emit_key, &remote_path, &bytes);
                                decode_square_thumb_rgba(&bytes, 200)
                            });
                            let _ = emit_proxy
                                .send_event(HubEvent::MediaThumbReady { remote_path, rgba });
                        }
                    })
                    .ok();

                let on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync> =
                    Arc::new(move |remote_path, bytes_opt| {
                        let _ = dec_tx.send((remote_path, bytes_opt));
                    });
                let _ = cb.fetch_media_thumbnails_batch(
                    &cfg,
                    platform,
                    udid.as_deref(),
                    misses,
                    Arc::clone(&cancel),
                    on_thumb,
                );
                // `on_thumb` dropped here -> closes `dec_tx` so decode worker drains and exits cleanly
                if let Some(h) = dec_worker {
                    let _ = h.join();
                }
            }

            if !cancel.load(Ordering::Relaxed) {
                let _ = proxy.send_event(HubEvent::MediaThumbBatchFinished);
            }
        });
    }
}
