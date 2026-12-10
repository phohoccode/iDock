/// Codec supported by Windows Media Foundation hardware/software decoder MFT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WmfCodec {
    H264,
    Hevc,
}

/// Decoded NV12 frame (Y plane `w * h` followed by interleaved UV plane `w * (h / 2)`).
#[derive(Debug, Clone)]
pub struct DecodedNv12Frame {
    pub width: u32,
    pub height: u32,
    pub nv12_data: Vec<u8>,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::{DecodedNv12Frame, WmfCodec};
    use idock_core::{IdockError, Result};
    use std::mem::ManuallyDrop;
    use tracing::{debug, info};
    use windows::core::GUID;
    use windows::Win32::Media::MediaFoundation::{
        IMFActivate, IMFMediaBuffer, IMFMediaType, IMFSample, IMFTransform, MFCreateMediaType,
        MFCreateMemoryBuffer, MFCreateSample, MFMediaType_Video, MFShutdown, MFStartup, MFTEnumEx,
        MFVideoFormat_H264, MFVideoFormat_HEVC, MFVideoFormat_NV12, MFT_CATEGORY_VIDEO_DECODER,
        MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_LOCALMFT,
        MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_FLUSH,
        MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_START_OF_STREAM,
        MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_INFO, MFT_REGISTER_TYPE_INFO,
        MF_E_NOTACCEPTING, MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE,
        MF_LOW_LATENCY, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_GEOMETRIC_APERTURE,
        MF_MT_MAJOR_TYPE, MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE, MF_TRANSFORM_ASYNC,
        MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };

    // Official Microsoft H.264 Video Decoder MFT CLSID: {62CE7E72-4C71-4D20-B15D-452831A87D9D}
    const CLSID_CMS_H264_DECODER_MFT: GUID = GUID::from_values(
        0x62CE7E72,
        0x4C71,
        0x4D20,
        [0xB1, 0x5D, 0x45, 0x28, 0x31, 0xA8, 0x7D, 0x9D],
    );

