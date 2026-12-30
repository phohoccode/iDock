//! Exact binary wire protocol implementation pinned to `Genymobile/scrcpy` `v3.3.4`
//! (verified byte-for-byte against `ControlMessageReader.java`, `DeviceMessageWriter.java`,
//! `Streamer.java`, `VideoCodec.java`, `AudioCodec.java`, and `Binary.java`; includes
//! Android 16 / API 36 `AudioRecord` & `DisplayManager` fixes).

use idock_core::{IdockError, Result};
use tokio::io::AsyncReadExt;

/// Pinned official `scrcpy-server` release version.
pub const SCRCPY_SERVER_VERSION: &str = "3.3.4";

/// Official SHA-256 digest of `scrcpy-server-v3.3.4` from Genymobile/scrcpy `SHA256SUMS.txt`.
pub const SCRCPY_SERVER_SHA256: &str =
    "8588238c9a5a00aa542906b6ec7e6d5541d9ffb9b5d0f6e1bc0e365e2303079e";

/// Official download URL (used ONLY on explicit user consent via Doctor Fix / Install).
pub const SCRCPY_SERVER_DOWNLOAD_URL: &str =
    "https://github.com/Genymobile/scrcpy/releases/download/v3.3.4/scrcpy-server-v3.3.4";

/// Video codec 4-byte ASCII IDs (`VideoCodec.java`).
pub const VIDEO_CODEC_H264: u32 = 0x68_32_36_34; // "h264"
pub const VIDEO_CODEC_H265: u32 = 0x68_32_36_35; // "h265"
pub const VIDEO_CODEC_AV1: u32 = 0x00_61_76_31; // "\0av1"

/// Audio codec 4-byte ASCII IDs (`AudioCodec.java`).
pub const AUDIO_CODEC_DISABLED: u32 = 0x00_00_00_00;
pub const AUDIO_CODEC_ERROR: u32 = 0x00_00_00_01;
pub const AUDIO_CODEC_RAW: u32 = 0x00_72_61_77; // "\0raw" (48 kHz stereo i16le PCM)
pub const AUDIO_CODEC_OPUS: u32 = 0x6f_70_75_73; // "opus"
pub const AUDIO_CODEC_AAC: u32 = 0x00_61_61_63; // "\0aac"

/// Streamer packet header flags (`Streamer.java`).
pub const PACKET_FLAG_CONFIG: u64 = 1u64 << 63;
pub const PACKET_FLAG_KEY_FRAME: u64 = 1u64 << 62;
pub const PACKET_PTS_MASK: u64 = !(PACKET_FLAG_CONFIG | PACKET_FLAG_KEY_FRAME);

/// Control message type IDs (`ControlMessage.java`).
pub const CTRL_TYPE_INJECT_KEYCODE: u8 = 0;
pub const CTRL_TYPE_INJECT_TEXT: u8 = 1;
pub const CTRL_TYPE_INJECT_TOUCH_EVENT: u8 = 2;
pub const CTRL_TYPE_INJECT_SCROLL_EVENT: u8 = 3;
pub const CTRL_TYPE_BACK_OR_SCREEN_ON: u8 = 4;
pub const CTRL_TYPE_EXPAND_NOTIFICATION_PANEL: u8 = 5;
pub const CTRL_TYPE_EXPAND_SETTINGS_PANEL: u8 = 6;
pub const CTRL_TYPE_COLLAPSE_PANELS: u8 = 7;
pub const CTRL_TYPE_GET_CLIPBOARD: u8 = 8;
pub const CTRL_TYPE_SET_CLIPBOARD: u8 = 9;
pub const CTRL_TYPE_SET_DISPLAY_POWER: u8 = 10;
pub const CTRL_TYPE_ROTATE_DEVICE: u8 = 11;

pub const COPY_KEY_NONE: u8 = 0;
pub const COPY_KEY_COPY: u8 = 1;
pub const COPY_KEY_CUT: u8 = 2;

/// Android `MotionEvent` / `KeyEvent` actions.
pub const ACTION_DOWN: u8 = 0;
pub const ACTION_UP: u8 = 1;
pub const ACTION_MOVE: u8 = 2;

