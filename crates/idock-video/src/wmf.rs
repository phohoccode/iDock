use crate::decoder::{CandidateAttempt, DecoderError};
use crate::native_test_schema::AccelerationEvidence;
use idock_core::{FrameBufferPool, PooledBytes};
use serde::{Deserialize, Serialize};

/// Maximum Annex-B access unit size accepted by `WmfVideoDecoder` (16 MiB guard against OOM / u32 truncation).
pub const MAX_ANNEX_B_INPUT_BYTES: usize = 16 * 1024 * 1024;
/// Maximum consecutive `MF_E_TRANSFORM_STREAM_CHANGE` events allowed in a single output drain (F26).
const MAX_STREAM_CHANGES: u32 = 4;

/// Structured probe status for a Windows Media Foundation codec MFT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WmfCodecProbeStatus {
    UnsupportedPlatform,
    PlatformUnavailable {
        stage: crate::native_test_schema::NativeTestStage,
        reason_code: String,
        hresult: Option<String>,
        detail: String,
    },
    Absent {
        candidate_count: u32,
    },
    CandidatesFound {
        candidate_count: u32,
        sync_count: u32,
        hardware_or_async_count: u32,
    },
    Unknown {
        stage: crate::native_test_schema::NativeTestStage,
        reason_code: String,
        hresult: Option<String>,
        detail: String,
    },
}

/// Codec supported by Windows Media Foundation hardware/software decoder MFT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WmfCodec {
    H264,
    Hevc,
}

impl WmfCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            WmfCodec::H264 => "h264",
            WmfCodec::Hevc => "hevc",
        }
    }
}

/// Honest transfer pipeline classification (T06 / P03 / A03 / A04).
/// Reduced-copy is NEVER mislabeled as Zero-Copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipelineTransferMode {
    /// WMF hardware DXVA D3D11 decode into GPU surface + cached staging readback into recycled buffer pool.
    HardwareDecodeReducedCopy,
    /// WMF synchronous decode with reusable input/output buffers and recycled frame buffer pool.
    SoftwareDecodeReducedCopy,
    /// Legacy unpooled CPU copy baseline.
    #[default]
    CpuCopy,
}

impl PipelineTransferMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HardwareDecodeReducedCopy => "hardware_decode_reduced_copy",
            Self::SoftwareDecodeReducedCopy => "software_decode_reduced_copy",
            Self::CpuCopy => "cpu_copy",
        }
    }
}

/// Decoder construction options (enables paired A/B benchmarking in P03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WmfDecoderOptions {
    pub enable_d3d11_dxva: bool,
    pub enable_buffer_pool: bool,
}

impl Default for WmfDecoderOptions {
    fn default() -> Self {
        Self {
            enable_d3d11_dxva: true,
            enable_buffer_pool: true,
        }
    }
}

/// Initialization evidence returned by `WmfVideoDecoder::new_codec_detailed`.
#[derive(Debug, Clone)]
pub struct DecoderInitInfo {
    pub candidate_count: u32,
    pub sync_candidates: u32,
    pub async_or_hw_candidates: u32,
    pub selected_index: u32,
    pub selected_is_async: bool,
    pub dxva_manager_bound: bool,
    pub adapter_name: Option<String>,
    pub acceleration: AccelerationEvidence,
    pub transfer_mode: PipelineTransferMode,
    pub attempts: Vec<CandidateAttempt>,
}