    unsafe fn create_decoder_mft(codec: WmfCodec) -> Result<IMFTransform> {
        let subtype = match codec {
            WmfCodec::H264 => MFVideoFormat_H264,
            WmfCodec::Hevc => MFVideoFormat_HEVC,
        };
        let in_info = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MFMediaType_Video,
            guidSubtype: subtype,
        };
        let out_info = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MFMediaType_Video,
            guidSubtype: MFVideoFormat_NV12,
        };

        // Try sync/local MFTs first (simplest synchronous ProcessInput/ProcessOutput), then hardware/async
        for flags in [
            MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER,
            MFT_ENUM_FLAG_HARDWARE
                | MFT_ENUM_FLAG_SYNCMFT
                | MFT_ENUM_FLAG_ASYNCMFT
                | MFT_ENUM_FLAG_LOCALMFT
                | MFT_ENUM_FLAG_SORTANDFILTER,
        ] {
            let mut activates_ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;

            if MFTEnumEx(
                MFT_CATEGORY_VIDEO_DECODER,
                flags,
                Some(&in_info),
                Some(&out_info),
                &mut activates_ptr,
                &mut count,
            )
            .is_ok()
                && count > 0
                && !activates_ptr.is_null()
            {
                let slice = std::slice::from_raw_parts(activates_ptr, count as usize);
                let mut created: Option<IMFTransform> = None;
                for act_opt in slice {
                    if let Some(act) = act_opt {
                        if let Ok(mft) = act.ActivateObject::<IMFTransform>() {
                            // Unlock async MFTs if required
                            if let Ok(attrs) = mft.GetAttributes() {
                                if attrs.GetUINT32(&MF_TRANSFORM_ASYNC).unwrap_or(0) != 0 {
                                    let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                                }
                            }
                            created = Some(mft);
                            break;
                        }
                    }
                }
                for act_opt in std::slice::from_raw_parts_mut(activates_ptr, count as usize) {
                    let _ = act_opt.take();
                }
                CoTaskMemFree(Some(activates_ptr as *const _));
                if let Some(mft) = created {
                    return Ok(mft);
                }
            }
        }

        if codec == WmfCodec::H264 {
            return CoCreateInstance(&CLSID_CMS_H264_DECODER_MFT, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| IdockError::Video(format!("CoCreateInstance(H264 MFT) failed: {e}")));
        }

        Err(IdockError::Video(format!(
            "No Windows Media Foundation decoder MFT found for {codec:?}"
        )))
    }

    /// Windows Media Foundation H.264 / HEVC Hardware-Accelerated Decoder (Low-Latency NV12 output).
    pub struct WmfVideoDecoder {
        codec: WmfCodec,
        mft: Option<IMFTransform>,
        coded_width: u32,
        coded_height: u32,
        stride: u32,
        crop_x: u32,
        crop_y: u32,
        width: u32,
        height: u32,
        com_initialized: bool,
        mf_started: bool,
    }

    // SAFETY: Driven sequentially on a single dedicated decode task.
    unsafe impl Send for WmfVideoDecoder {}

    impl WmfVideoDecoder {
        fn mft(&self) -> Result<&IMFTransform> {
            self.mft
                .as_ref()
                .ok_or_else(|| IdockError::Video("WMF MFT already dropped".into()))
        }

        pub fn new_codec(codec: WmfCodec, initial_width: u32, initial_height: u32) -> Result<Self> {
            unsafe {
                let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
                let com_initialized = hr.is_ok();

                MFStartup(MF_VERSION, 0)
                    .map_err(|e| IdockError::Video(format!("MFStartup failed: {e}")))?;

                let mft: IMFTransform = match create_decoder_mft(codec) {
                    Ok(m) => m,
                    Err(e) => {
                        let _ = MFShutdown();
                        if com_initialized {
                            CoUninitialize();
                        }
                        return Err(e);
                    }
                };

                if let Ok(attrs) = mft.GetAttributes() {
                    let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
                }

                let init_w = initial_width.max(16);
                let init_h = initial_height.max(16);
                let mut decoder = Self {
                    codec,
                    mft: Some(mft),
                    coded_width: init_w,
                    coded_height: init_h,
                    stride: init_w,
                    crop_x: 0,
                    crop_y: 0,
                    width: init_w,
                    height: init_h,
                    com_initialized,
                    mf_started: true,
                };
                decoder.configure_types(decoder.width, decoder.height)?;
                decoder
                    .mft()?
                    .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                    .map_err(|e| IdockError::Video(format!("MFT begin streaming: {e}")))?;
                decoder
                    .mft()?
                    .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
                    .map_err(|e| IdockError::Video(format!("MFT start stream: {e}")))?;

                debug!(
                    "Windows Media Foundation {:?} MFT initialized ({}x{}, NV12 low-latency)",
                    decoder.codec, decoder.width, decoder.height
                );
                Ok(decoder)
            }
        }

        pub fn new(initial_width: u32, initial_height: u32) -> Result<Self> {
            Self::new_codec(WmfCodec::H264, initial_width, initial_height)
        }

        fn configure_types(&mut self, width: u32, height: u32) -> Result<()> {
            unsafe {
                let subtype = match self.codec {
                    WmfCodec::H264 => MFVideoFormat_H264,
                    WmfCodec::Hevc => MFVideoFormat_HEVC,
                };
                let in_type: IMFMediaType = MFCreateMediaType()
                    .map_err(|e| IdockError::Video(format!("MFCreateMediaType(in): {e}")))?;
                in_type
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                    .map_err(|e| IdockError::Video(e.to_string()))?;
                in_type
                    .SetGUID(&MF_MT_SUBTYPE, &subtype)
                    .map_err(|e| IdockError::Video(e.to_string()))?;
                let packed_size = ((width as u64) << 32) | (height as u64);
                in_type
                    .SetUINT64(&MF_MT_FRAME_SIZE, packed_size)
                    .map_err(|e| IdockError::Video(e.to_string()))?;

                self.mft()?
                    .SetInputType(0, &in_type, 0)
                    .map_err(|e| IdockError::Video(format!("SetInputType({:?}): {e}", self.codec)))?;

                self.select_nv12_output_type()?;
                Ok(())
            }
        }

        fn update_output_geometry(&mut self, mt: &IMFMediaType) {
            unsafe {
                if let Ok(packed) = mt.GetUINT64(&MF_MT_FRAME_SIZE) {
                    let w = (packed >> 32) as u32;
                    let h = (packed & 0xFFFF_FFFF) as u32;
                    if w > 0 && h > 0 {
                        self.coded_width = w;
                        self.coded_height = h;
                    }
                }

                // Read actual NV12 row stride (signed i32 stored as u32)
                self.stride = mt
                    .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                    .ok()
                    .map(|raw| (raw as i32).unsigned_abs())
                    .filter(|&s| s >= self.coded_width)
                    .unwrap_or(self.coded_width);

                // Read H.264/HEVC visible crop rectangle (strips 16x16 macroblock padding green edges)
                let mut vis_x = 0u32;
                let mut vis_y = 0u32;
                let mut vis_w = self.coded_width;
                let mut vis_h = self.coded_height;

                let mut area_blob = [0u8; 16];
                let has_aperture = mt
                    .GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area_blob, None)
                    .is_ok()
                    || mt
                        .GetBlob(&MF_MT_GEOMETRIC_APERTURE, &mut area_blob, None)
                        .is_ok();
                if has_aperture {
                    let off_x = i16::from_le_bytes([area_blob[2], area_blob[3]]).max(0) as u32;
                    let off_y = i16::from_le_bytes([area_blob[6], area_blob[7]]).max(0) as u32;
                    let cx = i32::from_le_bytes([
                        area_blob[8],
                        area_blob[9],
                        area_blob[10],
                        area_blob[11],
                    ]);
                    let cy = i32::from_le_bytes([
                        area_blob[12],
                        area_blob[13],
                        area_blob[14],
                        area_blob[15],
                    ]);
                    if cx >= 16 && cy >= 16 {
                        let cw = (cx as u32).min(self.coded_width.saturating_sub(off_x));
                        let ch = (cy as u32).min(self.coded_height.saturating_sub(off_y));
                        // Align to even pixel bounds for NV12 4:2:0 chroma subsampling
                        vis_x = off_x & !1;
                        vis_y = off_y & !1;
                        vis_w = (cw & !1).max(2);
                        vis_h = (ch & !1).max(2);
                    }
                }

                self.crop_x = vis_x;
                self.crop_y = vis_y;
                self.width = vis_w;
                self.height = vis_h;

                info!(
                    "WMF {:?} NV12 geometry: coded {}x{} (stride {}) -> visible {}x{} @ ({},{})",
                    self.codec,
                    self.coded_width,
                    self.coded_height,
                    self.stride,
                    self.width,
                    self.height,
                    self.crop_x,
                    self.crop_y
                );
            }
        }

        fn select_nv12_output_type(&mut self) -> Result<()> {
            unsafe {
                let mft = self.mft()?.clone();
                let mut idx = 0u32;
                loop {
                    match mft.GetOutputAvailableType(0, idx) {
                        Ok(out_type) => {
                            if let Ok(subtype) = out_type.GetGUID(&MF_MT_SUBTYPE) {
                                if subtype == MFVideoFormat_NV12 {
                                    self.update_output_geometry(&out_type);
                                    mft.SetOutputType(0, &out_type, 0).map_err(|e| {
                                        IdockError::Video(format!("SetOutputType(NV12): {e}"))
                                    })?;
                                    if let Ok(cur_type) = mft.GetOutputCurrentType(0) {
                                        self.update_output_geometry(&cur_type);
                                    }
                                    return Ok(());
                                }
                            }
                            idx += 1;
                        }
                        Err(_) => {
                            return Err(IdockError::Video(format!(
                                "Media Foundation {:?} MFT did not expose NV12 output type",
                                self.codec
                            )));
                        }
                    }
                }
            }
        }

        pub fn decode_annex_b(
            &mut self,
            annex_b: &[u8],
            pts_100ns: i64,
        ) -> Result<Option<DecodedNv12Frame>> {
            if annex_b.is_empty() {
                return Ok(None);
            }
            unsafe {
                let buf: IMFMediaBuffer = MFCreateMemoryBuffer(annex_b.len() as u32)
                    .map_err(|e| IdockError::Video(format!("MFCreateMemoryBuffer: {e}")))?;
                let mut ptr = std::ptr::null_mut();
                buf.Lock(&mut ptr, None, None)
                    .map_err(|e| IdockError::Video(format!("buffer Lock: {e}")))?;
                std::ptr::copy_nonoverlapping(annex_b.as_ptr(), ptr, annex_b.len());
                buf.Unlock()
                    .map_err(|e| IdockError::Video(format!("buffer Unlock: {e}")))?;
                buf.SetCurrentLength(annex_b.len() as u32)
                    .map_err(|e| IdockError::Video(format!("SetCurrentLength: {e}")))?;

                let sample: IMFSample = MFCreateSample()
                    .map_err(|e| IdockError::Video(format!("MFCreateSample: {e}")))?;
                sample
                    .AddBuffer(&buf)
                    .map_err(|e| IdockError::Video(format!("AddBuffer: {e}")))?;
                let _ = sample.SetSampleTime(pts_100ns);

                // If MFT output buffer is full (MF_E_NOTACCEPTING), drain all pending outputs first
                let mut latest: Option<DecodedNv12Frame> = None;
                match self.mft()?.ProcessInput(0, &sample, 0) {
                    Ok(()) => {}
                    Err(e) if e.code() == MF_E_NOTACCEPTING => {
                        while let Some(frame) = self.drain_one_output()? {
                            latest = Some(frame);
                        }
                        self.mft()?
                            .ProcessInput(0, &sample, 0)
                            .map_err(|e2| IdockError::Video(format!("MFT ProcessInput retry: {e2}")))?;
                    }
                    Err(e) => {
                        return Err(IdockError::Video(format!("MFT ProcessInput: {e}")));
                    }
                }

                // Drain all available output frames so the MFT queue never backs up
                while let Some(frame) = self.drain_one_output()? {
                    latest = Some(frame);
                }
                Ok(latest)
            }
        }

        unsafe fn drain_one_output(&mut self) -> Result<Option<DecodedNv12Frame>> {
            let mft = self.mft()?.clone();
            let stream_info: MFT_OUTPUT_STREAM_INFO = mft
                .GetOutputStreamInfo(0)
                .map_err(|e| IdockError::Video(format!("GetOutputStreamInfo: {e}")))?;

            let mft_provides_samples = (stream_info.dwFlags & 0x0000_0100) != 0
                || (stream_info.dwFlags & 0x0000_0200) != 0;

            let initial_sample = if mft_provides_samples {
                None
            } else {
                let min_bytes = stream_info
                    .cbSize
                    .max(self.stride.max(self.coded_width) * self.coded_height * 3 / 2);
                let out_buf: IMFMediaBuffer = MFCreateMemoryBuffer(min_bytes)
                    .map_err(|e| IdockError::Video(format!("out MFCreateMemoryBuffer: {e}")))?;
                let out_sample: IMFSample = MFCreateSample()
                    .map_err(|e| IdockError::Video(format!("out MFCreateSample: {e}")))?;
                out_sample
                    .AddBuffer(&out_buf)
                    .map_err(|e| IdockError::Video(format!("out AddBuffer: {e}")))?;
                Some(out_sample)
            };

            let mut out_data = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: 0,
                pSample: ManuallyDrop::new(initial_sample),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut status = 0u32;

            match mft.ProcessOutput(0, &mut out_data, &mut status) {
                Ok(()) => {
                    let sample_opt = ManuallyDrop::take(&mut out_data[0].pSample);
                    let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                    if let Some(sample) = sample_opt {
                        let contig: IMFMediaBuffer = sample
                            .ConvertToContiguousBuffer()
                            .map_err(|e| IdockError::Video(format!("ConvertToContiguousBuffer: {e}")))?;
                        let mut ptr = std::ptr::null_mut();
                        let mut cur_len = 0u32;
                        contig
                            .Lock(&mut ptr, None, Some(&mut cur_len))
                            .map_err(|e| IdockError::Video(format!("out Lock: {e}")))?;
                        let raw_slice = std::slice::from_raw_parts(ptr, cur_len as usize);
                        let bytes = super::crop_nv12_planes(
                            raw_slice,
                            self.coded_width,
                            self.coded_height,
                            self.stride,
                            self.crop_x,
                            self.crop_y,
                            self.width,
                            self.height,
                        );
                        let _ = contig.Unlock();
                        return Ok(Some(DecodedNv12Frame {
                            width: self.width,
                            height: self.height,
                            nv12_data: bytes,
                        }));
                    }
                    Ok(None)
                }
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                    let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                    self.select_nv12_output_type()?;
                    self.drain_one_output()
                }
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => {
                    let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                    let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                    Ok(None)
                }
                Err(e) => {
                    let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                    let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                    Err(IdockError::Video(format!("MFT ProcessOutput: {e}")))
                }
            }
        }

        pub fn flush(&mut self) {
            unsafe {
                if let Some(mft) = &self.mft {
                    let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
                }
            }
        }

        pub fn dimensions(&self) -> (u32, u32) {
            (self.width, self.height)
        }
    }

    impl Drop for WmfVideoDecoder {
        fn drop(&mut self) {
            drop(self.mft.take());
            unsafe {
                if self.mf_started {
                    let _ = MFShutdown();
                }
                if self.com_initialized {
                    CoUninitialize();
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::{DecodedNv12Frame, WmfCodec};
    use idock_core::{IdockError, Result};

    pub struct WmfVideoDecoder;

    impl WmfVideoDecoder {
        pub fn new_codec(_codec: WmfCodec, _w: u32, _h: u32) -> Result<Self> {
            Err(IdockError::Video(
                "Windows Media Foundation decoder is only available on Windows".into(),
            ))
        }

        pub fn new(_w: u32, _h: u32) -> Result<Self> {
            Self::new_codec(WmfCodec::H264, _w, _h)
        }

        pub fn decode_annex_b(
            &mut self,
            _annex_b: &[u8],
            _pts_100ns: i64,
        ) -> Result<Option<DecodedNv12Frame>> {
            Ok(None)
        }

        pub fn flush(&mut self) {}

        pub fn dimensions(&self) -> (u32, u32) {
            (0, 0)
        }
    }
}

pub use imp::WmfVideoDecoder;
pub type WmfH264Decoder = WmfVideoDecoder;

/// Extracts a tightly-packed visible NV12 buffer (`vis_w * vis_h * 3 / 2`) from a coded/strided
/// Windows Media Foundation NV12 surface, stripping 16×16 macroblock padding edges (which otherwise
/// appear as dark green right/bottom stripes when Y=0, U=0, V=0).
pub(crate) fn crop_nv12_planes(
    src: &[u8],
    coded_w: u32,
    coded_h: u32,
    stride: u32,
    crop_x: u32,
    crop_y: u32,
    vis_w: u32,
    vis_h: u32,
) -> Vec<u8> {
    let cw = coded_w as usize;
    let ch = coded_h as usize;
    let vw = vis_w as usize;
    let vh = vis_h as usize;
    let cx = crop_x as usize;
    let cy = crop_y as usize;

    // Pick actual stride that fits within the contiguous MFT output buffer
    let st = if (stride as usize) >= cw && (stride as usize) * ch * 3 / 2 <= src.len() {
        stride as usize
    } else if cw * ch * 3 / 2 <= src.len() {
        cw
    } else {
        return src.to_vec();
    };

    // Fast path: no crop and tight stride
    if cx == 0 && cy == 0 && vw == cw && vh == ch && st == cw {
        let need = vw * vh * 3 / 2;
        return src[..need.min(src.len())].to_vec();
    }

    let y_plane_size = st * ch;
    let uv_rows = vh / 2;
    let mut out = vec![0u8; vw * vh + vw * uv_rows];

    // Copy visible Y rows
    for row in 0..vh {
        let src_off = (cy + row) * st + cx;
        let dst_off = row * vw;
        if src_off + vw <= y_plane_size && y_plane_size <= src.len() {
            out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
        }
    }

    // Copy visible interleaved UV rows (4:2:0 -> half vertical resolution, same byte width)
    let out_uv_base = vw * vh;
    let uv_cy = cy / 2;
    for row in 0..uv_rows {
        let src_off = y_plane_size + (uv_cy + row) * st + cx;
        let dst_off = out_uv_base + row * vw;
        if src_off + vw <= src.len() {
            out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
        }
    }

    out
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn crops_padded_nv12_macroblock_stripes_cleanly() {
        // Coded 16x16 with green zero-padding in columns 12..16 and rows 12..16 -> visible 12x12
        let (cw, ch, vw, vh) = (16usize, 16usize, 12usize, 12usize);
        let mut src = vec![0u8; cw * ch * 3 / 2];
        // Fill visible Y=200, UV=128; leave padded region as 0 (which would render green)
        for y in 0..vh {
            for x in 0..vw {
                src[y * cw + x] = 200;
            }
        }
        let uv_base = cw * ch;
        for y in 0..(vh / 2) {
            for x in 0..vw {
                src[uv_base + y * cw + x] = 128;
            }
        }
        let cropped = crop_nv12_planes(&src, 16, 16, 16, 0, 0, 12, 12);
        assert_eq!(cropped.len(), vw * vh * 3 / 2);
        assert!(cropped[..vw * vh].iter().all(|&b| b == 200));
        assert!(cropped[vw * vh..].iter().all(|&b| b == 128));
    }

    #[test]
    fn initializes_real_windows_media_foundation_h264_mft() {
        let mut decoder = WmfVideoDecoder::new_codec(WmfCodec::H264, 1280, 720)
            .expect("WMF H.264 MFT should initialize on Windows");
        let (w, h) = decoder.dimensions();
        assert!(w >= 16 && h >= 16);
        decoder.flush();
    }

    #[test]
    fn initializes_real_windows_media_foundation_hevc_mft() {
        let mut decoder = WmfVideoDecoder::new_codec(WmfCodec::Hevc, 1179, 2556)
            .expect("WMF HEVC MFT should initialize when Microsoft HEVC Extension is installed");
        let (w, h) = decoder.dimensions();
        assert!(w >= 16 && h >= 16);
        decoder.flush();
    }
}