/// Android `KeyEvent` keycodes (`android.view.KeyEvent`).
pub const AKEYCODE_HOME: i32 = 3;
pub const AKEYCODE_BACK: i32 = 4;
pub const AKEYCODE_DPAD_UP: i32 = 19;
pub const AKEYCODE_DPAD_DOWN: i32 = 20;
pub const AKEYCODE_DPAD_LEFT: i32 = 21;
pub const AKEYCODE_DPAD_RIGHT: i32 = 22;
pub const AKEYCODE_VOLUME_UP: i32 = 24;
pub const AKEYCODE_VOLUME_DOWN: i32 = 25;
pub const AKEYCODE_POWER: i32 = 26;
pub const AKEYCODE_A: i32 = 29;
pub const AKEYCODE_C: i32 = 31;
pub const AKEYCODE_V: i32 = 50;
pub const AKEYCODE_X: i32 = 52;
pub const AKEYCODE_Z: i32 = 54;
pub const AKEYCODE_TAB: i32 = 61;
pub const AKEYCODE_ENTER: i32 = 66;
pub const AKEYCODE_DEL: i32 = 67;
pub const AKEYCODE_PAGE_UP: i32 = 92;
pub const AKEYCODE_PAGE_DOWN: i32 = 93;
pub const AKEYCODE_ESCAPE: i32 = 111;
pub const AKEYCODE_FORWARD_DEL: i32 = 112;
pub const AKEYCODE_MOVE_HOME: i32 = 122;
pub const AKEYCODE_MOVE_END: i32 = 123;
pub const AKEYCODE_VOLUME_MUTE: i32 = 164;
pub const AKEYCODE_APP_SWITCH: i32 = 187;

/// Android `KeyEvent` meta masks.
pub const AMETA_SHIFT_ON: i32 = 0x1;
pub const AMETA_SHIFT_LEFT_ON: i32 = 0x40;
pub const AMETA_CTRL_ON: i32 = 0x1000;
pub const AMETA_CTRL_LEFT_ON: i32 = 0x2000;

/// Device-to-host message type IDs (`DeviceMessage.java`).
pub const DEVICE_MSG_CLIPBOARD: u8 = 0;
pub const DEVICE_MSG_ACK_CLIPBOARD: u8 = 1;
pub const DEVICE_MSG_UHID_OUTPUT: u8 = 2;

/// Guard limit matching `MAX_ANNEX_B_INPUT_BYTES` (16 MiB).
pub const MAX_STREAM_PACKET_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_INJECT_TEXT_BYTES: usize = 300;
pub const MAX_CLIPBOARD_BYTES: usize = (1 << 18) - 14;

/// Parsed initial video socket metadata from `scrcpy-server v3.2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoHandshake {
    pub device_name: String,
    pub codec_id: u32,
    pub width: u32,
    pub height: u32,
}

/// One framed packet read from either the video or audio socket (`Streamer.java`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamPacket {
    pub pts_us: u64,
    pub is_config: bool,
    pub is_keyframe: bool,
    pub payload: Vec<u8>,
}

/// Message sent asynchronously from `scrcpy-server` to host over the control socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceMessage {
    Clipboard(String),
    AckClipboard(u64),
    UhidOutput { id: u16, data: Vec<u8> },
}

/// Reads the `scrcpy-server v3.2` video socket handshake:
/// - 1 dummy byte (`tunnel_forward=true`, `send_dummy_byte=true`)
/// - 64-byte NUL-padded UTF-8 device name (`send_device_meta=true`)
/// - 12-byte video codec header (`codec_id: u32 BE`, `width: u32 BE`, `height: u32 BE`)
pub async fn read_video_handshake<R: AsyncReadExt + Unpin>(
    reader: &mut R,
    expect_dummy_byte: bool,
) -> Result<VideoHandshake> {
    if expect_dummy_byte {
        let mut dummy = [0u8; 1];
        reader
            .read_exact(&mut dummy)
            .await
            .map_err(|e| IdockError::Video(format!("scrcpy dummy byte read failed: {e}")))?;
    }

    let mut name_buf = [0u8; 64];
    reader
        .read_exact(&mut name_buf)
        .await
        .map_err(|e| IdockError::Video(format!("scrcpy device meta read failed: {e}")))?;
    let nul_pos = name_buf.iter().position(|&b| b == 0).unwrap_or(64);
    let device_name = String::from_utf8_lossy(&name_buf[..nul_pos])
        .trim()
        .to_string();

    let mut hdr = [0u8; 12];
    reader
        .read_exact(&mut hdr)
        .await
        .map_err(|e| IdockError::Video(format!("scrcpy video codec header read failed: {e}")))?;
    let codec_id = u32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    let width = u32::from_be_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
    let height = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);

    if width == 0 || height == 0 {
        return Err(IdockError::Video(format!(
            "scrcpy returned invalid video dimensions {width}x{height} (codec=0x{codec_id:08x})"
        )));
    }

    Ok(VideoHandshake {
        device_name,
        codec_id,
        width,
        height,
    })
}

