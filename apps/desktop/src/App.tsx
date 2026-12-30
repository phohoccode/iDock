import { AnimatePresence, MotionConfig, motion } from "motion/react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { AirDropOverlay } from "./components/apple/AirDropOverlay";
import { FloatingTabBar } from "./components/apple/FloatingTabBar";
import { MiniBar } from "./components/apple/MiniBar";
import { WindowShell } from "./components/apple/WindowShell";
import { useFileBridgeState } from "./hooks/useFileBridgeState";
import { useMirrorSessions } from "./hooks/useMirrorSessions";
import { useToast } from "./hooks/useToast";
import { useWindowState } from "./hooks/useWindowState";
import { DEFAULT_CONFIG, resolveLang } from "./lib/defaultConfig";
import { getStrings } from "./lib/i18n";
import { EASE_APPLE } from "./lib/motion";
import { api, isTauriEnv, subscribeEvents } from "./lib/tauri";
import type {
  DoctorSummary,
  FixAction,
  HubTab,
  IdockConfig,
  MediaViewMode,
  MergedDevice,
  ResolvedLanguage,
} from "./lib/types";
import { DevicesView } from "./views/DevicesView";
import { UsbTroubleshootModal } from "./views/devices/UsbTroubleshootModal";
import { DoctorView } from "./views/DoctorView";
import { FilesView } from "./views/FilesView";
import { SettingsView } from "./views/SettingsView";

