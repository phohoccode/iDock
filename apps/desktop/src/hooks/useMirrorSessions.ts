import { useCallback, useMemo, useState } from "react";
import { basenameOf } from "../lib/format";
import type { UiStrings } from "../lib/i18n";
import { api } from "../lib/tauri";
import type {
  ActionResult,
  AudioStatePayload,
  HardwareButton,
  HubTab,
  LiveSession,
  LocalizedError,
  MergedDevice,
} from "../lib/types";

interface UseMirrorSessionsParams {
  strings: UiStrings;
  showToast: (text: string, isError?: boolean, durationMs?: number) => void;
  runScan: () => Promise<void>;
  runDoctor: () => Promise<void>;
  onSelectTab: (tab: HubTab) => void;
}

export function useMirrorSessions({
  strings,
  showToast,
  runScan,
  runDoctor,
  onSelectTab,
}: UseMirrorSessionsParams) {
  const [sessions, setSessions] = useState<LiveSession[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<number | null>(null);
  const [connectingKey, setConnectingKey] = useState<string | null>(null);
  const [isSwitchingDevice, setIsSwitchingDevice] = useState(false);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [connectError, setConnectError] = useState<LocalizedError | null>(null);

  const activeSession = useMemo(
    () =>
      sessions.find((s) => s.sessionId === activeSessionId) ??
      (sessions.length > 0 ? sessions[0] : null),
    [sessions, activeSessionId],
  );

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
        if (payload.notice) {
          showToast(payload.notice, false, 6500);
        }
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
        if (payload.notice) {
          showToast(payload.notice, false, 6500);
        }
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
          onSelectTab("doctor");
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
    [handleStartAirPlay, onSelectTab, runDoctor, runScan, runSetupAction],
  );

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

  return {
    sessions,
    setSessions,
    activeSessionId,
    setActiveSessionId,
    activeSession,
    connectingKey,
    isSwitchingDevice,
    busyAction,
    connectError,
    setConnectError,
    handleConnectDevice,
    handleStartAirPlay,
    handleFocusSession,
    handleStopSession,
    runSetupAction,
    handleErrorAction,
    handlePhoneButton,
    handleScreenshot,
    handleRotate,
    handleToggleTop,
    handleScale,
    handleAudioChange,
  };
}