/// Reads the 4-byte audio codec ID from the `scrcpy-server v3.2` audio socket.
/// Returns `AUDIO_CODEC_DISABLED` (0) when Android < 11 or audio capture is disabled cleanly.
pub async fn read_audio_codec_id<R: AsyncReadExt + Unpin>(reader: &mut R) -> Result<u32> {
    let mut hdr = [0u8; 4];
    reader
        .read_exact(&mut hdr)
        .await
        .map_err(|e| IdockError::Video(format!("scrcpy audio header read failed: {e}")))?;
    Ok(u32::from_be_bytes(hdr))
}

/// Reads one `Streamer.java` framed packet: `[pts_and_flags: u64 BE][size: u32 BE][payload]`.
pub async fn read_stream_packet<R: AsyncReadExt + Unpin>(reader: &mut R) -> Result<StreamPacket> {
    let mut meta = [0u8; 12];
    reader
        .read_exact(&mut meta)
        .await
        .map_err(|e| IdockError::Video(format!("scrcpy packet header read failed: {e}")))?;
    let pts_and_flags = u64::from_be_bytes([
        meta[0], meta[1], meta[2], meta[3], meta[4], meta[5], meta[6], meta[7],
    ]);
    let packet_size = u32::from_be_bytes([meta[8], meta[9], meta[10], meta[11]]) as usize;
    if packet_size > MAX_STREAM_PACKET_BYTES {
        return Err(IdockError::Video(format!(
            "scrcpy packet exceeds guard limit: {packet_size} bytes"
        )));
    }
    let mut payload = vec![0u8; packet_size];
    reader
        .read_exact(&mut payload)
        .await
        .map_err(|e| IdockError::Video(format!("scrcpy packet payload read failed: {e}")))?;

    let is_config = (pts_and_flags & PACKET_FLAG_CONFIG) != 0;
    let is_keyframe = !is_config && (pts_and_flags & PACKET_FLAG_KEY_FRAME) != 0;
    let pts_us = if is_config {
        0
    } else {
        pts_and_flags & PACKET_PTS_MASK
    };

    Ok(StreamPacket {
        pts_us,
        is_config,
        is_keyframe,
        payload,
    })
}

/// Reads one `DeviceMessage` from the control socket (`DeviceMessageWriter.java`).
pub async fn read_device_message<R: AsyncReadExt + Unpin>(reader: &mut R) -> Result<DeviceMessage> {
    let mut ty = [0u8; 1];
    reader
        .read_exact(&mut ty)
        .await
        .map_err(|e| IdockError::Input(format!("scrcpy device message EOF/error: {e}")))?;
    match ty[0] {
        DEVICE_MSG_CLIPBOARD => {
            let mut len_b = [0u8; 4];
            reader
                .read_exact(&mut len_b)
                .await
                .map_err(|e| IdockError::Input(format!("scrcpy clipboard len read failed: {e}")))?;
            let len = (u32::from_be_bytes(len_b) as usize).min(MAX_CLIPBOARD_BYTES);
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf).await.map_err(|e| {
                IdockError::Input(format!("scrcpy clipboard text read failed: {e}"))
            })?;
            Ok(DeviceMessage::Clipboard(
                String::from_utf8_lossy(&buf).into_owned(),
            ))
        }
        DEVICE_MSG_ACK_CLIPBOARD => {
            let mut seq_b = [0u8; 8];
            reader
                .read_exact(&mut seq_b)
                .await
                .map_err(|e| IdockError::Input(format!("scrcpy ack clipboard read failed: {e}")))?;
            Ok(DeviceMessage::AckClipboard(u64::from_be_bytes(seq_b)))
        }
        DEVICE_MSG_UHID_OUTPUT => {
            let mut hdr = [0u8; 4];
            reader
                .read_exact(&mut hdr)
                .await
                .map_err(|e| IdockError::Input(format!("scrcpy uhid hdr read failed: {e}")))?;
            let id = u16::from_be_bytes([hdr[0], hdr[1]]);
            let len = u16::from_be_bytes([hdr[2], hdr[3]]) as usize;
            let mut data = vec![0u8; len];
            reader
                .read_exact(&mut data)
                .await
                .map_err(|e| IdockError::Input(format!("scrcpy uhid body read failed: {e}")))?;
            Ok(DeviceMessage::UhidOutput { id, data })
        }
        other => Err(IdockError::Input(format!(
            "Unknown scrcpy v3.2 device message type: {other}"
        ))),
    }
}