/// Decoded NV12 frame (Y plane `w * h` followed by interleaved UV plane `w * (h / 2)`).
#[derive(Debug, Clone)]
pub struct DecodedNv12Frame {
    pub width: u32,
    pub height: u32,
    pub nv12_data: PooledBytes,
    /// True iff this frame was read directly from a hardware D3D11 `IMFDXGIBuffer` GPU surface.
    pub from_gpu_surface: bool,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::{
        DecodedNv12Frame, DecoderInitInfo, PipelineTransferMode, WmfCodec, WmfDecoderOptions,
        MAX_ANNEX_B_INPUT_BYTES, MAX_STREAM_CHANGES,
    };
    use crate::d3d11_dxva::D3d11DxvaContext;
    use crate::decoder::{CandidateAttempt, DecoderError, DecoderStage};
    use crate::native_test_schema::AccelerationEvidence;
    use crate::wmf_platform::WmfPlatform;
    use idock_core::{FrameBufferPool, IdockError, PooledBytes, Result};
    use std::mem::ManuallyDrop;
    use tracing::{debug, info, warn};
    use windows::core::{Interface, GUID};
    use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
    use windows::Win32::Media::MediaFoundation::{
        IMFActivate, IMFDXGIBuffer, IMFMediaBuffer, IMFMediaType, IMFSample, IMFTransform,
        MFMediaType_Video, MFVideoFormat_H264, MFVideoFormat_HEVC, MFVideoFormat_NV12,
        MFT_CATEGORY_VIDEO_DECODER, MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE,
        MFT_ENUM_FLAG_LOCALMFT, MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT,
        MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
        MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER, MFT_OUTPUT_DATA_BUFFER,
        MFT_OUTPUT_STREAM_INFO, MFT_REGISTER_TYPE_INFO, MF_E_NOTACCEPTING,
        MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE, MF_LOW_LATENCY,
        MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_GEOMETRIC_APERTURE, MF_MT_MAJOR_TYPE,
        MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE, MF_SA_D3D11_AWARE, MF_TRANSFORM_ASYNC,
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

    fn hr_hex(e: &windows::core::Error) -> String {
        format!("0x{:08X}", e.code().0 as u32)
    }

    /// RAII guard for COM + Media Foundation lifetime on the owning thread (F26).
    struct ComMfSession {
        platform: &'static WmfPlatform,
        com_initialized: bool,
        mf_started: bool,
    }

    impl ComMfSession {
        fn start(platform: &'static WmfPlatform) -> std::result::Result<Self, DecoderError> {
            unsafe {
                let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
                let com_initialized = hr.is_ok();
                if let Err(e) = platform.mf_startup(MF_VERSION, 0) {
                    if com_initialized {
                        CoUninitialize();
                    }
                    return Err(DecoderError::PlatformUnavailable(e));
                }
                Ok(Self {
                    platform,
                    com_initialized,
                    mf_started: true,
                })
            }
        }
    }

    impl Drop for ComMfSession {
        fn drop(&mut self) {
            unsafe {
                if self.mf_started {
                    let _ = self.platform.mf_shutdown();
                }
                if self.com_initialized {
                    CoUninitialize();
                }
            }
        }
    }

    /// RAII guard for the COM `IMFActivate` array allocated by `MFTEnumEx` (F26).
    struct MftActivateArray {
        ptr: *mut Option<IMFActivate>,
        count: u32,
    }

    impl MftActivateArray {
        unsafe fn enumerate(
            platform: &'static WmfPlatform,
            flags: windows::Win32::Media::MediaFoundation::MFT_ENUM_FLAG,
            in_info: &MFT_REGISTER_TYPE_INFO,
            out_info: &MFT_REGISTER_TYPE_INFO,
        ) -> windows::core::Result<Self> {
            let mut ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;
            platform.mft_enum_ex(
                MFT_CATEGORY_VIDEO_DECODER,
                flags,
                Some(in_info),
                Some(out_info),
                &mut ptr,
                &mut count,
            )?;
            Ok(Self { ptr, count })
        }

        fn as_slice(&self) -> &[Option<IMFActivate>] {
            if self.ptr.is_null() || self.count == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(self.ptr, self.count as usize) }
            }
        }
    }

    impl Drop for MftActivateArray {
        fn drop(&mut self) {
            if !self.ptr.is_null() {
                unsafe {
                    for slot in std::slice::from_raw_parts_mut(self.ptr, self.count as usize) {
                        let _ = slot.take();
                    }
                    CoTaskMemFree(Some(self.ptr as *const _));
                }
                self.ptr = std::ptr::null_mut();
                self.count = 0;
            }
        }
    }

    /// RAII guard for `IMFMediaBuffer::Lock` / `Unlock` (F26).
    struct MediaBufferLock<'a> {
        buffer: &'a IMFMediaBuffer,
        ptr: *mut u8,
        cur_len: usize,
    }

    impl<'a> MediaBufferLock<'a> {
        unsafe fn lock_mut(
            buffer: &'a IMFMediaBuffer,
            max_needed: usize,
        ) -> std::result::Result<Self, DecoderError> {
            let mut ptr = std::ptr::null_mut();
            let mut max_len = 0u32;
            buffer
                .Lock(&mut ptr, Some(&mut max_len), None)
                .map_err(|e| DecoderError::DecodeFailed {
                    stage: DecoderStage::Decode,
                    hresult: Some(hr_hex(&e)),
                    detail: format!("IMFMediaBuffer::Lock failed: {e}"),
                })?;
            if ptr.is_null() || (max_len as usize) < max_needed {
                let _ = buffer.Unlock();
                return Err(DecoderError::DecodeFailed {
                    stage: DecoderStage::Decode,
                    hresult: None,
                    detail: format!(
                        "Locked input buffer too small: max_len={max_len}, needed={max_needed}"
                    ),
                });
            }
            Ok(Self {
                buffer,
                ptr,
                cur_len: max_len as usize,
            })
        }

        unsafe fn lock_read(buffer: &'a IMFMediaBuffer) -> std::result::Result<Self, DecoderError> {
            let mut ptr = std::ptr::null_mut();
            let mut cur_len = 0u32;
            buffer
                .Lock(&mut ptr, None, Some(&mut cur_len))
                .map_err(|e| DecoderError::DecodeFailed {
                    stage: DecoderStage::Decode,
                    hresult: Some(hr_hex(&e)),
                    detail: format!("output IMFMediaBuffer::Lock failed: {e}"),
                })?;
            if ptr.is_null() {
                let _ = buffer.Unlock();
                return Err(DecoderError::DecodeFailed {
                    stage: DecoderStage::Decode,
                    hresult: None,
                    detail: "output IMFMediaBuffer::Lock returned null pointer".to_string(),
                });
            }
            Ok(Self {
                buffer,
                ptr,
                cur_len: cur_len as usize,
            })
        }

        fn as_slice(&self) -> &[u8] {
            unsafe { std::slice::from_raw_parts(self.ptr, self.cur_len) }
        }

        fn as_mut_ptr(&mut self) -> *mut u8 {
            self.ptr
        }
    }

    impl Drop for MediaBufferLock<'_> {
        fn drop(&mut self) {
            unsafe {
                let _ = self.buffer.Unlock();
            }
        }
    }

    /// Windows Media Foundation H.264 / HEVC Decoder (Low-Latency NV12 output).
    ///
    /// Note: Field order is significant in Rust Drop order — `mft`, reusable samples, and `dxva`
    /// MUST be declared before `_session` so COM transforms and D3D11 resources are released
    /// BEFORE `MFShutdown()` and `CoUninitialize()`.
    pub struct WmfVideoDecoder {
        platform: &'static WmfPlatform,
        codec: WmfCodec,
        mft: Option<IMFTransform>,
        reusable_in_buf: Option<(IMFMediaBuffer, usize)>,
        reusable_in_sample: Option<IMFSample>,
        dxva: Option<D3d11DxvaContext>,
        dxva_bound: bool,
        verified_gpu_surface: bool,
        enable_buffer_pool: bool,
        frame_pool: FrameBufferPool,
        coded_width: u32,
        coded_height: u32,
        stride: u32,
        crop_x: u32,
        crop_y: u32,
        width: u32,
        height: u32,
        _session: ComMfSession,
    }

    // SAFETY: Driven sequentially on a single dedicated decode OS thread (`spawn_blocking` / worker thread).
    unsafe impl Send for WmfVideoDecoder {}

    impl WmfVideoDecoder {
        fn mft(&self) -> std::result::Result<&IMFTransform, DecoderError> {
            self.mft.as_ref().ok_or_else(|| DecoderError::DecodeFailed {
                stage: DecoderStage::Decode,
                hresult: None,
                detail: "WMF MFT already dropped".into(),
            })
        }

        /// Typed factory returning both the initialized decoder and full candidate provenance (T05 / T06 / F02).
        pub fn new_codec_detailed(
            codec: WmfCodec,
            initial_width: u32,
            initial_height: u32,
        ) -> std::result::Result<(Self, DecoderInitInfo), DecoderError> {
            Self::new_codec_with_options(
                codec,
                initial_width,
                initial_height,
                WmfDecoderOptions::default(),
            )
        }

        /// Explicit options factory enabling paired A/B P03 benchmarking (CPU baseline vs D3D11 DXVA Reduced-Copy).
        pub fn new_codec_with_options(
            codec: WmfCodec,
            initial_width: u32,
            initial_height: u32,
            options: WmfDecoderOptions,
        ) -> std::result::Result<(Self, DecoderInitInfo), DecoderError> {
            let platform = WmfPlatform::try_load().map_err(DecoderError::PlatformUnavailable)?;
            let session = ComMfSession::start(platform)?;
            let mut dxva = if options.enable_d3d11_dxva {
                D3d11DxvaContext::try_create(platform)
            } else {
                None
            };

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

            let init_w = initial_width.max(16);
            let init_h = initial_height.max(16);

            let sync_arr = unsafe {
                MftActivateArray::enumerate(
                    platform,
                    MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                    &in_info,
                    &out_info,
                )
            }
            .map_err(|e| DecoderError::EnumFailed {
                codec,
                hresult: Some(hr_hex(&e)),
                detail: format!("sync MFTEnumEx failed: {e}"),
            })?;

            let all_arr = unsafe {
                MftActivateArray::enumerate(
                    platform,
                    MFT_ENUM_FLAG_HARDWARE
                        | MFT_ENUM_FLAG_SYNCMFT
                        | MFT_ENUM_FLAG_ASYNCMFT
                        | MFT_ENUM_FLAG_LOCALMFT
                        | MFT_ENUM_FLAG_SORTANDFILTER,
                    &in_info,
                    &out_info,
                )
            }
            .map_err(|e| DecoderError::EnumFailed {
                codec,
                hresult: Some(hr_hex(&e)),
                detail: format!("full MFTEnumEx failed: {e}"),
            })?;

            let sync_count = sync_arr.count;
            let total_candidates = all_arr.count.max(sync_count);
            let async_or_hw_count = all_arr.count.saturating_sub(sync_count);

            let mut attempts: Vec<CandidateAttempt> = Vec::new();
            let mut global_idx: u32 = 0;
            let mut saw_async_only = false;

            // Helper closure to test activating, configuring, and starting a candidate MFT.
            let try_activate_and_configure = |mft: IMFTransform,
                                              idx: u32,
                                              is_async: bool,
                                              dxva_opt: Option<&D3d11DxvaContext>|
             -> std::result::Result<
                (IMFTransform, (u32, u32, u32, u32, u32, u32, u32), bool),
                CandidateAttempt,
            > {
                unsafe {
                    let mut d3d11_aware = false;
                    if let Ok(attrs) = mft.GetAttributes() {
                        if is_async {
                            let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                        }
                        let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
                        d3d11_aware = attrs.GetUINT32(&MF_SA_D3D11_AWARE).unwrap_or(0) != 0;
                    }

                    // Bind D3D11 DXGI Device Manager BEFORE media type configuration when MFT is D3D11-aware (T06 / P03)
                    let mut dxva_bound = false;
                    if d3d11_aware {
                        if let Some(dx) = dxva_opt {
                            match mft.ProcessMessage(
                                MFT_MESSAGE_SET_D3D_MANAGER,
                                dx.manager_unknown_ptr(),
                            ) {
                                Ok(()) => {
                                    dxva_bound = true;
                                    debug!(
                                        "Bound IMFDXGIDeviceManager to {:?} MFT #{} on '{}'",
                                        codec,
                                        idx,
                                        dx.adapter_name()
                                    );
                                }
                                Err(e) => {
                                    debug!(
                                        "MFT #{} declined MFT_MESSAGE_SET_D3D_MANAGER ({e}); falling back to CPU WMF path",
                                        idx
                                    );
                                }
                            }
                        }
                    }

                    // Configure input type
                    let in_type = match platform.mf_create_media_type() {
                        Ok(t) => t,
                        Err(e) => {
                            return Err(CandidateAttempt {
                                index: idx,
                                is_async,
                                stage: DecoderStage::ConfigureInput,
                                hresult: Some(hr_hex(&e)),
                                detail: format!("MFCreateMediaType(in): {e}"),
                            });
                        }
                    };
                    let packed_size = ((init_w as u64) << 32) | (init_h as u64);
                    if let Err(e) = in_type
                        .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                        .and_then(|_| in_type.SetGUID(&MF_MT_SUBTYPE, &subtype))
                        .and_then(|_| in_type.SetUINT64(&MF_MT_FRAME_SIZE, packed_size))
                        .and_then(|_| mft.SetInputType(0, &in_type, 0))
                    {
                        return Err(CandidateAttempt {
                            index: idx,
                            is_async,
                            stage: DecoderStage::ConfigureInput,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("SetInputType({codec:?}): {e}"),
                        });
                    }

                    // Configure NV12 output type
                    let geom =
                        match Self::configure_nv12_output_for_mft(codec, &mft, init_w, init_h) {
                            Ok(g) => g,
                            Err((hr, detail)) => {
                                return Err(CandidateAttempt {
                                    index: idx,
                                    is_async,
                                    stage: DecoderStage::ConfigureOutput,
                                    hresult: hr,
                                    detail,
                                });
                            }
                        };

                    // Notify streaming start
                    if let Err(e) = mft
                        .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                        .and_then(|_| mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0))
                    {
                        return Err(CandidateAttempt {
                            index: idx,
                            is_async,
                            stage: DecoderStage::StartStreaming,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("ProcessMessage(START_STREAM): {e}"),
                        });
                    }

                    Ok((mft, geom, dxva_bound))
                }
            };

            // Pass 1: Sync/local MFTs first (ADR-01 primary synchronous path)
            // Pass 2: Full list (including hardware/async if sync pass had no usable candidate)
            for (pass_idx, arr) in [&sync_arr, &all_arr].into_iter().enumerate() {
                // Skip pass 2 if pass 1 already tried the exact same count and no extra candidates exist
                if pass_idx == 1 && all_arr.count == sync_arr.count && sync_arr.count > 0 {
                    break;
                }
                for act_opt in arr.as_slice() {
                    let Some(act) = act_opt else { continue };
                    let idx = global_idx;
                    global_idx += 1;

                    let mft = match unsafe { act.ActivateObject::<IMFTransform>() } {
                        Ok(m) => m,
                        Err(e) => {
                            attempts.push(CandidateAttempt {
                                index: idx,
                                is_async: pass_idx == 1,
                                stage: DecoderStage::Activate,
                                hresult: Some(hr_hex(&e)),
                                detail: format!("IMFActivate::ActivateObject failed: {e}"),
                            });
                            continue;
                        }
                    };

                    let is_async = unsafe {
                        mft.GetAttributes()
                            .ok()
                            .and_then(|a| a.GetUINT32(&MF_TRANSFORM_ASYNC).ok())
                            .unwrap_or(0)
                            != 0
                    };
                    if is_async {
                        saw_async_only = true;
                    }

                    match try_activate_and_configure(mft, idx, is_async, dxva.as_ref()) {
                        Ok((ready_mft, geom, dxva_bound)) => {
                            let (coded_w, coded_h, stride, crop_x, crop_y, vis_w, vis_h) = geom;
                            let adapter_name = if dxva_bound {
                                dxva.as_ref().map(|d| d.adapter_name().to_string())
                            } else {
                                dxva = None;
                                None
                            };
                            let transfer_mode = if dxva_bound {
                                PipelineTransferMode::HardwareDecodeReducedCopy
                            } else if options.enable_buffer_pool {
                                PipelineTransferMode::SoftwareDecodeReducedCopy
                            } else {
                                PipelineTransferMode::CpuCopy
                            };
                            debug!(
                                "Windows Media Foundation {:?} MFT initialized (candidate #{}, async={}, dxva={}, mode={:?}, {}x{}, NV12 low-latency)",
                                codec, idx, is_async, dxva_bound, transfer_mode, vis_w, vis_h
                            );
                            let info = DecoderInitInfo {
                                candidate_count: total_candidates.max(1),
                                sync_candidates: sync_count,
                                async_or_hw_candidates: async_or_hw_count,
                                selected_index: idx,
                                selected_is_async: is_async,
                                dxva_manager_bound: dxva_bound,
                                adapter_name,
                                // Hardware acceleration is promoted to Verified Hardware once a frame
                                // arrives on an IMFDXGIBuffer GPU surface (or stays Unknown until proven).
                                acceleration: AccelerationEvidence::Unknown,
                                transfer_mode,
                                attempts,
                            };
                            let decoder = Self {
                                platform,
                                codec,
                                mft: Some(ready_mft),
                                reusable_in_buf: None,
                                reusable_in_sample: None,
                                dxva,
                                dxva_bound,
                                verified_gpu_surface: false,
                                enable_buffer_pool: options.enable_buffer_pool,
                                frame_pool: FrameBufferPool::default(),
                                coded_width: coded_w,
                                coded_height: coded_h,
                                stride,
                                crop_x,
                                crop_y,
                                width: vis_w,
                                height: vis_h,
                                _session: session,
                            };
                            return Ok((decoder, info));
                        }
                        Err(attempt) => attempts.push(attempt),
                    }
                }
            }

            // Explicit fallback for built-in Microsoft H.264 MFT CLSID if enumeration returned nothing usable
            if codec == WmfCodec::H264 {
                let idx = global_idx;
                match unsafe {
                    CoCreateInstance::<_, IMFTransform>(
                        &CLSID_CMS_H264_DECODER_MFT,
                        None,
                        CLSCTX_INPROC_SERVER,
                    )
                } {
                    Ok(mft) => match try_activate_and_configure(mft, idx, false, dxva.as_ref()) {
                        Ok((ready_mft, geom, dxva_bound)) => {
                            let (coded_w, coded_h, stride, crop_x, crop_y, vis_w, vis_h) = geom;
                            let adapter_name = if dxva_bound {
                                dxva.as_ref().map(|d| d.adapter_name().to_string())
                            } else {
                                dxva = None;
                                None
                            };
                            let transfer_mode = if dxva_bound {
                                PipelineTransferMode::HardwareDecodeReducedCopy
                            } else if options.enable_buffer_pool {
                                PipelineTransferMode::SoftwareDecodeReducedCopy
                            } else {
                                PipelineTransferMode::CpuCopy
                            };
                            let info = DecoderInitInfo {
                                candidate_count: total_candidates.max(1),
                                sync_candidates: sync_count.max(1),
                                async_or_hw_candidates: async_or_hw_count,
                                selected_index: idx,
                                selected_is_async: false,
                                dxva_manager_bound: dxva_bound,
                                adapter_name,
                                acceleration: AccelerationEvidence::Unknown,
                                transfer_mode,
                                attempts,
                            };
                            let decoder = Self {
                                platform,
                                codec,
                                mft: Some(ready_mft),
                                reusable_in_buf: None,
                                reusable_in_sample: None,
                                dxva,
                                dxva_bound,
                                verified_gpu_surface: false,
                                enable_buffer_pool: options.enable_buffer_pool,
                                frame_pool: FrameBufferPool::default(),
                                coded_width: coded_w,
                                coded_height: coded_h,
                                stride,
                                crop_x,
                                crop_y,
                                width: vis_w,
                                height: vis_h,
                                _session: session,
                            };
                            return Ok((decoder, info));
                        }
                        Err(attempt) => attempts.push(attempt),
                    },
                    Err(e) => {
                        if total_candidates > 0 {
                            attempts.push(CandidateAttempt {
                                index: idx,
                                is_async: false,
                                stage: DecoderStage::Activate,
                                hresult: Some(hr_hex(&e)),
                                detail: format!(
                                    "CoCreateInstance(CLSID_CMS_H264_DECODER_MFT): {e}"
                                ),
                            });
                        }
                    }
                }
            }

            if total_candidates == 0 && attempts.is_empty() {
                return Err(DecoderError::NoCandidate { codec });
            }

            if saw_async_only && sync_count == 0 {
                return Err(DecoderError::AsyncOnlyUnsupported {
                    codec,
                    candidate_count: total_candidates.max(attempts.len() as u32),
                    attempts,
                });
            }

            Err(DecoderError::CandidateFailures {
                codec,
                candidate_count: total_candidates.max(attempts.len() as u32),
                attempts,
            })
        }

        pub fn new_codec(codec: WmfCodec, initial_width: u32, initial_height: u32) -> Result<Self> {
            Self::new_codec_detailed(codec, initial_width, initial_height)
                .map(|(d, _)| d)
                .map_err(|e| IdockError::Video(e.to_string()))
        }

        pub fn new(initial_width: u32, initial_height: u32) -> Result<Self> {
            Self::new_codec(WmfCodec::H264, initial_width, initial_height)
        }

        unsafe fn extract_geometry_from_media_type(
            codec: WmfCodec,
            mt: &IMFMediaType,
            fallback_w: u32,
            fallback_h: u32,
        ) -> (u32, u32, u32, u32, u32, u32, u32) {
            let mut coded_w = fallback_w.max(2);
            let mut coded_h = fallback_h.max(2);
            if let Ok(packed) = mt.GetUINT64(&MF_MT_FRAME_SIZE) {
                let w = (packed >> 32) as u32;
                let h = (packed & 0xFFFF_FFFF) as u32;
                if w >= 2 && h >= 2 {
                    coded_w = w;
                    coded_h = h;
                }
            }

            let stride = mt
                .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                .ok()
                .map(|raw| (raw as i32).unsigned_abs())
                .filter(|&s| s >= coded_w)
                .unwrap_or(coded_w);

            let mut vis_x = 0u32;
            let mut vis_y = 0u32;
            let mut vis_w = (coded_w & !1).max(2);
            let mut vis_h = (coded_h & !1).max(2);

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
                let cx =
                    i32::from_le_bytes([area_blob[8], area_blob[9], area_blob[10], area_blob[11]]);
                let cy = i32::from_le_bytes([
                    area_blob[12],
                    area_blob[13],
                    area_blob[14],
                    area_blob[15],
                ]);
                if cx >= 16 && cy >= 16 {
                    let cw = (cx as u32).min(coded_w.saturating_sub(off_x));
                    let ch = (cy as u32).min(coded_h.saturating_sub(off_y));
                    vis_x = off_x & !1;
                    vis_y = off_y & !1;
                    vis_w = (cw & !1).max(2);
                    vis_h = (ch & !1).max(2);
                }
            }

            info!(
                "WMF {:?} NV12 geometry: coded {}x{} (stride {}) -> visible {}x{} @ ({},{})",
                codec, coded_w, coded_h, stride, vis_w, vis_h, vis_x, vis_y
            );
            (coded_w, coded_h, stride, vis_x, vis_y, vis_w, vis_h)
        }

        unsafe fn configure_nv12_output_for_mft(
            codec: WmfCodec,
            mft: &IMFTransform,
            fallback_w: u32,
            fallback_h: u32,
        ) -> std::result::Result<(u32, u32, u32, u32, u32, u32, u32), (Option<String>, String)>
        {
            let mut idx = 0u32;
            loop {
                match mft.GetOutputAvailableType(0, idx) {
                    Ok(out_type) => {
                        if let Ok(subtype) = out_type.GetGUID(&MF_MT_SUBTYPE) {
                            if subtype == MFVideoFormat_NV12 {
                                let mut geom = Self::extract_geometry_from_media_type(
                                    codec, &out_type, fallback_w, fallback_h,
                                );
                                mft.SetOutputType(0, &out_type, 0).map_err(|e| {
                                    (Some(hr_hex(&e)), format!("SetOutputType(NV12): {e}"))
                                })?;
                                if let Ok(cur_type) = mft.GetOutputCurrentType(0) {
                                    geom = Self::extract_geometry_from_media_type(
                                        codec, &cur_type, geom.0, geom.1,
                                    );
                                }
                                return Ok(geom);
                            }
                        }
                        idx = idx.saturating_add(1);
                        if idx > 128 {
                            return Err((
                                None,
                                format!("Media Foundation {codec:?} MFT exceeded 128 output types"),
                            ));
                        }
                    }
                    Err(e) => {
                        return Err((
                            Some(hr_hex(&e)),
                            format!(
                                "Media Foundation {codec:?} MFT did not expose NV12 output type"
                            ),
                        ));
                    }
                }
            }
        }

        fn select_nv12_output_type(&mut self) -> std::result::Result<(), DecoderError> {
            let mft = self.mft()?.clone();
            let geom = unsafe {
                Self::configure_nv12_output_for_mft(
                    self.codec,
                    &mft,
                    self.coded_width,
                    self.coded_height,
                )
            }
            .map_err(|(hr, detail)| DecoderError::DecodeFailed {
                stage: DecoderStage::ConfigureOutput,
                hresult: hr,
                detail,
            })?;
            self.coded_width = geom.0;
            self.coded_height = geom.1;
            self.stride = geom.2;
            self.crop_x = geom.3;
            self.crop_y = geom.4;
            self.width = geom.5;
            self.height = geom.6;
            Ok(())
        }

        pub fn decode_annex_b(
            &mut self,
            annex_b: &[u8],
            pts_100ns: i64,
        ) -> Result<Option<DecodedNv12Frame>> {
            self.decode_annex_b_typed(annex_b, pts_100ns)
                .map_err(|e| IdockError::Video(e.to_string()))
        }

        pub fn decode_annex_b_typed(
            &mut self,
            annex_b: &[u8],
            pts_100ns: i64,
        ) -> std::result::Result<Option<DecodedNv12Frame>, DecoderError> {
            if annex_b.is_empty() {
                return Ok(None);
            }
            if annex_b.len() > MAX_ANNEX_B_INPUT_BYTES {
                return Err(DecoderError::DecodeFailed {
                    stage: DecoderStage::Decode,
                    hresult: None,
                    detail: format!(
                        "Annex-B input buffer {} bytes exceeds safety limit {} bytes",
                        annex_b.len(),
                        MAX_ANNEX_B_INPUT_BYTES
                    ),
                });
            }
            let input_len_u32 = annex_b.len() as u32;

            unsafe {
                // Reuse input IMFMediaBuffer + IMFSample across frames when buffer pooling is enabled (T06)
                let (buf, sample) = if self.enable_buffer_pool {
                    let need_new_buf = match &self.reusable_in_buf {
                        Some((_, cap)) => *cap < annex_b.len(),
                        None => true,
                    };
                    if need_new_buf {
                        let alloc_cap = annex_b
                            .len()
                            .next_power_of_two()
                            .clamp(64 * 1024, MAX_ANNEX_B_INPUT_BYTES);
                        let new_buf = self
                            .platform
                            .mf_create_memory_buffer(alloc_cap as u32)
                            .map_err(|e| DecoderError::DecodeFailed {
                                stage: DecoderStage::Decode,
                                hresult: Some(hr_hex(&e)),
                                detail: format!("MFCreateMemoryBuffer: {e}"),
                            })?;
                        let new_sample = self.platform.mf_create_sample().map_err(|e| {
                            DecoderError::DecodeFailed {
                                stage: DecoderStage::Decode,
                                hresult: Some(hr_hex(&e)),
                                detail: format!("MFCreateSample: {e}"),
                            }
                        })?;
                        new_sample
                            .AddBuffer(&new_buf)
                            .map_err(|e| DecoderError::DecodeFailed {
                                stage: DecoderStage::Decode,
                                hresult: Some(hr_hex(&e)),
                                detail: format!("AddBuffer: {e}"),
                            })?;
                        self.reusable_in_buf = Some((new_buf, alloc_cap));
                        self.reusable_in_sample = Some(new_sample);
                    }
                    (
                        self.reusable_in_buf.as_ref().unwrap().0.clone(),
                        self.reusable_in_sample.as_ref().unwrap().clone(),
                    )
                } else {
                    let b: IMFMediaBuffer = self
                        .platform
                        .mf_create_memory_buffer(input_len_u32)
                        .map_err(|e| DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("MFCreateMemoryBuffer: {e}"),
                        })?;
                    let s: IMFSample = self.platform.mf_create_sample().map_err(|e| {
                        DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("MFCreateSample: {e}"),
                        }
                    })?;
                    s.AddBuffer(&b).map_err(|e| DecoderError::DecodeFailed {
                        stage: DecoderStage::Decode,
                        hresult: Some(hr_hex(&e)),
                        detail: format!("AddBuffer: {e}"),
                    })?;
                    (b, s)
                };
                {
                    let mut locked = MediaBufferLock::lock_mut(&buf, annex_b.len())?;
                    std::ptr::copy_nonoverlapping(
                        annex_b.as_ptr(),
                        locked.as_mut_ptr(),
                        annex_b.len(),
                    );
                }
                buf.SetCurrentLength(input_len_u32)
                    .map_err(|e| DecoderError::DecodeFailed {
                        stage: DecoderStage::Decode,
                        hresult: Some(hr_hex(&e)),
                        detail: format!("SetCurrentLength: {e}"),
                    })?;
                let _ = sample.SetSampleTime(pts_100ns);

                let mut latest: Option<DecodedNv12Frame> = None;
                match self.mft()?.ProcessInput(0, &sample, 0) {
                    Ok(()) => {}
                    Err(e) if e.code() == MF_E_NOTACCEPTING => {
                        while let Some(frame) = self.drain_one_output()? {
                            latest = Some(frame);
                        }
                        self.mft()?.ProcessInput(0, &sample, 0).map_err(|e2| {
                            DecoderError::DecodeFailed {
                                stage: DecoderStage::Decode,
                                hresult: Some(hr_hex(&e2)),
                                detail: format!("MFT ProcessInput retry: {e2}"),
                            }
                        })?;
                    }
                    Err(e) => {
                        return Err(DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("MFT ProcessInput: {e}"),
                        });
                    }
                }

                while let Some(frame) = self.drain_one_output()? {
                    latest = Some(frame);
                }
                Ok(latest)
            }
        }

        unsafe fn drain_one_output(
            &mut self,
        ) -> std::result::Result<Option<DecodedNv12Frame>, DecoderError> {
            for _change_iter in 0..=MAX_STREAM_CHANGES {
                let mft = self.mft()?.clone();
                let stream_info: MFT_OUTPUT_STREAM_INFO =
                    mft.GetOutputStreamInfo(0)
                        .map_err(|e| DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("GetOutputStreamInfo: {e}"),
                        })?;

                let mft_provides_samples = (stream_info.dwFlags & 0x0000_0100) != 0
                    || (stream_info.dwFlags & 0x0000_0200) != 0;

                let initial_sample = if mft_provides_samples {
                    None
                } else {
                    let row = self.stride.max(self.coded_width) as u64;
                    let computed = row
                        .checked_mul(self.coded_height as u64)
                        .and_then(|v| v.checked_mul(3))
                        .map(|v| v / 2)
                        .and_then(|v| u32::try_from(v).ok())
                        .ok_or_else(|| DecoderError::InvalidGeometry {
                            detail: format!(
                                "NV12 output buffer size overflow for stride={} coded={}x{}",
                                self.stride, self.coded_width, self.coded_height
                            ),
                        })?;
                    let min_bytes = stream_info.cbSize.max(computed);
                    let out_buf: IMFMediaBuffer = self
                        .platform
                        .mf_create_memory_buffer(min_bytes)
                        .map_err(|e| DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("out MFCreateMemoryBuffer: {e}"),
                        })?;
                    let out_sample: IMFSample = self.platform.mf_create_sample().map_err(|e| {
                        DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("out MFCreateSample: {e}"),
                        }
                    })?;
                    out_sample
                        .AddBuffer(&out_buf)
                        .map_err(|e| DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("out AddBuffer: {e}"),
                        })?;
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
                            // T06 Hardware DXVA fast path: if the sample wraps a GPU D3D11 texture via IMFDXGIBuffer,
                            // copy directly through our cached staging texture into the recycled frame buffer pool!
                            if let (Some(dxva), Ok(buf0)) =
                                (self.dxva.as_mut(), sample.GetBufferByIndex(0))
                            {
                                if let Ok(dxgi_buf) = buf0.cast::<IMFDXGIBuffer>() {
                                    let mut raw_tex: *mut std::ffi::c_void = std::ptr::null_mut();
                                    if dxgi_buf
                                        .GetResource(&ID3D11Texture2D::IID, &mut raw_tex)
                                        .is_ok()
                                        && !raw_tex.is_null()
                                    {
                                        let gpu_tex = ID3D11Texture2D::from_raw(raw_tex);
                                        let subres = dxgi_buf.GetSubresourceIndex().unwrap_or(0);
                                        match dxva.readback_nv12_texture_into(
                                            &gpu_tex,
                                            subres,
                                            self.crop_x,
                                            self.crop_y,
                                            self.width,
                                            self.height,
                                            &self.frame_pool,
                                        ) {
                                            Ok(pooled_bytes) => {
                                                self.verified_gpu_surface = true;
                                                return Ok(Some(DecodedNv12Frame {
                                                    width: self.width,
                                                    height: self.height,
                                                    nv12_data: pooled_bytes,
                                                    from_gpu_surface: true,
                                                }));
                                            }
                                            Err(e) => {
                                                if dxva.is_device_lost() {
                                                    warn!("D3D11 DXVA device removed during readback ({e}); falling back to CPU WMF path");
                                                    self.dxva = None;
                                                    self.dxva_bound = false;
                                                } else {
                                                    debug!("D3D11 staging readback fell back to contiguous lock: {e}");
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            let contig: IMFMediaBuffer = sample
                                .ConvertToContiguousBuffer()
                                .map_err(|e| DecoderError::DecodeFailed {
                                    stage: DecoderStage::Decode,
                                    hresult: Some(hr_hex(&e)),
                                    detail: format!("ConvertToContiguousBuffer: {e}"),
                                })?;
                            let locked = MediaBufferLock::lock_read(&contig)?;
                            let nv12_data = if self.enable_buffer_pool {
                                super::crop_nv12_planes_into(
                                    locked.as_slice(),
                                    self.coded_width,
                                    self.coded_height,
                                    self.stride,
                                    self.crop_x,
                                    self.crop_y,
                                    self.width,
                                    self.height,
                                    &self.frame_pool,
                                )?
                            } else {
                                PooledBytes::from_vec(super::crop_nv12_planes_checked(
                                    locked.as_slice(),
                                    self.coded_width,
                                    self.coded_height,
                                    self.stride,
                                    self.crop_x,
                                    self.crop_y,
                                    self.width,
                                    self.height,
                                )?)
                            };
                            drop(locked);
                            return Ok(Some(DecodedNv12Frame {
                                width: self.width,
                                height: self.height,
                                nv12_data,
                                from_gpu_surface: false,
                            }));
                        }
                        return Ok(None);
                    }
                    Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                        let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                        let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                        self.select_nv12_output_type()?;
                        continue;
                    }
                    Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => {
                        let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                        let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                        return Ok(None);
                    }
                    Err(e) => {
                        let _ = ManuallyDrop::take(&mut out_data[0].pSample);
                        let _ = ManuallyDrop::take(&mut out_data[0].pEvents);
                        return Err(DecoderError::DecodeFailed {
                            stage: DecoderStage::Decode,
                            hresult: Some(hr_hex(&e)),
                            detail: format!("MFT ProcessOutput: {e}"),
                        });
                    }
                }
            }

            Err(DecoderError::DecodeFailed {
                stage: DecoderStage::ConfigureOutput,
                hresult: None,
                detail: format!(
                    "Exceeded maximum {MAX_STREAM_CHANGES} consecutive MF_E_TRANSFORM_STREAM_CHANGE events"
                ),
            })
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

        pub fn is_hardware_dxva_verified(&self) -> bool {
            self.verified_gpu_surface && self.dxva_bound
        }

        pub fn adapter_name(&self) -> Option<&str> {
            self.dxva.as_ref().map(|d| d.adapter_name())
        }

        pub fn transfer_mode(&self) -> PipelineTransferMode {
            if self.verified_gpu_surface && self.dxva_bound {
                PipelineTransferMode::HardwareDecodeReducedCopy
            } else if self.enable_buffer_pool {
                PipelineTransferMode::SoftwareDecodeReducedCopy
            } else {
                PipelineTransferMode::CpuCopy
            }
        }
    }

    pub fn probe_wmf_codec(codec: WmfCodec) -> super::WmfCodecProbeStatus {
        use crate::native_test_schema::NativeTestStage;
        let platform = match WmfPlatform::try_load() {
            Ok(p) => p,
            Err(e) => {
                return super::WmfCodecProbeStatus::PlatformUnavailable {
                    stage: NativeTestStage::PlatformLoad,
                    reason_code: e.reason_code().to_string(),
                    hresult: e.hresult_hex(),
                    detail: e.to_string(),
                };
            }
        };
        let _session = match ComMfSession::start(platform) {
            Ok(s) => s,
            Err(DecoderError::PlatformUnavailable(e)) => {
                return super::WmfCodecProbeStatus::PlatformUnavailable {
                    stage: NativeTestStage::MfStartup,
                    reason_code: e.reason_code().to_string(),
                    hresult: e.hresult_hex(),
                    detail: e.to_string(),
                };
            }
            Err(e) => {
                return super::WmfCodecProbeStatus::Unknown {
                    stage: NativeTestStage::MfStartup,
                    reason_code: e.reason_code().to_string(),
                    hresult: e.hresult(),
                    detail: e.to_string(),
                };
            }
        };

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

        let sync_res = unsafe {
            MftActivateArray::enumerate(
                platform,
                MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                &in_info,
                &out_info,
            )
        };
        let all_res = unsafe {
            MftActivateArray::enumerate(
                platform,
                MFT_ENUM_FLAG_HARDWARE
                    | MFT_ENUM_FLAG_SYNCMFT
                    | MFT_ENUM_FLAG_ASYNCMFT
                    | MFT_ENUM_FLAG_LOCALMFT
                    | MFT_ENUM_FLAG_SORTANDFILTER,
                &in_info,
                &out_info,
            )
        };

        match (sync_res, all_res) {
            (Ok(sync_arr), Ok(all_arr)) => {
                let sync_count = sync_arr.count;
                let all_count = all_arr.count;
                if all_count == 0 && sync_count == 0 {
                    super::WmfCodecProbeStatus::Absent { candidate_count: 0 }
                } else {
                    super::WmfCodecProbeStatus::CandidatesFound {
                        candidate_count: all_count.max(sync_count),
                        sync_count,
                        hardware_or_async_count: all_count.saturating_sub(sync_count),
                    }
                }
            }
            (Err(e), _) | (_, Err(e)) => super::WmfCodecProbeStatus::Unknown {
                stage: NativeTestStage::Enumerate,
                reason_code: "MFT_ENUM_ERROR".to_string(),
                hresult: Some(hr_hex(&e)),
                detail: format!("MFTEnumEx failed for {:?}: {e}", codec),
            },
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::{DecodedNv12Frame, DecoderInitInfo, WmfCodec};
    use crate::decoder::DecoderError;
    use idock_core::{IdockError, Result};

    pub struct WmfVideoDecoder;

    impl WmfVideoDecoder {
        pub fn new_codec_detailed(
            _codec: WmfCodec,
            _w: u32,
            _h: u32,
        ) -> std::result::Result<(Self, DecoderInitInfo), DecoderError> {
            Err(DecoderError::UnsupportedPlatform)
        }

        pub fn new_codec_with_options(
            _codec: WmfCodec,
            _w: u32,
            _h: u32,
            _options: super::WmfDecoderOptions,
        ) -> std::result::Result<(Self, DecoderInitInfo), DecoderError> {
            Err(DecoderError::UnsupportedPlatform)
        }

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

        pub fn decode_annex_b_typed(
            &mut self,
            _annex_b: &[u8],
            _pts_100ns: i64,
        ) -> std::result::Result<Option<DecodedNv12Frame>, DecoderError> {
            Err(DecoderError::UnsupportedPlatform)
        }

        pub fn flush(&mut self) {}

        pub fn dimensions(&self) -> (u32, u32) {
            (0, 0)
        }

        pub fn is_hardware_dxva_verified(&self) -> bool {
            false
        }

        pub fn adapter_name(&self) -> Option<&str> {
            None
        }

        pub fn transfer_mode(&self) -> super::PipelineTransferMode {
            super::PipelineTransferMode::CpuCopy
        }
    }

    pub fn probe_wmf_codec(_codec: WmfCodec) -> super::WmfCodecProbeStatus {
        super::WmfCodecProbeStatus::UnsupportedPlatform
    }
}

pub use imp::{probe_wmf_codec, WmfVideoDecoder};
pub type WmfH264Decoder = WmfVideoDecoder;

/// Checked NV12 plane extractor (F26): validates even visible dimensions, crop bounds,
/// overflow-safe buffer arithmetic, and actual source byte length so malformed/truncated MFT
/// buffers NEVER silently pass corrupted NV12 bytes to the GPU uploader.
pub fn crop_nv12_planes_checked(
    src: &[u8],
    coded_w: u32,
    coded_h: u32,
    stride: u32,
    crop_x: u32,
    crop_y: u32,
    vis_w: u32,
    vis_h: u32,
) -> std::result::Result<Vec<u8>, DecoderError> {
    if coded_w < 2 || coded_h < 2 || vis_w < 2 || vis_h < 2 {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "dimensions must be >= 2: coded={coded_w}x{coded_h}, visible={vis_w}x{vis_h}"
            ),
        });
    }
    if (vis_w & 1) != 0 || (vis_h & 1) != 0 || (crop_x & 1) != 0 || (crop_y & 1) != 0 {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "NV12 4:2:0 requires even visible/crop bounds: visible={vis_w}x{vis_h} @ ({crop_x},{crop_y})"
            ),
        });
    }
    let Some(end_x) = crop_x.checked_add(vis_w) else {
        return Err(DecoderError::InvalidGeometry {
            detail: "crop_x + vis_w overflow".into(),
        });
    };
    let Some(end_y) = crop_y.checked_add(vis_h) else {
        return Err(DecoderError::InvalidGeometry {
            detail: "crop_y + vis_h overflow".into(),
        });
    };
    if end_x > coded_w || end_y > coded_h {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "visible rect ({crop_x},{crop_y})+({vis_w}x{vis_h}) exceeds coded {coded_w}x{coded_h}"
            ),
        });
    }

    let cw = coded_w as usize;
    let ch = coded_h as usize;
    let vw = vis_w as usize;
    let vh = vis_h as usize;
    let cx = crop_x as usize;
    let cy = crop_y as usize;

    let checked_nv12_bytes = |row_stride: usize, h: usize| -> Option<usize> {
        let y_bytes = row_stride.checked_mul(h)?;
        let uv_rows = h / 2;
        let uv_bytes = row_stride.checked_mul(uv_rows)?;
        y_bytes.checked_add(uv_bytes)
    };

    let req_stride = checked_nv12_bytes(stride as usize, ch);
    let req_tight = checked_nv12_bytes(cw, ch);

    let st = if (stride as usize) >= cw && req_stride.is_some_and(|n| n <= src.len()) {
        stride as usize
    } else if req_tight.is_some_and(|n| n <= src.len()) {
        cw
    } else {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "source NV12 buffer too small: len={}, coded={}x{}, stride={}",
                src.len(),
                coded_w,
                coded_h,
                stride
            ),
        });
    };

    let out_len = checked_nv12_bytes(vw, vh).ok_or_else(|| DecoderError::InvalidGeometry {
        detail: "output NV12 buffer size overflow".into(),
    })?;

    if cx == 0 && cy == 0 && vw == cw && vh == ch && st == cw {
        return Ok(src[..out_len].to_vec());
    }

    let y_plane_size = st * ch;
    let uv_rows = vh / 2;
    let mut out = vec![0u8; out_len];

    for row in 0..vh {
        let src_off = (cy + row) * st + cx;
        let dst_off = row * vw;
        out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
    }

    let out_uv_base = vw * vh;
    let uv_cy = cy / 2;
    for row in 0..uv_rows {
        let src_off = y_plane_size + (uv_cy + row) * st + cx;
        let dst_off = out_uv_base + row * vw;
        out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
    }

    Ok(out)
}

