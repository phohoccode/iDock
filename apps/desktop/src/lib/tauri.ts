import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  ActionResult,
  AndroidUsbOemHint,
  AudioStatePayload,
  BootstrapState,
  DevicePlatform,
  DoctorSummary,
  DragHoverEvent,
  FileBridgeTransportMode,
  FileOverviewResponse,
  FilesDroppedEvent,
  FixAction,
  HardwareButton,
  IdockConfig,
  MediaItem,
  MergedDevice,
  RemoteFileEntry,
  SessionsPayload,
  TransferProgress,
  TransferSummary,
} from "./types";

export const isTauriEnv = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function startWindowDrag(): Promise<void> {
  if (!isTauriEnv()) return;
  await getCurrentWindow().startDragging();
}

export async function minimizeWindow(): Promise<void> {
  if (!isTauriEnv()) return;
  await getCurrentWindow().minimize();
}

export async function toggleMaximizeWindow(): Promise<boolean> {
  if (!isTauriEnv()) return false;
  const win = getCurrentWindow();
  await win.toggleMaximize();
  return win.isMaximized();
}

export async function isWindowMaximized(): Promise<boolean> {
  if (!isTauriEnv()) return false;
  return getCurrentWindow().isMaximized();
}

export async function listenWindowResized(cb: () => void): Promise<UnlistenFn> {
  if (!isTauriEnv()) return () => {};
  return getCurrentWindow().onResized(() => cb());
}

export async function closeWindow(): Promise<void> {
  if (!isTauriEnv()) return;
  await getCurrentWindow().close();
}

/**
 * Builds a zero-Base64 custom URI scheme URL for Tauri v2 on Windows (`http://<scheme>.localhost`).
 */
export function buildThumbUrl(
  platform: DevicePlatform,
  phys: string,
  transport: string,
  remotePath: string,
): string {
  const qs = new URLSearchParams({
    platform,
    phys,
    transport,
    path: remotePath,
  });
  return `http://idock-thumb.localhost/?${qs.toString()}`;
}

export function buildPreviewUrl(
  platform: DevicePlatform,
  transport: string,
  remotePath: string,
): string {
  const qs = new URLSearchParams({
    platform,
    transport,
    path: remotePath,
  });
  return `http://idock-preview.localhost/?${qs.toString()}`;
}