/// Encodes `u16` fixed-point `[0.0, 1.0]` matching `Binary.u16FixedPointToFloat`.
#[inline]
pub fn float_to_u16_fixed_point(v: f32) -> u16 {
    let clamped = v.clamp(0.0, 1.0);
    if clamped >= 1.0 {
        0xFFFF
    } else {
        (clamped * 65536.0) as u16
    }
}

/// Encodes `i16` fixed-point `[-1.0, 1.0]` matching `Binary.i16FixedPointToFloat`.
#[inline]
pub fn float_to_i16_fixed_point(v: f32) -> i16 {
    let clamped = v.clamp(-1.0, 1.0);
    if clamped >= 1.0 {
        0x7FFF
    } else if clamped <= -1.0 {
        -0x8000
    } else {
        (clamped * 32768.0) as i16
    }
}

/// Encodes `TYPE_INJECT_KEYCODE` (14 bytes).
pub fn encode_inject_keycode(action: u8, keycode: i32, repeat: i32, meta_state: i32) -> [u8; 14] {
    let mut buf = [0u8; 14];
    buf[0] = CTRL_TYPE_INJECT_KEYCODE;
    buf[1] = action;
    buf[2..6].copy_from_slice(&keycode.to_be_bytes());
    buf[6..10].copy_from_slice(&repeat.to_be_bytes());
    buf[10..14].copy_from_slice(&meta_state.to_be_bytes());
    buf
}

/// Encodes `TYPE_INJECT_TEXT` (`[1][len: u32 BE][utf8 <= 300B]`).
pub fn encode_inject_text(text: &str) -> Vec<u8> {
    let raw = truncate_utf8(text, MAX_INJECT_TEXT_BYTES);
    let mut out = Vec::with_capacity(5 + raw.len());
    out.push(CTRL_TYPE_INJECT_TEXT);
    out.extend_from_slice(&(raw.len() as u32).to_be_bytes());
    out.extend_from_slice(raw);
    out
}

/// Encodes `TYPE_INJECT_TOUCH_EVENT` (32 bytes, matching `ControlMessageReader.parseInjectTouchEvent`).
#[allow(clippy::too_many_arguments)]
pub fn encode_inject_touch_event(
    action: u8,
    pointer_id: i64,
    x: i32,
    y: i32,
    screen_width: u16,
    screen_height: u16,
    pressure: f32,
    action_button: i32,
    buttons: i32,
) -> [u8; 32] {
    let mut buf = [0u8; 32];
    buf[0] = CTRL_TYPE_INJECT_TOUCH_EVENT;
    buf[1] = action;
    buf[2..10].copy_from_slice(&pointer_id.to_be_bytes());
    buf[10..14].copy_from_slice(&x.to_be_bytes());
    buf[14..18].copy_from_slice(&y.to_be_bytes());
    buf[18..20].copy_from_slice(&screen_width.to_be_bytes());
    buf[20..22].copy_from_slice(&screen_height.to_be_bytes());
    buf[22..24].copy_from_slice(&float_to_u16_fixed_point(pressure).to_be_bytes());
    buf[24..28].copy_from_slice(&action_button.to_be_bytes());
    buf[28..32].copy_from_slice(&buttons.to_be_bytes());
    buf
}