/// Pooled zero-realloc variant of [`crop_nv12_planes_checked`] (T06 / P03).
/// Writes the visible tightly-packed NV12 frame into a recycled buffer from `pool`.
#[allow(clippy::too_many_arguments)]
pub fn crop_nv12_planes_into(
    src: &[u8],
    coded_w: u32,
    coded_h: u32,
    stride: u32,
    crop_x: u32,
    crop_y: u32,
    vis_w: u32,
    vis_h: u32,
    pool: &FrameBufferPool,
) -> std::result::Result<PooledBytes, DecoderError> {
    if coded_w < 2 || coded_h < 2 || vis_w < 2 || vis_h < 2 {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "dimensions must be >= 2: coded={coded_w}x{coded_h}, visible={vis_w}x{vis_h}"
            ),
        });
    }
    if (vis_w & 1) != 0 || (vis_h & 1) != 0 || (crop_x & 1) != 0 || (crop_y & 1) != 0 {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "NV12 4:2:0 requires even visible/crop bounds: visible={vis_w}x{vis_h} @ ({crop_x},{crop_y})"
            ),
        });
    }
    let Some(end_x) = crop_x.checked_add(vis_w) else {
        return Err(DecoderError::InvalidGeometry {
            detail: "crop_x + vis_w overflow".into(),
        });
    };
    let Some(end_y) = crop_y.checked_add(vis_h) else {
        return Err(DecoderError::InvalidGeometry {
            detail: "crop_y + vis_h overflow".into(),
        });
    };
    if end_x > coded_w || end_y > coded_h {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "visible rect ({crop_x},{crop_y})+({vis_w}x{vis_h}) exceeds coded {coded_w}x{coded_h}"
            ),
        });
    }

    let cw = coded_w as usize;
    let ch = coded_h as usize;
    let vw = vis_w as usize;
    let vh = vis_h as usize;
    let cx = crop_x as usize;
    let cy = crop_y as usize;

    let checked_nv12_bytes = |row_stride: usize, h: usize| -> Option<usize> {
        let y_bytes = row_stride.checked_mul(h)?;
        let uv_rows = h / 2;
        let uv_bytes = row_stride.checked_mul(uv_rows)?;
        y_bytes.checked_add(uv_bytes)
    };

    let req_stride = checked_nv12_bytes(stride as usize, ch);
    let req_tight = checked_nv12_bytes(cw, ch);

    let st = if (stride as usize) >= cw && req_stride.is_some_and(|n| n <= src.len()) {
        stride as usize
    } else if req_tight.is_some_and(|n| n <= src.len()) {
        cw
    } else {
        return Err(DecoderError::InvalidGeometry {
            detail: format!(
                "source NV12 buffer too small: len={}, coded={}x{}, stride={}",
                src.len(),
                coded_w,
                coded_h,
                stride
            ),
        });
    };

    let out_len = checked_nv12_bytes(vw, vh).ok_or_else(|| DecoderError::InvalidGeometry {
        detail: "output NV12 buffer size overflow".into(),
    })?;

    let mut out = pool.checkout(out_len);
    if cx == 0 && cy == 0 && vw == cw && vh == ch && st == cw {
        out[..out_len].copy_from_slice(&src[..out_len]);
        return Ok(pool.wrap(out));
    }

    let y_plane_size = st * ch;
    let uv_rows = vh / 2;
    for row in 0..vh {
        let src_off = (cy + row) * st + cx;
        let dst_off = row * vw;
        out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
    }

    let out_uv_base = vw * vh;
    let uv_cy = cy / 2;
    for row in 0..uv_rows {
        let src_off = y_plane_size + (uv_cy + row) * st + cx;
        let dst_off = out_uv_base + row * vw;
        out[dst_off..dst_off + vw].copy_from_slice(&src[src_off..src_off + vw]);
    }

    Ok(pool.wrap(out))
}

