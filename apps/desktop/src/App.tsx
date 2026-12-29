import { AnimatePresence, MotionConfig, motion } from "motion/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AirDropOverlay } from "./components/apple/AirDropOverlay";
import { FloatingTabBar } from "./components/apple/FloatingTabBar";
import { MiniBar } from "./components/apple/MiniBar";
import { WindowShell } from "./components/apple/WindowShell";
import { basenameOf } from "./lib/format";
import { getStrings } from "./lib/i18n";
import { EASE_APPLE } from "./lib/motion";
import {
  api,
  isTauriEnv,
  isWindowMaximized,
  listenWindowResized,
  subscribeEvents,
  toggleMaximizeWindow,
} from "./lib/tauri";
import type {
  ActionResult,
  AudioStatePayload,
  DoctorSummary,
  FileBridgeTransportMode,
  FileOverviewResponse,
  FixAction,
  HardwareButton,
  HubTab,
  IdockConfig,
  LiveSession,
  LocalizedError,
  MediaItem,
  MediaViewMode,
  MergedDevice,
  ResolvedLanguage,
  ToastNotice,
  TransferProgress,
  TransferSummary,
} from "./lib/types";
import { DevicesView } from "./views/DevicesView";
import { DoctorView } from "./views/DoctorView";
import { FilesView } from "./views/FilesView";
import { SettingsView } from "./views/SettingsView";

const DEFAULT_CONFIG: IdockConfig = {
  transport: "auto",
  video_backend: "auto",
  usbmuxd_addr: "127.0.0.1:27015",
  wda_device_port: 8100,
  wda_local_port: 8100,
  wda_mjpeg_device_port: 9100,
  wda_mjpeg_local_port: 9100,
  airplay_name: "iDock",
  airplay_rtsp_port: 7100,
  airplay_mirror_port: 7101,
  target_fps: 60,
  max_width: null,
  enable_audio: true,
  audio_volume: 0.9,
  audio_muted: false,
  audio_output_device: null,
  auto_mute_iphone_on_connect: true,
  enable_clipboard_sync: true,
  vietnamese_input_mode: "vni",
  right_click_action: "edge_swipe_back",
  default_phone_height: 840,
  default_always_on_top: false,
  ui_theme: "dark",
  streaming_profile: "auto",
  file_bridge_export_dir: null,
  file_bridge_default_app: null,
  file_bridge_default_dir: null,
  file_bridge_transport: "auto",
  file_bridge_media_view: "grid",
  language: "auto",
  adb_path: null,
  android_target_fps: 60,
  android_max_size: null,
  android_bitrate_mbps: 8,
  android_prefer_hevc: false,
  android_turn_screen_off: false,
  android_enable_audio: true,
};

function resolveLang(cfgLang: IdockConfig["language"], fallback: ResolvedLanguage): ResolvedLanguage {
  if (cfgLang === "vi") return "vi";
  if (cfgLang === "en") return "en";
  return fallback;
}