export function App() {
  const [version, setVersion] = useState("0.8.0-beta.1");
  const [config, setConfig] = useState<IdockConfig>(DEFAULT_CONFIG);
  const [systemLang, setSystemLang] = useState<ResolvedLanguage>("vi");
  const [exportDir, setExportDir] = useState("");
  const [audioDevices, setAudioDevices] = useState<string[]>([]);
  const [devices, setDevices] = useState<MergedDevice[]>([]);
  const [tab, setTab] = useState<HubTab>("devices");
  const [scanning, setScanning] = useState(false);

  // Doctor tab state
  const [doctorSummary, setDoctorSummary] = useState<DoctorSummary | null>(null);
  const [doctorLoading, setDoctorLoading] = useState(false);
  const [doctorAttempted, setDoctorAttempted] = useState(false);
  const [fixingId, setFixingId] = useState<string | null>(null);
  const [usbGuideOpen, setUsbGuideOpen] = useState(false);

  const { toast, showToast } = useToast();
  const { miniMode, isMaximized, handleToggleMaximize, toggleMiniMode } = useWindowState(showToast);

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

  const mirror = useMirrorSessions({
    strings,
    showToast,
    runScan,
    runDoctor,
    onSelectTab: setTab,
  });

  const files = useFileBridgeState({
    transportMode: config.file_bridge_transport,
    strings,
    showToast,
    onSelectTab: setTab,
  });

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
        mirror.setSessions(boot.sessions);
        mirror.setActiveSessionId(boot.activeSessionId);
        void runScan();
      })
      .catch((e) => showToast(String(e), true));

    let unsub: (() => void) | null = null;
    void subscribeEvents({
      onSessions: (payload) => {
        mirror.setSessions(payload.sessions);
        mirror.setActiveSessionId(payload.activeSessionId);
      },
      onTransferProgress: (prog) => {
        files.setTransferProgress(prog);
      },
      onDragHover: (ev) => {
        files.setDragHovering(ev.hovering);
        files.setDragTargetPhys(ev.physicalId);
      },
      onFilesDropped: (ev) => {
        files.setDragHovering(false);
        void files.handleDropUploadRef.current(ev.paths, ev.physicalId);
      },
      onWindowDragHover: (hovering) => {
        files.setDragHovering(hovering);
      },
      onWindowFilesDropped: (paths) => {
        files.setDragHovering(false);
        void files.handleDropUploadRef.current(paths, null);
      },
    }).then((fn) => {
      if (alive) unsub = fn;
      else fn();
    });

    return () => {
      alive = false;
      unsub?.();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [runScan, showToast]);

  // Lazy-load Files or Doctor when switching to those tabs (never loop on errors)
  useEffect(() => {
    if (
      tab === "files" &&
      !files.fileOverview &&
      !files.fileLoading &&
      !files.fileError &&
      devices.length > 0
    ) {
      void files.loadFiles(files.fileDeviceKey, config.file_bridge_transport, false);
    }
    if (tab === "doctor" && !doctorSummary && !doctorLoading && !doctorAttempted) {
      void runDoctor();
    }
  }, [
    tab,
    files.fileOverview,
    files.fileLoading,
    files.fileError,
    files.fileDeviceKey,
    files.loadFiles,
    devices.length,
    config.file_bridge_transport,
    doctorSummary,
    doctorLoading,
    doctorAttempted,
    runDoctor,
  ]);

  // Global keyboard shortcuts (Ctrl+1..4 tabs, F5 / Ctrl+R rescan)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) {
        e.preventDefault();
        if (tab === "files") {
          void files.loadFiles(files.fileDeviceKey, config.file_bridge_transport, true);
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
  }, [config.file_bridge_transport, files.fileDeviceKey, files.loadFiles, runDoctor, runScan, tab]);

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
    devices.find((d) => d.physicalId === (files.dragTargetPhys ?? files.fileDeviceKey))?.name ??
    files.fileOverview?.target.displayName ??
    devices[0]?.name ??
    "";

  if (miniMode) {
    return (
      <MotionConfig reducedMotion="user">
        <div className="h-full w-full p-1">
          <MiniBar
            sessions={mirror.sessions}
            activeSession={mirror.activeSession}
            toast={toast}
            strings={strings}
            onExpand={() => void toggleMiniMode()}
            onSelectSession={(id) => void api.selectActiveSession(id)}
            onButton={mirror.handlePhoneButton}
            onRotate={mirror.handleRotate}
            onScreenshot={() => void mirror.handleScreenshot()}
            onToggleTop={mirror.handleToggleTop}
            onToggleMute={() => {
              if (!mirror.activeSession) return;
              void mirror.handleAudioChange({
                enabled: mirror.activeSession.audioEnabled,
                volume: mirror.activeSession.audioVolume,
                muted: !mirror.activeSession.audioMuted,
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
          sessions={mirror.sessions}
          activeSession={mirror.activeSession}
          scanning={scanning}
          connecting={mirror.connectingKey !== null}
          switching={mirror.isSwitchingDevice}
          isMaximized={isMaximized}
          toast={toast}
          strings={strings}
          onRescan={() => {
            if (tab === "files") {
              void files.loadFiles(files.fileDeviceKey, config.file_bridge_transport, true);
            } else if (tab === "doctor") {
              void runDoctor();
            } else {
              void runScan();
            }
          }}
          onMiniMode={() => void toggleMiniMode()}
          onToggleMaximize={() => void handleToggleMaximize()}
          onIslandClick={() => {
            if (mirror.activeSession) {
              void mirror.handleFocusSession(mirror.activeSession.sessionId);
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
            <>
              <AirDropOverlay
                visible={files.dragHovering}
                deviceName={dropDeviceName}
                strings={strings}
              />
              <UsbTroubleshootModal
                open={usbGuideOpen}
                lang={lang}
                strings={strings}
                onClose={() => setUsbGuideOpen(false)}
                onRescan={() => void runScan()}
                onOpenDoctor={() => {
                  setTab("doctor");
                  void runDoctor();
                }}
              />
            </>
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
                  sessions={mirror.sessions}
                  activeSession={mirror.activeSession}
                  scanning={scanning}
                  connectingKey={mirror.connectingKey}
                  isSwitching={mirror.isSwitchingDevice}
                  busyAction={mirror.busyAction}
                  connectError={mirror.connectError}
                  audioOutputDevice={config.audio_output_device}
                  autoMutePhoneOnConnect={config.auto_mute_iphone_on_connect}
                  strings={strings}
                  onRescan={() => void runScan()}
                  onConnectDevice={(d, c) => void mirror.handleConnectDevice(d, c)}
                  onStartAirPlay={() => void mirror.handleStartAirPlay()}
                  onStopSession={(id) => void mirror.handleStopSession(id)}
                  onFocusSession={(id) => void mirror.handleFocusSession(id)}
                  onSelectSession={(id) => void api.selectActiveSession(id)}
                  onRetryWifi={(id) => void api.retryWifiNow(id)}
                  onMountDdi={() => void mirror.runSetupAction("ddi", () => api.mountDdi(), true)}
                  onWifiPair={() =>
                    void mirror.runSetupAction("wifipair", () => api.wifiPair(), true)
                  }
                  onRevealDevMode={() =>
                    void mirror.runSetupAction("devmode", () => api.revealDeveloperMode(), false)
                  }
                  onAndroidEnableWifi={(serial, deviceName) =>
                    void mirror.runSetupAction(
                      `androidwifi:${serial}`,
                      () => api.androidEnableWifi(serial),
                      true,
                      strings.toastEnablingWifi(deviceName),
                    )
                  }
                  onButton={mirror.handlePhoneButton}
                  onRotate={mirror.handleRotate}
                  onScreenshot={() => void mirror.handleScreenshot()}
                  onToggleTop={mirror.handleToggleTop}
                  onScale={mirror.handleScale}
                  onAudioChange={(a) => void mirror.handleAudioChange(a)}
                  onDismissError={() => mirror.setConnectError(null)}
                  onErrorAction={mirror.handleErrorAction}
                  onOpenUsbGuide={() => setUsbGuideOpen(true)}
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
                  selectedDeviceKey={files.fileDeviceKey}
                  onSelectDeviceKey={(key) => {
                    files.setFileDeviceKey(key);
                    void files.loadFiles(key, config.file_bridge_transport, false);
                  }}
                  transportMode={config.file_bridge_transport}
                  onChangeTransportMode={(mode) => {
                    void updateConfig({ file_bridge_transport: mode });
                    void files.loadFiles(files.fileDeviceKey, mode, true);
                  }}
                  mediaViewMode={config.file_bridge_media_view}
                  onChangeMediaViewMode={(mode: MediaViewMode) => {
                    void updateConfig({ file_bridge_media_view: mode });
                  }}
                  exportDir={exportDir}
                  onExportDirChanged={(dir) => setExportDir(dir)}
                  overviewData={files.fileOverview}
                  loading={files.fileLoading}
                  error={files.fileError}
                  onRefresh={(inv) =>
                    void files.loadFiles(files.fileDeviceKey, config.file_bridge_transport, inv)
                  }
                  transferProgress={files.transferProgress}
                  transferSummary={files.transferSummary}
                  onDismissSummary={() => files.setTransferSummary(null)}
                  onExportMedia={(items, skip) => void files.handleExportMedia(items, skip)}
                  onUploadFiles={(b, name, dir, paths) =>
                    void files.handleUploadFiles(b, name, dir, paths)
                  }
                  onDownloadAppFile={(b, path, size) =>
                    void files.handleDownloadAppFile(b, path, size)
                  }
                  onShowToast={showToast}
                  strings={strings}
                  appDirRefreshTick={files.appDirRefreshTick}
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
                  onOpenUsbGuide={() => setUsbGuideOpen(true)}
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