/// Extracts a tightly-packed visible NV12 buffer (`vis_w * vis_h * 3 / 2`) from a coded/strided
/// Windows Media Foundation NV12 surface, stripping 16×16 macroblock padding edges.
pub fn crop_nv12_planes(
    src: &[u8],
    coded_w: u32,
    coded_h: u32,
    stride: u32,
    crop_x: u32,
    crop_y: u32,
    vis_w: u32,
    vis_h: u32,
) -> Vec<u8> {
    crop_nv12_planes_checked(src, coded_w, coded_h, stride, crop_x, crop_y, vis_w, vis_h)
        .unwrap_or_else(|_| src.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_padded_nv12_macroblock_stripes_cleanly() {
        let (cw, ch, vw, vh) = (16usize, 16usize, 12usize, 12usize);
        let mut src = vec![0u8; cw * ch * 3 / 2];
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
        let cropped = crop_nv12_planes_checked(&src, 16, 16, 16, 0, 0, 12, 12)
            .expect("valid NV12 crop should succeed");
        assert_eq!(cropped.len(), vw * vh * 3 / 2);
        assert!(cropped[..vw * vh].iter().all(|&b| b == 200));
        assert!(cropped[vw * vh..].iter().all(|&b| b == 128));
    }

    #[test]
    fn crops_strided_nv12_with_nonzero_offset() {
        let (_cw, ch, st, cx, cy, vw, vh) =
            (16usize, 16usize, 32usize, 2usize, 2usize, 12usize, 12usize);
        let mut src = vec![10u8; st * ch * 3 / 2];
        for y in 0..vh {
            for x in 0..vw {
                src[(cy + y) * st + (cx + x)] = 210;
            }
        }
        let uv_base = st * ch;
        for y in 0..(vh / 2) {
            for x in 0..vw {
                src[uv_base + (cy / 2 + y) * st + (cx + x)] = 140;
            }
        }
        let cropped = crop_nv12_planes_checked(&src, 16, 16, 32, 2, 2, 12, 12).unwrap();
        assert_eq!(cropped.len(), vw * vh * 3 / 2);
        assert!(cropped[..vw * vh].iter().all(|&b| b == 210));
        assert!(cropped[vw * vh..].iter().all(|&b| b == 140));
    }

    #[test]
    fn rejects_odd_out_of_bounds_and_truncated_nv12_geometry() {
        let src = vec![0u8; 16 * 16 * 3 / 2];
        assert!(matches!(
            crop_nv12_planes_checked(&src, 16, 16, 16, 0, 0, 13, 12),
            Err(DecoderError::InvalidGeometry { .. })
        ));
        assert!(matches!(
            crop_nv12_planes_checked(&src, 16, 16, 16, 6, 0, 12, 12),
            Err(DecoderError::InvalidGeometry { .. })
        ));
        let truncated = vec![0u8; 64];
        assert!(matches!(
            crop_nv12_planes_checked(&truncated, 16, 16, 16, 0, 0, 12, 12),
            Err(DecoderError::InvalidGeometry { .. })
        ));
    }
}
