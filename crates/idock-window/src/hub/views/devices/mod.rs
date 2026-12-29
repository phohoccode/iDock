mod controls;
mod device_cards;
mod setup;
#[cfg(test)]
mod tests;

use crate::hub::model::{LiveSessionSummary, MergedDevice, UiIntent};
use crate::ios_ui::IosPalette;
use idock_core::{IdockConfig, ResolvedLanguage, SessionId};
use std::collections::HashSet;

#[allow(clippy::too_many_arguments)]
pub(in crate::hub::views) fn draw_ios_devices_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    lang: ResolvedLanguage,
    devices: &[MergedDevice],
    connecting_keys: &HashSet<String>,
    is_global_busy: bool,
    live_sessions: &[LiveSessionSummary],
    active_session_id: Option<SessionId>,
    connect_error: Option<&idock_core::LocalizedError>,
    _config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    let airplay_session = live_sessions
        .iter()
        .find(|sess| sess.backend.contains("AirPlay"));
    let active_live = active_session_id
        .and_then(|id| live_sessions.iter().find(|s| s.session_id == id))
        .or_else(|| live_sessions.first());

    // 1. Hero Device Card(s) — supports simultaneous N iPhones + N Androids
    if devices.is_empty() {
        device_cards::draw_empty_devices_state(ui, pal, lang, airplay_session, intents);
    } else {
        device_cards::draw_device_cards(
            ui,
            pal,
            lang,
            devices,
            connecting_keys,
            is_global_busy,
            live_sessions,
            active_live,
            intents,
        );
    }

    // 2. Live Control Center + Independent Per-Device Audio Card
    if let Some(live) = active_live {
        controls::draw_live_controls_and_audio(ui, pal, lang, live, live_sessions, intents);
    }

    // 3. Inline readable bilingual error card
    if let Some(loc_err) = connect_error {
        setup::draw_connect_error_card(ui, pal, lang, loc_err, intents);
    }

    // 4. Contextual Setup — strictly scoped by platform
    setup::draw_contextual_setup_card(ui, pal, lang, devices, is_global_busy, intents);

    // 5. Subtle secondary AirPlay row
    let has_ios = devices
        .iter()
        .any(|d| d.platform == idock_core::DevicePlatform::Ios);
    if has_ios && airplay_session.is_none() {
        setup::draw_secondary_airplay_card(ui, pal, lang, is_global_busy, intents);
    }
}
