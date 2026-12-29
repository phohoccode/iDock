use super::devices::{HubDeviceEntry, HubDoctorSummary, HubMirrorLaunch, HubMirrorRequest};
use idock_core::{
    AudioControlState, FileBridgeOverview, HardwareButton, MediaItem, RemoteFileEntry, SessionId,
    TransferProgress, TransferSummary,
};
use idock_diagnostics::FixAction;
use std::path::PathBuf;
use std::time::Instant;

pub(in crate::hub) enum HubEvent {
    PhoneFrameReady(SessionId),
    HubRepaint,
    HubAnimTick,
    DevicesLoaded(Vec<HubDeviceEntry>),
    MirrorStarted {
        request_key: String,
        result: std::result::Result<HubMirrorLaunch, String>,
    },
    ActionFinished {
        ok: bool,
        message: String,
        rescan: bool,
    },
    DoctorFinished(HubDoctorSummary),
    FileOverviewLoaded(std::result::Result<FileBridgeOverview, String>),
    AppDirLoaded {
        bundle_id: String,
        dir: String,
        result: std::result::Result<Vec<RemoteFileEntry>, String>,
    },
    TransferProgressUpdate(TransferProgress),
    TransferFinished(std::result::Result<TransferSummary, String>),
    AppMutationFinished {
        ok: bool,
        message: String,
    },
    ExportFolderPicked(PathBuf),
    UploadFilesPicked(Vec<PathBuf>),
    MediaPreviewLoaded {
        remote_path: String,
        result: std::result::Result<(u32, u32, Vec<u8>), String>,
    },
    MediaThumbReady {
        remote_path: String,
        rgba: Option<(u32, u32, Vec<u8>)>,
    },
    MediaThumbBatchFinished,
    MediaTempReady(std::result::Result<PathBuf, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HubTab {
    Devices,
    Files,
    Doctor,
    Settings,
}

#[derive(Debug, Clone)]
pub(in crate::hub) struct DynamicToast {
    pub(in crate::hub) is_error: bool,
    pub(in crate::hub) text: String,
    pub(in crate::hub) expires_at: Instant,
}

pub(crate) enum UiIntent {
    DragWindow,
    MinimizeWindow,
    CloseApp,
    RescanDevices,
    StartMirror(HubMirrorRequest),
    StopMirror(SessionId),
    FocusSession(SessionId),
    SelectActiveControlSession(SessionId),
    RetryWifiNow(SessionId),
    DismissConnectError,
    OpenDoctorTab,
    MountDdi,
    WifiPair,
    AndroidEnableWifi(String),
    RevealDeveloperMode,
    RunDoctor,
    ApplyDoctorFix(FixAction),
    PhoneButton {
        session_id: SessionId,
        button: HardwareButton,
    },
    PhoneScreenshot(SessionId),
    PhoneToggleTop(SessionId),
    PhoneRotate(SessionId),
    PhoneScale {
        session_id: SessionId,
        delta: f64,
    },
    SetSessionAudio {
        session_id: SessionId,
        state: AudioControlState,
    },
    ToggleMiniMode,
    RefreshAudioDevices,
    SaveConfig,
    ResetConfig,
    // --- Native File & Media Bridge ---
    SelectFileDevice(String),
    RefreshFileBridge,
    SetFileBridgeTransport(idock_core::FileBridgeTransportMode),
    SetMediaViewMode(idock_core::MediaViewMode),
    PickExportFolder,
    OpenExportFolder(PathBuf),
    ExportSelectedMedia {
        items: Vec<MediaItem>,
        skip_existing: bool,
    },
    SelectShareableApp(String),
    SetDefaultDropTarget {
        bundle_id: String,
        dir: String,
    },
    PreviewMedia(MediaItem),
    ClosePreview,
    OpenMediaExternal(MediaItem),
    NavigateAppDir(String),
    PickAndUploadFiles,
    DownloadAppFile {
        remote_path: String,
        size_bytes: u64,
    },
    CreateAppFolder(String),
    DeleteAppEntry {
        remote_path: String,
        is_dir: bool,
    },
    CancelTransfer,
    DismissTransferSummary,
}