export function App() {
  const [version, setVersion] = useState("0.8.0-beta.1");
  const [config, setConfig] = useState<IdockConfig>(DEFAULT_CONFIG);
  const [systemLang, setSystemLang] = useState<ResolvedLanguage>("vi");
  const [exportDir, setExportDir] = useState("");
  const [audioDevices, setAudioDevices] = useState<string[]>([]);
  const [devices, setDevices] = useState<MergedDevice[]>([]);
  const [sessions, setSessions] = useState<LiveSession[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<number | null>(null);

  const [tab, setTab] = useState<HubTab>("devices");
  const [miniMode, setMiniMode] = useState(false);
  const [isMaximized, setIsMaximized] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [connectingKey, setConnectingKey] = useState<string | null>(null);
  const [isSwitchingDevice, setIsSwitchingDevice] = useState(false);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [connectError, setConnectError] = useState<LocalizedError | null>(null);

  // Files tab state
  const [fileDeviceKey, setFileDeviceKey] = useState<string | null>(null);
  const [fileOverview, setFileOverview] = useState<FileOverviewResponse | null>(null);
  const [fileLoading, setFileLoading] = useState(false);
  const [fileError, setFileError] = useState<string | null>(null);
  const [transferProgress, setTransferProgress] = useState<TransferProgress | null>(null);
  const [transferSummary, setTransferSummary] = useState<TransferSummary | null>(null);
  const [appDirRefreshTick, setAppDirRefreshTick] = useState(0);

  // Drag-drop AirDrop state
  const [dragHovering, setDragHovering] = useState(false);
  const [dragTargetPhys, setDragTargetPhys] = useState<string | null>(null);

  // Doctor tab state
  const [doctorSummary, setDoctorSummary] = useState<DoctorSummary | null>(null);
  const [doctorLoading, setDoctorLoading] = useState(false);
  const [doctorAttempted, setDoctorAttempted] = useState(false);
  const [fixingId, setFixingId] = useState<string | null>(null);

  // Request sequence counter to ignore stale File Bridge responses when switching modes rapidly
  const fileReqIdRef = useRef(0);

  // Dynamic Island Toast
  const [toast, setToast] = useState<ToastNotice | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const showToast = useCallback((text: string, isError = false, durationMs?: number) => {
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    setToast({ id: Date.now(), isError, text });
    const ms = durationMs ?? (isError ? 5200 : 3600);
    toastTimerRef.current = window.setTimeout(() => {
      setToast(null);
      toastTimerRef.current = null;
    }, ms);
  }, []);

  const lang = resolveLang(config.language, systemLang);
  const strings = useMemo(() => getStrings(lang), [lang]);

  // Apply Dark/Light theme class on root HTML
  useEffect(() => {
    const html = document.documentElement;
    if (config.ui_theme === "dark") {
      html.classList.add("dark");
    } else {
      html.classList.remove("dark");
    }
    html.lang = lang;
  }, [config.ui_theme, lang]);

  const activeSession = useMemo(
    () =>
      sessions.find((s) => s.sessionId === activeSessionId) ??
      (sessions.length > 0 ? sessions[0] : null),
    [sessions, activeSessionId],
  );

  // Scan devices
  const runScan = useCallback(async () => {
    if (!isTauriEnv()) return;
    setScanning(true);
    try {
      const list = await api.scanDevices();
      setDevices(list);
    } catch (e) {
      showToast(String(e), true);
    } finally {
      setScanning(false);
    }
  }, [showToast]);

  // Load File Bridge overview
  const loadFiles = useCallback(
    async (
      physicalId: string | null,
      transportMode: FileBridgeTransportMode,
      invalidate = false,
    ) => {
      if (!isTauriEnv()) return;
      const reqId = ++fileReqIdRef.current;
      setFileLoading(true);
      setFileError(null);
      try {
        const res = await api.loadFileOverview({ physicalId, transportMode }, invalidate);
        if (fileReqIdRef.current !== reqId) return;
        setFileOverview(res);
      } catch (e) {
        if (fileReqIdRef.current !== reqId) return;
        setFileError(String(e));
        setFileOverview(null);
      } finally {
        if (fileReqIdRef.current === reqId) {
          setFileLoading(false);
        }
      }
    },
    [],
  );

  // Run Doctor
  const runDoctor = useCallback(async () => {
    if (!isTauriEnv()) return;
    setDoctorAttempted(true);
    setDoctorLoading(true);
    try {
      const res = await api.runDoctor();
      setDoctorSummary(res);
    } catch (e) {
      showToast(String(e), true);
    } finally {
      setDoctorLoading(false);
    }
  }, [showToast]);

  // Handle dropped files from either floating PhoneWindow or Control Hub window
  const handleDropUpload = useCallback(
    async (paths: string[], targetPhysicalId?: string | null) => {
      if (!isTauriEnv() || paths.length === 0) return;
      const phys = targetPhysicalId ?? fileOverview?.target.physicalId ?? fileDeviceKey ?? null;
      try {
        // Ensure we know target app/folder
        let ov = fileOverview;
        if (!ov || (phys && ov.target.physicalId !== phys)) {
          ov = await api.loadFileOverview(
            { physicalId: phys, transportMode: config.file_bridge_transport },
            false,
          );
          setFileOverview(ov);
        }
        const firstApp = ov.overview.apps[0];
        if (!firstApp) {
          showToast(strings.emptyFolder, true);
          return;
        }
        const remoteDir = ov.target.platform === "android" ? "/" : "/Documents/iDock";
        setTab("files");
        const summary = await api.uploadFiles(
          { physicalId: ov.target.physicalId, transportMode: config.file_bridge_transport },
          firstApp.bundle_id,
          firstApp.display_name,
          remoteDir,
          paths,
        );
        setTransferProgress(null);
        setTransferSummary(summary);
        setAppDirRefreshTick((t) => t + 1);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [config.file_bridge_transport, fileDeviceKey, fileOverview, showToast, strings.emptyFolder],
  );

  const handleDropUploadRef = useRef(handleDropUpload);
  handleDropUploadRef.current = handleDropUpload;

  // Bootstrap & Tauri real-time event listeners (run strictly once on mount)
  useEffect(() => {
    if (!isTauriEnv()) return;
    let alive = true;

    api
      .bootstrap()
      .then((boot) => {
        if (!alive) return;
        setVersion(boot.version);
        setConfig(boot.config);
        setSystemLang(boot.resolvedLang);
        setExportDir(boot.exportDir);
        setAudioDevices(boot.audioDevices);
        setDevices(boot.devices);
        setSessions(boot.sessions);
        setActiveSessionId(boot.activeSessionId);
        void runScan();
      })
      .catch((e) => showToast(String(e), true));

    let unsub: (() => void) | null = null;
    void subscribeEvents({
      onSessions: (payload) => {
        setSessions(payload.sessions);
        setActiveSessionId(payload.activeSessionId);
      },
      onTransferProgress: (prog) => {
        setTransferProgress(prog);
      },
      onDragHover: (ev) => {
        setDragHovering(ev.hovering);
        setDragTargetPhys(ev.physicalId);
      },
      onFilesDropped: (ev) => {
        setDragHovering(false);
        void handleDropUploadRef.current(ev.paths, ev.physicalId);
      },
      onWindowDragHover: (hovering) => {
        setDragHovering(hovering);
      },
      onWindowFilesDropped: (paths) => {
        setDragHovering(false);
        void handleDropUploadRef.current(paths, null);
      },
    }).then((fn) => {
      if (alive) unsub = fn;
      else fn();
    });

    return () => {
      alive = false;
      unsub?.();
    };
  }, [runScan, showToast]);

  // Lazy-load Files or Doctor when switching to those tabs (never loop on errors)
  useEffect(() => {
    if (tab === "files" && !fileOverview && !fileLoading && !fileError && devices.length > 0) {
      void loadFiles(fileDeviceKey, config.file_bridge_transport, false);
    }
    if (tab === "doctor" && !doctorSummary && !doctorLoading && !doctorAttempted) {
      void runDoctor();
    }
  }, [
    tab,
    fileOverview,
    fileLoading,
    fileError,
    devices.length,
    fileDeviceKey,
    config.file_bridge_transport,
    doctorSummary,
    doctorLoading,
    doctorAttempted,
    loadFiles,
    runDoctor,
  ]);

  // Global keyboard shortcuts (Ctrl+1..4 tabs, F5 / Ctrl+R rescan)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) {
        e.preventDefault();
        if (tab === "files") {
          void loadFiles(fileDeviceKey, config.file_bridge_transport, true);
        } else if (tab === "doctor") {
          void runDoctor();
        } else {
          void runScan();
        }
      } else if (e.ctrlKey || e.metaKey) {
        if (e.key === "1") setTab("devices");
        else if (e.key === "2") setTab("files");
        else if (e.key === "3") setTab("doctor");
        else if (e.key === "4") setTab("settings");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [config.file_bridge_transport, fileDeviceKey, loadFiles, runDoctor, runScan, tab]);

  // Save config patch immediately
  const updateConfig = useCallback(
    async (patch: Partial<IdockConfig>) => {
      const next = { ...config, ...patch };
      setConfig(next);
      if (!isTauriEnv()) return;
      try {
        const saved = await api.saveConfig(next);
        setConfig(saved);
      } catch (e) {
        showToast(String(e), true);
      }
    },
    [config, showToast],
  );

  const handleRefreshAudioDevices = useCallback(async () => {
    if (!isTauriEnv()) {
      showToast(strings.toastAudioDevicesRefreshed(audioDevices.length), false, 2200);
      return;
    }
    try {
      const list = await api.listAudioDevices();
      setAudioDevices(list);
      showToast(strings.toastAudioDevicesRefreshed(list.length), false, 2200);
    } catch (e) {
      showToast(String(e), true);
    }
  }, [audioDevices.length, showToast, strings]);

  const handleResetConfig = useCallback(async () => {
    if (!isTauriEnv()) {
      setConfig(DEFAULT_CONFIG);
      return;
    }
    try {
      const def = await api.resetConfig();
      setConfig(def);
      showToast(strings.toastResetDone);
    } catch (e) {
      showToast(String(e), true);
    }
  }, [showToast, strings.toastResetDone]);

  // Mirroring actions (single-active-session auto-switch with global transition lock)
  const handleConnectDevice = useCallback(
    async (dev: MergedDevice, preferConn: "usb" | "wifi") => {
      if (connectingKey !== null) return;
      const alreadyLive = sessions.find(
        (s) => !s.isAirplay && (s.physicalId === dev.physicalId || s.udid === dev.udid),
      );
      if (alreadyLive) {
        await api.focusSession(alreadyLive.sessionId);
        return;
      }
      const switching = sessions.length > 0;
      setIsSwitchingDevice(switching);
      setConnectingKey(dev.physicalId);
      setConnectError(null);
      try {
        const transportId =
          preferConn === "wifi"
            ? (dev.wifiTransportId ?? dev.usbTransportId ?? dev.udid)
            : (dev.usbTransportId ?? dev.wifiTransportId ?? dev.udid);
        const payload = await api.startMirror({
          kind: "device",
          udid: dev.udid,
          platform: dev.platform,
          physicalId: dev.physicalId,
          transportId,
          connection: preferConn,
          ip: dev.wifiIp,
        });
        setSessions(payload.sessions);
        setActiveSessionId(payload.activeSessionId);
      } catch (err) {
        const res = err as ActionResult | string;
        if (typeof res === "object" && res?.error) {
          setConnectError(res.error);
        } else {
          showToast(String(err), true);
        }
      } finally {
        setConnectingKey(null);
        setIsSwitchingDevice(false);
      }
    },
    [connectingKey, sessions, showToast],
  );

  const handleStartAirPlay = useCallback(async () => {
    const existing = sessions.find((s) => s.isAirplay);
    if (existing) {
      await api.focusSession(existing.sessionId);
      return;
    }
    if (connectingKey !== null) return;
    const switching = sessions.length > 0;
    setIsSwitchingDevice(switching);
    setConnectingKey("airplay");
    setConnectError(null);
    try {
      const payload = await api.startMirror({ kind: "airplay" });
      setSessions(payload.sessions);
      setActiveSessionId(payload.activeSessionId);
    } catch (err) {
      const res = err as ActionResult | string;
      if (typeof res === "object" && res?.error) {
        setConnectError(res.error);
      } else {
        showToast(String(err), true);
      }
    } finally {
      setConnectingKey(null);
      setIsSwitchingDevice(false);
    }
  }, [connectingKey, sessions, showToast]);

  const handleFocusSession = useCallback(
    async (sessionId: number) => {
      try {
        await api.focusSession(sessionId);
        showToast(strings.toastWindowFocused, false, 1800);
      } catch (e) {
        showToast(String(e), true);
      }
    },
    [showToast, strings.toastWindowFocused],
  );

  const handleStopSession = useCallback(
    async (sessionId: number) => {
      try {
        const payload = await api.stopMirror(sessionId);
        setSessions(payload.sessions);
        setActiveSessionId(payload.activeSessionId);
      } catch (e) {
        showToast(String(e), true);
      }
    },
    [showToast],
  );

  const runSetupAction = useCallback(
    async (
      name: string,
      fn: () => Promise<ActionResult>,
      rescanAfter = true,
      startToast?: string,
    ) => {
      setBusyAction(name);
      setConnectError(null);
      if (startToast) {
        showToast(startToast, false, 10000);
      }
      try {
        const res = await fn();
        if (res.ok) {
          setConnectError(null);
          showToast(res.message, false, 4500);
          if (rescanAfter) {
            await runScan();
          }
        } else {
          if (res.error) {
            setConnectError(res.error);
          } else {
            setConnectError({
              code: "SETUP",
              title: strings.btnEnableWifi,
              message: res.message,
              action: "none",
              actionLabel: null,
            });
          }
          showToast(res.error?.title ?? res.message, true, 5500);
        }
      } catch (e) {
        const msg = String(e);
        setConnectError({
          code: "SETUP",
          title: strings.btnEnableWifi,
          message: msg,
          action: "none",
          actionLabel: null,
        });
        showToast(msg, true, 5500);
      } finally {
        setBusyAction(null);
      }
    },
    [runScan, showToast, strings.btnEnableWifi],
  );

  const handleErrorAction = useCallback(
    (err: LocalizedError) => {
      setConnectError(null);
      switch (err.action) {
        case "open_air_play":
          void handleStartAirPlay();
          break;
        case "open_doctor":
          setTab("doctor");
          void runDoctor();
          break;
        case "reveal_developer_mode":
          void runSetupAction("devmode", () => api.revealDeveloperMode(), false);
          break;
        case "mount_ddi":
          void runSetupAction("ddi", () => api.mountDdi(), true);
          break;
        case "wifi_pair":
          void runSetupAction("wifipair", () => api.wifiPair(), true);
          break;
        case "rescan_devices":
          void runScan();
          break;
        default:
          break;
      }
    },
    [handleStartAirPlay, runDoctor, runScan, runSetupAction],
  );

  // Sync window maximized state on mount & resize (handles snap/maximize/restore)
  useEffect(() => {
    if (!isTauriEnv()) return;
    let active = true;
    const syncMax = () => {
      void isWindowMaximized()
        .then((m) => {
          if (active) setIsMaximized(m);
        })
        .catch(() => {});
    };
    syncMax();
    let unlisten: (() => void) | null = null;
    void listenWindowResized(syncMax).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const handleToggleMaximize = useCallback(async () => {
    if (!isTauriEnv()) {
      setIsMaximized((prev) => !prev);
      return;
    }
    try {
      const next = await toggleMaximizeWindow();
      setIsMaximized(next);
    } catch (e) {
      showToast(String(e), true);
    }
  }, [showToast]);

  const toggleMiniMode = useCallback(async () => {
    const next = !miniMode;
    if (next) setIsMaximized(false);
    setMiniMode(next);
    if (isTauriEnv()) {
      await api.setMiniMode(next);
    }
  }, [miniMode]);

  // Quick control wrappers for active session
  const handlePhoneButton = useCallback(
    (btn: HardwareButton) => {
      if (!activeSession) return;
      void api.phoneButton(activeSession.sessionId, btn);
    },
    [activeSession],
  );

  const handleScreenshot = useCallback(async () => {
    if (!activeSession) return;
    try {
      const saved = await api.phoneScreenshot(activeSession.sessionId);
      if (saved) {
        showToast(strings.toastScreenshotSaved(basenameOf(saved)));
      } else {
        showToast(strings.toastNoFrameForShot, true);
      }
    } catch (e) {
      showToast(String(e), true);
    }
  }, [activeSession, showToast, strings]);

  const handleRotate = useCallback(() => {
    if (!activeSession) return;
    void api.phoneRotate(activeSession.sessionId);
  }, [activeSession]);

  const handleToggleTop = useCallback(() => {
    if (!activeSession) return;
    void api.phoneToggleTop(activeSession.sessionId);
  }, [activeSession]);

  const handleScale = useCallback(
    (delta: number) => {
      if (!activeSession) return;
      void api.phoneScale(activeSession.sessionId, delta);
    },
    [activeSession],
  );

  const handleAudioChange = useCallback(
    async (audio: AudioStatePayload) => {
      if (!activeSession) return;
      try {
        const payload = await api.setSessionAudio(activeSession.sessionId, audio);
        setSessions(payload.sessions);
      } catch (e) {
        showToast(String(e), true);
      }
    },
    [activeSession, showToast],
  );

  // File Bridge handlers
  const handleExportMedia = useCallback(
    async (items: MediaItem[], skipExisting: boolean) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.exportDcimMedia(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode: config.file_bridge_transport,
          },
          items,
          skipExisting,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
        // Refresh local exported markers
        const exported = await api.listLocalExportedFiles();
        setFileOverview((prev) => (prev ? { ...prev, localExportedFiles: exported } : prev));
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [config.file_bridge_transport, fileOverview, showToast],
  );

  const handleUploadFiles = useCallback(
    async (bundleId: string, appName: string, remoteDir: string, paths: string[]) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.uploadFiles(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode: config.file_bridge_transport,
          },
          bundleId,
          appName,
          remoteDir,
          paths,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
        setAppDirRefreshTick((t) => t + 1);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [config.file_bridge_transport, fileOverview, showToast],
  );

  const handleDownloadAppFile = useCallback(
    async (bundleId: string, remotePath: string, sizeBytes: number) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.downloadAppFile(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode: config.file_bridge_transport,
          },
          bundleId,
          remotePath,
          sizeBytes,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [config.file_bridge_transport, fileOverview, showToast],
  );

  const handleApplyDoctorFix = useCallback(
    async (action: FixAction) => {
      setFixingId(action.id);
      try {
        const res = await api.applyDoctorFix(action);
        showToast(res.message, !res.ok);
        await runDoctor();
      } catch (e) {
        showToast(String(e), true);
      } finally {
        setFixingId(null);
      }
    },
    [runDoctor, showToast],
  );

  const dropDeviceName =
    devices.find((d) => d.physicalId === (dragTargetPhys ?? fileDeviceKey))?.name ??
    fileOverview?.target.displayName ??
    devices[0]?.name ??
    "";

  if (miniMode) {
    return (
      <MotionConfig reducedMotion="user">
        <div className="h-full w-full p-1">
          <MiniBar
            sessions={sessions}
            activeSession={activeSession}
            toast={toast}
            strings={strings}
            onExpand={() => void toggleMiniMode()}
            onSelectSession={(id) => void api.selectActiveSession(id)}
            onButton={handlePhoneButton}
            onRotate={handleRotate}
            onScreenshot={() => void handleScreenshot()}
            onToggleTop={handleToggleTop}
            onToggleMute={() => {
              if (!activeSession) return;
              void handleAudioChange({
                enabled: activeSession.audioEnabled,
                volume: activeSession.audioVolume,
                muted: !activeSession.audioMuted,
                deviceName: null,
                autoMuteIphoneOnConnect: config.auto_mute_iphone_on_connect,
              });
            }}
          />
        </div>
      </MotionConfig>
    );
  }

  return (
    <MotionConfig reducedMotion="user">
      <div className={`h-full w-full ${isMaximized ? "p-0" : "p-1"}`}>
        <WindowShell
          sessions={sessions}
          activeSession={activeSession}
          scanning={scanning}
          connecting={connectingKey !== null}
          switching={isSwitchingDevice}
          isMaximized={isMaximized}
          toast={toast}
          strings={strings}
          onRescan={() => {
            if (tab === "files") {
              void loadFiles(fileDeviceKey, config.file_bridge_transport, true);
            } else if (tab === "doctor") {
              void runDoctor();
            } else {
              void runScan();
            }
          }}
          onMiniMode={() => void toggleMiniMode()}
          onToggleMaximize={() => void handleToggleMaximize()}
          onIslandClick={() => {
            if (activeSession) {
              void handleFocusSession(activeSession.sessionId);
            } else {
              void runScan();
            }
          }}
          footer={
            <FloatingTabBar
              activeTab={tab}
              onSelect={setTab}
              strings={strings}
              doctorIssues={doctorSummary?.failCount ?? 0}
            />
          }
          overlay={
            <AirDropOverlay
              visible={dragHovering}
              deviceName={dropDeviceName}
              strings={strings}
            />
          }
        >
          <AnimatePresence mode="wait" initial={false}>
            {tab === "devices" && (
              <motion.div
                key="tab-devices"
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={EASE_APPLE}
                className="mx-auto w-full max-w-[720px]"
              >
                <DevicesView
                  devices={devices}
                  sessions={sessions}
                  activeSession={activeSession}
                  scanning={scanning}
                  connectingKey={connectingKey}
                  isSwitching={isSwitchingDevice}
                  busyAction={busyAction}
                  connectError={connectError}
                  audioOutputDevice={config.audio_output_device}
                  autoMutePhoneOnConnect={config.auto_mute_iphone_on_connect}
                  strings={strings}
                  onRescan={() => void runScan()}
                  onConnectDevice={(d, c) => void handleConnectDevice(d, c)}
                  onStartAirPlay={() => void handleStartAirPlay()}
                  onStopSession={(id) => void handleStopSession(id)}
                  onFocusSession={(id) => void handleFocusSession(id)}
                  onSelectSession={(id) => void api.selectActiveSession(id)}
                  onRetryWifi={(id) => void api.retryWifiNow(id)}
                  onMountDdi={() => void runSetupAction("ddi", () => api.mountDdi(), true)}
                  onWifiPair={() => void runSetupAction("wifipair", () => api.wifiPair(), true)}
                  onRevealDevMode={() =>
                    void runSetupAction("devmode", () => api.revealDeveloperMode(), false)
                  }
                  onAndroidEnableWifi={(serial, deviceName) =>
                    void runSetupAction(
                      `androidwifi:${serial}`,
                      () => api.androidEnableWifi(serial),
                      true,
                      strings.toastEnablingWifi(deviceName),
                    )
                  }
                  onButton={handlePhoneButton}
                  onRotate={handleRotate}
                  onScreenshot={() => void handleScreenshot()}
                  onToggleTop={handleToggleTop}
                  onScale={handleScale}
                  onAudioChange={(a) => void handleAudioChange(a)}
                  onDismissError={() => setConnectError(null)}
                  onErrorAction={handleErrorAction}
                />
              </motion.div>
            )}

            {tab === "files" && (
              <motion.div
                key="tab-files"
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={EASE_APPLE}
              >
                <FilesView
                  devices={devices}
                  selectedDeviceKey={fileDeviceKey}
                  onSelectDeviceKey={(key) => {
                    setFileDeviceKey(key);
                    void loadFiles(key, config.file_bridge_transport, false);
                  }}
                  transportMode={config.file_bridge_transport}
                  onChangeTransportMode={(mode) => {
                    void updateConfig({ file_bridge_transport: mode });
                    void loadFiles(fileDeviceKey, mode, true);
                  }}
                  mediaViewMode={config.file_bridge_media_view}
                  onChangeMediaViewMode={(mode: MediaViewMode) => {
                    void updateConfig({ file_bridge_media_view: mode });
                  }}
                  exportDir={exportDir}
                  onExportDirChanged={(dir) => setExportDir(dir)}
                  overviewData={fileOverview}
                  loading={fileLoading}
                  error={fileError}
                  onRefresh={(inv) =>
                    void loadFiles(fileDeviceKey, config.file_bridge_transport, inv)
                  }
                  transferProgress={transferProgress}
                  transferSummary={transferSummary}
                  onDismissSummary={() => setTransferSummary(null)}
                  onExportMedia={(items, skip) => void handleExportMedia(items, skip)}
                  onUploadFiles={(b, name, dir, paths) =>
                    void handleUploadFiles(b, name, dir, paths)
                  }
                  onDownloadAppFile={(b, path, size) =>
                    void handleDownloadAppFile(b, path, size)
                  }
                  onShowToast={showToast}
                  strings={strings}
                  appDirRefreshTick={appDirRefreshTick}
                />
              </motion.div>
            )}

            {tab === "doctor" && (
              <motion.div
                key="tab-doctor"
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={EASE_APPLE}
                className="mx-auto w-full max-w-[720px]"
              >
                <DoctorView
                  summary={doctorSummary}
                  devices={devices}
                  loading={doctorLoading}
                  fixingId={fixingId}
                  lang={lang}
                  strings={strings}
                  onRunDoctor={() => void runDoctor()}
                  onApplyFix={(a) => void handleApplyDoctorFix(a)}
                />
              </motion.div>
            )}

            {tab === "settings" && (
              <motion.div
                key="tab-settings"
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={EASE_APPLE}
                className="mx-auto w-full max-w-[720px]"
              >
                <SettingsView
                  config={config}
                  audioDevices={audioDevices}
                  version={version}
                  strings={strings}
                  onUpdateConfig={(patch) => void updateConfig(patch)}
                  onRefreshAudioDevices={handleRefreshAudioDevices}
                  onResetConfig={() => void handleResetConfig()}
                />
              </motion.div>
            )}
          </AnimatePresence>
        </WindowShell>
      </div>
    </MotionConfig>
  );
}