export const api = {
  bootstrap: () => invoke<BootstrapState>("get_bootstrap_state"),
  scanDevices: () => invoke<MergedDevice[]>("scan_devices"),
  startMirror: (req: {
    kind: "auto" | "device" | "airplay";
    udid?: string;
    platform?: DevicePlatform;
    physicalId?: string;
    transportId?: string | null;
    connection?: "usb" | "wifi" | "mock";
    ip?: string | null;
  }) => invoke<SessionsPayload>("start_mirror", { req }),
  stopMirror: (sessionId: number) => invoke<SessionsPayload>("stop_mirror", { sessionId }),
  focusSession: (sessionId: number) => invoke<void>("focus_session", { sessionId }),
  selectActiveSession: (sessionId: number) =>
    invoke<SessionsPayload>("select_active_session", { sessionId }),
  retryWifiNow: (sessionId: number) => invoke<void>("retry_wifi_now", { sessionId }),
  mountDdi: () => invoke<ActionResult>("mount_ddi"),
  wifiPair: () => invoke<ActionResult>("wifi_pair"),
  revealDeveloperMode: () => invoke<ActionResult>("reveal_developer_mode"),
  androidEnableWifi: (serial: string) => invoke<ActionResult>("android_enable_wifi", { serial }),
  detectAndroidUsbHints: () => invoke<AndroidUsbOemHint[]>("detect_android_usb_hints"),
  phoneButton: (sessionId: number, button: HardwareButton) =>
    invoke<void>("phone_button", { sessionId, button }),
  phoneScreenshot: (sessionId: number) => invoke<string | null>("phone_screenshot", { sessionId }),
  phoneToggleTop: (sessionId: number) => invoke<boolean | null>("phone_toggle_top", { sessionId }),
  phoneRotate: (sessionId: number) => invoke<boolean | null>("phone_rotate", { sessionId }),
  phoneScale: (sessionId: number, delta: number) =>
    invoke<void>("phone_scale", { sessionId, delta }),
  setSessionAudio: (sessionId: number, audio: AudioStatePayload) =>
    invoke<SessionsPayload>("set_session_audio", { sessionId, audio }),
  setMiniMode: (mini: boolean) => invoke<void>("set_mini_mode", { mini }),

  // File Bridge
  loadFileOverview: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    invalidateCache = false,
  ) => invoke<FileOverviewResponse>("load_file_overview", { target, invalidateCache }),
  listAppDocuments: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    bundleId: string,
    relDir: string,
  ) => invoke<RemoteFileEntry[]>("list_app_documents", { target, bundleId, relDir }),
  exportDcimMedia: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    items: MediaItem[],
    skipExisting: boolean,
  ) => invoke<TransferSummary>("export_dcim_media", { target, items, skipExisting }),
  downloadAppFile: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    bundleId: string,
    remotePath: string,
    sizeBytes: number,
  ) =>
    invoke<TransferSummary>("download_app_file", {
      target,
      bundleId,
      remotePath,
      sizeBytes,
    }),
  uploadFiles: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    bundleId: string,
    appDisplayName: string,
    remoteDir: string,
    localPaths: string[],
  ) =>
    invoke<TransferSummary>("upload_files", {
      target,
      bundleId,
      appDisplayName,
      remoteDir,
      localPaths,
    }),
  createAppFolder: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    bundleId: string,
    parentDir: string,
    folderName: string,
  ) =>
    invoke<string>("create_app_folder", {
      target,
      bundleId,
      parentDir,
      folderName,
    }),
  deleteAppEntry: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    bundleId: string,
    remotePath: string,
    isDir: boolean,
  ) =>
    invoke<void>("delete_app_entry", {
      target,
      bundleId,
      remotePath,
      isDir,
    }),
  openMediaExternal: (
    target: { physicalId: string | null; transportMode: FileBridgeTransportMode },
    item: MediaItem,
  ) => invoke<string>("open_media_external", { target, item }),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  pickExportFolder: () => invoke<string | null>("pick_export_folder"),
  pickUploadFiles: () => invoke<string[]>("pick_upload_files"),
  cancelTransfer: () => invoke<void>("cancel_transfer"),
  listLocalExportedFiles: () => invoke<Record<string, number>>("list_local_exported_files"),

  // Doctor & Settings
  runDoctor: () => invoke<DoctorSummary>("run_doctor"),
  applyDoctorFix: (action: FixAction) => invoke<ActionResult>("apply_doctor_fix", { action }),
  saveConfig: (config: IdockConfig) => invoke<IdockConfig>("save_config", { config }),
  resetConfig: () => invoke<IdockConfig>("reset_config"),
  listAudioDevices: () => invoke<string[]>("list_audio_devices"),
  openExternalUrl: (url: string) => invoke<void>("open_external_url", { url }),
};

export async function subscribeEvents(handlers: {
  onSessions?: (payload: SessionsPayload) => void;
  onTransferProgress?: (prog: TransferProgress) => void;
  onDragHover?: (ev: DragHoverEvent) => void;
  onFilesDropped?: (ev: FilesDroppedEvent) => void;
  onWindowFilesDropped?: (paths: string[]) => void;
  onWindowDragHover?: (hovering: boolean) => void;
}): Promise<() => void> {
  if (!isTauriEnv()) return () => {};
  const unlisteners: UnlistenFn[] = [];

  if (handlers.onSessions) {
    unlisteners.push(
      await listen<SessionsPayload>("idock://sessions-changed", (e) =>
        handlers.onSessions?.(e.payload),
      ),
    );
  }
  if (handlers.onTransferProgress) {
    unlisteners.push(
      await listen<TransferProgress>("idock://transfer-progress", (e) =>
        handlers.onTransferProgress?.(e.payload),
      ),
    );
  }
  if (handlers.onDragHover) {
    unlisteners.push(
      await listen<DragHoverEvent>("idock://drag-hover", (e) => handlers.onDragHover?.(e.payload)),
    );
  }
  if (handlers.onFilesDropped) {
    unlisteners.push(
      await listen<FilesDroppedEvent>("idock://files-dropped", (e) =>
        handlers.onFilesDropped?.(e.payload),
      ),
    );
  }

  // Also listen to native Tauri WebView2 drag-drop on the Hub window itself!
  try {
    const win = getCurrentWindow();
    const unlistenDrag = await win.onDragDropEvent((event) => {
      if (event.payload.type === "over" || event.payload.type === "enter") {
        handlers.onWindowDragHover?.(true);
      } else if (event.payload.type === "leave") {
        handlers.onWindowDragHover?.(false);
      } else if (event.payload.type === "drop") {
        handlers.onWindowDragHover?.(false);
        if (event.payload.paths.length > 0) {
          handlers.onWindowFilesDropped?.(event.payload.paths);
        }
      }
    });
    unlisteners.push(unlistenDrag);
  } catch {
    // Ignore if drag-drop listener unavailable
  }

  return () => {
    for (const u of unlisteners) {
      u();
    }
  };
}