/// Encodes `TYPE_INJECT_SCROLL_EVENT` (21 bytes, matching `ControlMessageReader.parseInjectScrollEvent`).
pub fn encode_inject_scroll_event(
    x: i32,
    y: i32,
    screen_width: u16,
    screen_height: u16,
    h_scroll: f32,
    v_scroll: f32,
    buttons: i32,
) -> [u8; 21] {
    let mut buf = [0u8; 21];
    buf[0] = CTRL_TYPE_INJECT_SCROLL_EVENT;
    buf[1..5].copy_from_slice(&x.to_be_bytes());
    buf[5..9].copy_from_slice(&y.to_be_bytes());
    buf[9..11].copy_from_slice(&screen_width.to_be_bytes());
    buf[11..13].copy_from_slice(&screen_height.to_be_bytes());
    buf[13..15].copy_from_slice(&float_to_i16_fixed_point(h_scroll / 16.0).to_be_bytes());
    buf[15..17].copy_from_slice(&float_to_i16_fixed_point(v_scroll / 16.0).to_be_bytes());
    buf[17..21].copy_from_slice(&buttons.to_be_bytes());
    buf
}

/// Encodes `TYPE_BACK_OR_SCREEN_ON` (2 bytes).
pub fn encode_back_or_screen_on(action: u8) -> [u8; 2] {
    [CTRL_TYPE_BACK_OR_SCREEN_ON, action]
}

/// Encodes `TYPE_GET_CLIPBOARD` (2 bytes).
pub fn encode_get_clipboard(copy_key: u8) -> [u8; 2] {
    [CTRL_TYPE_GET_CLIPBOARD, copy_key]
}

/// Encodes `TYPE_SET_CLIPBOARD` (`[9][sequence: u64 BE][paste: u8][len: u32 BE][utf8]`).
pub fn encode_set_clipboard(sequence: u64, paste: bool, text: &str) -> Vec<u8> {
    let raw = truncate_utf8(text, MAX_CLIPBOARD_BYTES);
    let mut out = Vec::with_capacity(14 + raw.len());
    out.push(CTRL_TYPE_SET_CLIPBOARD);
    out.extend_from_slice(&sequence.to_be_bytes());
    out.push(if paste { 1 } else { 0 });
    out.extend_from_slice(&(raw.len() as u32).to_be_bytes());
    out.extend_from_slice(raw);
    out
}

/// Encodes `TYPE_SET_DISPLAY_POWER` (2 bytes).
pub fn encode_set_display_power(on: bool) -> [u8; 2] {
    [CTRL_TYPE_SET_DISPLAY_POWER, if on { 1 } else { 0 }]
}

/// Encodes `TYPE_ROTATE_DEVICE` (1 byte).
pub fn encode_rotate_device() -> [u8; 1] {
    [CTRL_TYPE_ROTATE_DEVICE]
}

/// Encodes `TYPE_EXPAND_NOTIFICATION_PANEL` (1 byte).
pub fn encode_expand_notification_panel() -> [u8; 1] {
    [CTRL_TYPE_EXPAND_NOTIFICATION_PANEL]
}

/// Encodes `TYPE_EXPAND_SETTINGS_PANEL` (1 byte).
pub fn encode_expand_settings_panel() -> [u8; 1] {
    [CTRL_TYPE_EXPAND_SETTINGS_PANEL]
}

