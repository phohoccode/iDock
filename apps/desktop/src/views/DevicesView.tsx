import { AlertTriangle, HelpCircle, RefreshCw, Smartphone, X } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import type { UiStrings } from "../lib/i18n";
import { EASE_APPLE } from "../lib/motion";
import type {
  AudioStatePayload,
  HardwareButton,
  LiveSession,
  LocalizedError,
  MergedDevice,
} from "../lib/types";
import { AirPlayCard } from "./devices/AirPlayCard";
import { AudioControlCard } from "./devices/AudioControlCard";
import { DeviceCard } from "./devices/DeviceCard";
import { QuickControlsGrid } from "./devices/QuickControlsGrid";

interface DevicesViewProps {
  devices: MergedDevice[];
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  scanning: boolean;
  connectingKey: string | null;
  isSwitching?: boolean;
  busyAction: string | null;
  connectError: LocalizedError | null;
  audioOutputDevice: string | null;
  autoMutePhoneOnConnect: boolean;
  strings: UiStrings;
  onRescan: () => void;
  onConnectDevice: (device: MergedDevice, preferConn: "usb" | "wifi") => void;
  onStartAirPlay: () => void;
  onStopSession: (sessionId: number) => void;
  onFocusSession: (sessionId: number) => void;
  onSelectSession: (sessionId: number) => void;
  onRetryWifi: (sessionId: number) => void;
  onMountDdi: () => void;
  onWifiPair: () => void;
  onRevealDevMode: () => void;
  onAndroidEnableWifi: (serial: string, deviceName: string) => void;
  onButton: (button: HardwareButton) => void;
  onRotate: () => void;
  onScreenshot: () => void;
  onToggleTop: () => void;
  onScale: (delta: number) => void;
  onAudioChange: (audio: AudioStatePayload) => void;
  onDismissError: () => void;
  onErrorAction: (err: LocalizedError) => void;
  onOpenUsbGuide: () => void;
}

export function DevicesView({
  devices,
  sessions,
  activeSession,
  scanning,
  connectingKey,
  isSwitching = false,
  busyAction,
  connectError,
  audioOutputDevice,
  autoMutePhoneOnConnect,
  strings,
  onRescan,
  onConnectDevice,
  onStartAirPlay,
  onStopSession,
  onFocusSession,
  onSelectSession,
  onRetryWifi,
  onMountDdi,
  onWifiPair,
  onRevealDevMode,
  onAndroidEnableWifi,
  onButton,
  onRotate,
  onScreenshot,
  onToggleTop,
  onScale,
  onAudioChange,
  onDismissError,
  onErrorAction,
  onOpenUsbGuide,
}: DevicesViewProps) {
  const findSessionForDevice = (dev: MergedDevice) =>
    sessions.find(
      (s) => !s.isAirplay && (s.physicalId === dev.physicalId || s.udid === dev.udid),
    );

  const airplaySession = sessions.find((s) => s.isAirplay) ?? null;
  const isAirplayConnecting = connectingKey === "airplay";
  const anyConnecting = connectingKey !== null;
  const hasAnyActiveSession = sessions.length > 0;

  return (
    <div className="space-y-4">
      {/* Inline Localized Error Banner */}
      <AnimatePresence>
        {connectError && (
          <motion.div
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={EASE_APPLE}
            className="rounded-[16px] p-3.5"
            style={{
              backgroundColor: "var(--red-soft)",
              border: "1px solid var(--red-border)",
            }}
          >
            <div className="flex items-start gap-2.5">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" style={{ color: "var(--red)" }} />
              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[13px] font-semibold" style={{ color: "var(--red)" }}>
                    {connectError.title}{" "}
                    <span className="font-mono text-[11px] opacity-75">[{connectError.code}]</span>
                  </span>
                  <button
                    type="button"
                    onClick={onDismissError}
                    className="cursor-pointer rounded-full p-1 opacity-70 transition-opacity hover:opacity-100"
                    style={{ color: "var(--red)" }}
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
                <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-primary)] opacity-90">
                  {connectError.message}
                </p>
                {connectError.actionLabel && (
                  <div className="mt-2.5">
                    <IosButton
                      variant="danger"
                      size="xs"
                      onClick={() => onErrorAction(connectError)}
                    >
                      {connectError.actionLabel}
                    </IosButton>
                  </div>
                )}
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Devices Section */}
      <section>
        <SectionHeader
          title={strings.sectionDevices}
          right={
            devices.length > 0 && (
              <span className="text-[11px] font-semibold tabular-nums text-[var(--text-tertiary)]">
                {devices.length}
              </span>
            )
          }
        />

        {devices.length === 0 ? (
          <GlassCard className="flex flex-col items-center py-8 text-center">
            <div
              className="mb-3 flex h-11 w-11 items-center justify-center rounded-2xl"
              style={{
                backgroundColor: "var(--accent-soft)",
                color: "var(--accent)",
              }}
            >
              <Smartphone className="h-5 w-5" />
            </div>
            <h3 className="text-[14.5px] font-semibold text-[var(--text-primary)]">
              {strings.emptyNoDeviceTitle}
            </h3>
            <p className="mt-1.5 max-w-[330px] text-[12px] leading-relaxed text-[var(--text-secondary)]">
              {strings.emptyNoDeviceDesc}
            </p>
            <div className="mt-4 flex flex-col items-center gap-2">
              <IosButton variant="primary" size="sm" onClick={onRescan} disabled={scanning}>
                <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
                {strings.btnRescan}
              </IosButton>
              <button
                type="button"
                onClick={onOpenUsbGuide}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-full px-2.5 py-1 text-[11.5px] font-medium text-[var(--accent)] transition-opacity hover:opacity-80"
              >
                <HelpCircle className="h-3.5 w-3.5" />
                <span>{strings.btnUsbNotShowing}</span>
              </button>
            </div>
          </GlassCard>
        ) : (
          <div className="space-y-2.5">
            {devices.map((dev) => (
              <DeviceCard
                key={`${dev.platform}-${dev.physicalId}`}
                dev={dev}
                live={findSessionForDevice(dev)}
                isConnecting={connectingKey === dev.physicalId}
                isSwitching={isSwitching}
                anyConnecting={anyConnecting}
                hasAnyActiveSession={hasAnyActiveSession}
                busyAction={busyAction}
                strings={strings}
                onConnectDevice={onConnectDevice}
                onStopSession={onStopSession}
                onFocusSession={onFocusSession}
                onMountDdi={onMountDdi}
                onWifiPair={onWifiPair}
                onRevealDevMode={onRevealDevMode}
                onAndroidEnableWifi={onAndroidEnableWifi}
              />
            ))}
            <div className="flex justify-end pt-0.5">
              <button
                type="button"
                onClick={onOpenUsbGuide}
                className="inline-flex cursor-pointer items-center gap-1 text-[11px] font-medium text-[var(--text-tertiary)] transition-colors hover:text-[var(--accent)]"
              >
                <HelpCircle className="h-3 w-3" />
                <span>{strings.btnUsbHelpInline}</span>
              </button>
            </div>
          </div>
        )}
      </section>

      {/* Active Session Quick Controls + Audio */}
      <AnimatePresence>
        {activeSession && (
          <motion.div
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 8 }}
            transition={EASE_APPLE}
            className="space-y-4"
          >
            <QuickControlsGrid
              sessions={sessions}
              activeSession={activeSession}
              strings={strings}
              onSelectSession={onSelectSession}
              onRetryWifi={onRetryWifi}
              onButton={onButton}
              onRotate={onRotate}
              onScreenshot={onScreenshot}
              onToggleTop={onToggleTop}
              onScale={onScale}
            />

            {activeSession.hasAudioCtrl && (
              <AudioControlCard
                activeSession={activeSession}
                audioOutputDevice={audioOutputDevice}
                autoMutePhoneOnConnect={autoMutePhoneOnConnect}
                strings={strings}
                onAudioChange={onAudioChange}
              />
            )}
          </motion.div>
        )}
      </AnimatePresence>

      {/* AirPlay Card — Live Singleton State */}
      <AirPlayCard
        airplaySession={airplaySession}
        isAirplayConnecting={isAirplayConnecting}
        isSwitching={isSwitching}
        anyConnecting={anyConnecting}
        hasAnyActiveSession={hasAnyActiveSession}
        strings={strings}
        onStartAirPlay={onStartAirPlay}
        onFocusSession={onFocusSession}
        onStopSession={onStopSession}
      />
    </div>
  );
}