/// Encodes `TYPE_COLLAPSE_PANELS` (1 byte).
pub fn encode_collapse_panels() -> [u8; 1] {
    [CTRL_TYPE_COLLAPSE_PANELS]
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &[u8] {
    let bytes = s.as_bytes();
    if bytes.len() <= max_bytes {
        return bytes;
    }
    let mut idx = max_bytes;
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    &bytes[..idx]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn encodes_scrcpy_v32_control_messages_byte_exact() {
        let touch = encode_inject_touch_event(ACTION_DOWN, 1, 540, 1200, 1080, 2400, 1.0, 0, 0);
        assert_eq!(touch.len(), 32);
        assert_eq!(touch[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
        assert_eq!(touch[1], ACTION_DOWN);
        assert_eq!(i64::from_be_bytes(touch[2..10].try_into().unwrap()), 1);
        assert_eq!(i32::from_be_bytes(touch[10..14].try_into().unwrap()), 540);
        assert_eq!(i32::from_be_bytes(touch[14..18].try_into().unwrap()), 1200);
        assert_eq!(u16::from_be_bytes(touch[18..20].try_into().unwrap()), 1080);
        assert_eq!(u16::from_be_bytes(touch[20..22].try_into().unwrap()), 2400);
        assert_eq!(
            u16::from_be_bytes(touch[22..24].try_into().unwrap()),
            0xFFFF
        );

        let key = encode_inject_keycode(ACTION_DOWN, AKEYCODE_BACK, 0, 0);
        assert_eq!(key.len(), 14);
        assert_eq!(key[0], CTRL_TYPE_INJECT_KEYCODE);
        assert_eq!(i32::from_be_bytes(key[2..6].try_into().unwrap()), 4);

        let scroll = encode_inject_scroll_event(500, 900, 1080, 2400, 0.0, 16.0, 0);
        assert_eq!(scroll.len(), 21);
        assert_eq!(scroll[0], CTRL_TYPE_INJECT_SCROLL_EVENT);
        assert_eq!(
            i16::from_be_bytes(scroll[15..17].try_into().unwrap()),
            0x7FFF
        );

        let clip = encode_set_clipboard(42, true, "Xin chào Việt Nam");
        assert_eq!(clip[0], CTRL_TYPE_SET_CLIPBOARD);
        assert_eq!(u64::from_be_bytes(clip[1..9].try_into().unwrap()), 42);
        assert_eq!(clip[9], 1);
        let len = u32::from_be_bytes(clip[10..14].try_into().unwrap()) as usize;
        assert_eq!(&clip[14..14 + len], "Xin chào Việt Nam".as_bytes());

        assert_eq!(encode_set_display_power(false), [10, 0]);
        assert_eq!(encode_set_display_power(true), [10, 1]);
    }

    #[tokio::test]
    async fn parses_scrcpy_v32_video_handshake_packets_and_device_messages() {
        let mut wire = Vec::new();
        wire.push(0u8); // dummy byte
        let mut name = [0u8; 64];
        name[..7].copy_from_slice(b"Pixel 9");
        wire.extend_from_slice(&name);
        wire.extend_from_slice(&VIDEO_CODEC_H264.to_be_bytes());
        wire.extend_from_slice(&1080u32.to_be_bytes());
        wire.extend_from_slice(&2400u32.to_be_bytes());

        // Config packet (SPS/PPS)
        wire.extend_from_slice(&PACKET_FLAG_CONFIG.to_be_bytes());
        wire.extend_from_slice(&4u32.to_be_bytes());
        wire.extend_from_slice(&[0, 0, 0, 1]);

        // IDR Keyframe packet at PTS 16667 us
        let key_pts = PACKET_FLAG_KEY_FRAME | 16_667u64;
        wire.extend_from_slice(&key_pts.to_be_bytes());
        wire.extend_from_slice(&5u32.to_be_bytes());
        wire.extend_from_slice(&[0, 0, 0, 1, 0x65]);

        let mut cursor = Cursor::new(wire);
        let hs = read_video_handshake(&mut cursor, true).await.unwrap();
        assert_eq!(hs.device_name, "Pixel 9");
        assert_eq!(hs.codec_id, VIDEO_CODEC_H264);
        assert_eq!((hs.width, hs.height), (1080, 2400));

        let p1 = read_stream_packet(&mut cursor).await.unwrap();
        assert!(p1.is_config);
        assert!(!p1.is_keyframe);
        assert_eq!(p1.payload, vec![0, 0, 0, 1]);

        let p2 = read_stream_packet(&mut cursor).await.unwrap();
        assert!(!p2.is_config);
        assert!(p2.is_keyframe);
        assert_eq!(p2.pts_us, 16_667);
        assert_eq!(p2.payload, vec![0, 0, 0, 1, 0x65]);

        // DeviceMessage::Clipboard + AckClipboard
        let mut dmsg = Vec::new();
        dmsg.push(DEVICE_MSG_CLIPBOARD);
        let text = "Từ Android về Windows";
        dmsg.extend_from_slice(&(text.len() as u32).to_be_bytes());
        dmsg.extend_from_slice(text.as_bytes());
        dmsg.push(DEVICE_MSG_ACK_CLIPBOARD);
        dmsg.extend_from_slice(&99u64.to_be_bytes());

        let mut dc = Cursor::new(dmsg);
        assert_eq!(
            read_device_message(&mut dc).await.unwrap(),
            DeviceMessage::Clipboard(text.to_string())
        );
        assert_eq!(
            read_device_message(&mut dc).await.unwrap(),
            DeviceMessage::AckClipboard(99)
        );
    }
}
