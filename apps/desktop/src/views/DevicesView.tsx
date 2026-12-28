import {
  AlertTriangle,
  ArrowLeft,
  Bell,
  Camera,
  Cast,
  Eye,
  Home,
  LayoutGrid,
  Loader2,
  Lock,
  Pin,
  Power,
  RefreshCw,
  RotateCw,
  Smartphone,
  Square,
  Usb,
  Volume1,
  Volume2,
  VolumeX,
  Wifi,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import type { UiStrings } from "../lib/i18n";
import { EASE_APPLE, SPRING_SNAPPY } from "../lib/motion";
import type {
  AudioStatePayload,
  HardwareButton,
  LiveSession,
  LocalizedError,
  MergedDevice,
} from "../lib/types";
import { BatteryPill, DeviceGlyph } from "../components/apple/DeviceGlyph";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSwitch } from "../components/apple/IosSwitch";

interface DevicesViewProps {
  devices: MergedDevice[];
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  scanning: boolean;
  connectingKey: string | null;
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
  onAndroidEnableWifi: (serial: string) => void;
  onButton: (button: HardwareButton) => void;
  onRotate: () => void;
  onScreenshot: () => void;
  onToggleTop: () => void;
  onScale: (delta: number) => void;
  onAudioChange: (audio: AudioStatePayload) => void;
  onDismissError: () => void;
  onErrorAction: (err: LocalizedError) => void;
}

export function DevicesView({
  devices,
  sessions,
  activeSession,
  scanning,
  connectingKey,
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
}: DevicesViewProps) {
  const findSessionForDevice = (dev: MergedDevice) =>
    sessions.find((s) => s.physicalId === dev.physicalId || s.udid === dev.udid);

  return (
    <div className="space-y-4 pb-2">
      {/* Inline Localized Error Banner */}
      <AnimatePresence>
        {connectError && (
          <motion.div
            initial={{ opacity: 0, y: -8, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -8, scale: 0.98 }}
            transition={EASE_APPLE}
            className="rounded-[20px] p-3.5"
            style={{
              backgroundColor: "var(--red-soft)",
              border: "1px solid var(--red-border)",
            }}
          >
            <div className="flex items-start gap-2.5">
              <AlertTriangle
                className="mt-0.5 h-4 w-4 shrink-0"
                style={{ color: "var(--red)" }}
              />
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
              <span className="text-[11px] font-medium tabular-nums text-[var(--text-tertiary)]">
                {devices.length}
              </span>
            )
          }
        />

        {devices.length === 0 ? (
          <GlassCard className="flex flex-col items-center py-8 text-center">
            <div
              className="mb-3.5 flex h-12 w-12 items-center justify-center rounded-2xl"
              style={{
                backgroundColor: "var(--accent-soft)",
                color: "var(--accent)",
              }}
            >
              <Smartphone className="h-6 w-6" />
            </div>
            <h3 className="text-[15px] font-semibold text-[var(--text-primary)]">
              {strings.emptyNoDeviceTitle}
            </h3>
            <p className="mt-1.5 max-w-[330px] text-[12.5px] leading-relaxed text-[var(--text-secondary)]">
              {strings.emptyNoDeviceDesc}
            </p>
            <div className="mt-4">
              <IosButton variant="primary" size="sm" onClick={onRescan} disabled={scanning}>
                <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
                {strings.btnRescan}
              </IosButton>
            </div>
          </GlassCard>
        ) : (
          <div className="space-y-2.5">
            {devices.map((dev) => {
              const live = findSessionForDevice(dev);
              const isConnecting = connectingKey === dev.physicalId;
              const isIos = dev.platform === "ios";
              const preferConn: "usb" | "wifi" = dev.hasUsb ? "usb" : "wifi";
              const needsDevMode = isIos && dev.hasUsb && dev.developerMode === false;
              const needsDdi = isIos && dev.hasUsb && dev.developerMode !== false && !dev.ddiMounted;
              const canPairWifi = isIos && dev.hasUsb && !dev.wifiPaired;
              const canEnableAndroidWifi =
                !isIos && dev.hasUsb && !dev.hasWifi && !dev.androidUnauthorized;

              return (
                <motion.div key={`${dev.platform}-${dev.physicalId}`} layout transition={EASE_APPLE}>
                  <GlassCard className="p-3.5">
                    <div className="flex items-center gap-3.5">
                      <DeviceGlyph platform={dev.platform} active={Boolean(live)} />

                      <div className="min-w-0 flex-1">
                        <div className="flex items-center gap-2">
                          <span className="truncate text-[14.5px] font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
                            {dev.name}
                          </span>
                          {dev.batteryPercent !== null && (
                            <BatteryPill percent={dev.batteryPercent} />
                          )}
                        </div>
                        <div className="mt-0.5 truncate text-[12px] text-[var(--text-secondary)]">
                          {dev.osSubtitle}
                        </div>

                        {/* Status Badges */}
                        <div className="mt-2 flex flex-wrap items-center gap-1.5">
                          <span
                            className="inline-flex items-center rounded-full px-2 py-0.5 text-[10.5px] font-semibold"
                            style={{
                              backgroundColor: isIos ? "var(--accent-soft)" : "var(--green-soft)",
                              color: isIos ? "var(--accent)" : "var(--green)",
                              border: `1px solid ${isIos ? "var(--accent-border)" : "var(--green-border)"}`,
                            }}
                          >
                            {isIos ? "iOS" : "Android"}
                          </span>

                          {dev.hasUsb && (
                            <span
                              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-medium"
                              style={{
                                backgroundColor: "var(--surface-subtle)",
                                color: "var(--text-secondary)",
                                border: "1px solid var(--card-border)",
                              }}
                            >
                              <Usb className="h-2.5 w-2.5" />
                              {strings.badgeUsb}
                            </span>
                          )}

                          {dev.hasWifi && (
                            <span
                              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-medium"
                              style={{
                                backgroundColor: "var(--green-soft)",
                                color: "var(--green)",
                                border: "1px solid var(--green-border)",
                              }}
                            >
                              <Wifi className="h-2.5 w-2.5" />
                              {strings.badgeWifi}
                            </span>
                          )}

                          {live && (
                            <span
                              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-semibold tabular-nums"
                              style={{
                                backgroundColor: "var(--green-soft)",
                                color: "var(--green)",
                              }}
                            >
                              <span className="h-1.5 w-1.5 rounded-full bg-[var(--green)]" />
                              {strings.badgeMirroring} · {live.fps} FPS
                            </span>
                          )}

                          {dev.androidUnauthorized && (
                            <span
                              className="inline-flex items-center rounded-full px-2 py-0.5 text-[10.5px] font-semibold"
                              style={{
                                backgroundColor: "var(--amber-soft)",
                                color: "var(--amber)",
                              }}
                            >
                              {strings.badgeUnauthorized}
                            </span>
                          )}
                        </div>
                      </div>

                      {/* Primary Action */}
                      <div className="flex shrink-0 flex-col items-end gap-1.5">
                        {live ? (
                          <div className="flex items-center gap-1.5">
                            <IosButton
                              variant="tinted"
                              size="xs"
                              title={strings.btnShowWindow}
                              onClick={() => onFocusSession(live.sessionId)}
                            >
                              <Eye className="h-3.5 w-3.5" />
                            </IosButton>
                            <IosButton
                              variant="danger"
                              size="xs"
                              onClick={() => onStopSession(live.sessionId)}
                            >
                              <Square className="h-3 w-3 fill-current" />
                              {strings.btnDisconnect}
                            </IosButton>
                          </div>
                        ) : (
                          <IosButton
                            variant="primary"
                            size="sm"
                            disabled={isConnecting || dev.androidUnauthorized}
                            onClick={() => onConnectDevice(dev, preferConn)}
                          >
                            {isConnecting && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                            {isConnecting ? strings.btnConnecting : strings.btnConnect}
                          </IosButton>
                        )}

                        {!live && dev.hasUsb && dev.hasWifi && (
                          <button
                            type="button"
                            disabled={isConnecting}
                            onClick={() => onConnectDevice(dev, "wifi")}
                            className="cursor-pointer text-[11px] font-medium text-[var(--accent)] hover:underline disabled:opacity-45"
                          >
                            {strings.badgeWifi}
                          </button>
                        )}
                      </div>
                    </div>

                    {/* Contextual Setup Helpers */}
                    {(dev.androidUnauthorized ||
                      needsDevMode ||
                      needsDdi ||
                      canPairWifi ||
                      canEnableAndroidWifi) && (
                      <div
                        className="mt-3 flex flex-wrap items-center justify-between gap-2 pt-2.5"
                        style={{ borderTop: "1px solid var(--divider)" }}
                      >
                        <span className="min-w-0 flex-1 text-[11.5px] leading-snug text-[var(--text-secondary)]">
                          {dev.androidUnauthorized
                            ? strings.hintAndroidUnauthorized
                            : needsDevMode
                              ? strings.hintDeveloperModeOff
                              : needsDdi
                                ? strings.hintDdiNeeded
                                : canPairWifi
                                  ? strings.hintPairWifiIos
                                  : strings.hintEnableWifiAndroid}
                        </span>
                        <div className="flex items-center gap-1.5">
                          {needsDevMode && (
                            <IosButton
                              variant="tinted"
                              size="xs"
                              disabled={busyAction !== null}
                              onClick={onRevealDevMode}
                            >
                              {strings.btnShowOnIphone}
                            </IosButton>
                          )}
                          {needsDdi && (
                            <IosButton
                              variant="tinted"
                              size="xs"
                              disabled={busyAction !== null}
                              onClick={onMountDdi}
                            >
                              {strings.btnActivate}
                            </IosButton>
                          )}
                          {canPairWifi && (
                            <IosButton
                              variant="secondary"
                              size="xs"
                              disabled={busyAction !== null}
                              onClick={onWifiPair}
                            >
                              <Wifi className="h-3 w-3" />
                              {strings.btnPairWifi}
                            </IosButton>
                          )}
                          {canEnableAndroidWifi && dev.usbTransportId && (
                            <IosButton
                              variant="secondary"
                              size="xs"
                              disabled={busyAction !== null}
                              onClick={() => onAndroidEnableWifi(dev.usbTransportId!)}
                            >
                              <Wifi className="h-3 w-3" />
                              {strings.btnEnableWifi}
                            </IosButton>
                          )}
                        </div>
                      </div>
                    )}
                  </GlassCard>
                </motion.div>
              );
            })}
          </div>
        )}
      </section>

      {/* Active Session Quick Controls + Audio */}
      <AnimatePresence>
        {activeSession && (
          <motion.div
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 10 }}
            transition={EASE_APPLE}
            className="space-y-4"
          >
            {/* Quick Controls Card */}
            <section>
              <SectionHeader
                title={strings.sectionQuickControls}
                right={
                  sessions.length > 1 ? (
                    <div className="flex items-center gap-1">
                      {sessions.map((s) => {
                        const active = s.sessionId === activeSession.sessionId;
                        return (
                          <button
                            key={s.sessionId}
                            type="button"
                            onClick={() => onSelectSession(s.sessionId)}
                            className="cursor-pointer rounded-full px-2.5 py-0.5 text-[11px] font-medium transition-colors"
                            style={{
                              backgroundColor: active
                                ? "var(--accent-soft)"
                                : "var(--surface-subtle)",
                              color: active ? "var(--accent)" : "var(--text-secondary)",
                              border: `1px solid ${active ? "var(--accent-border)" : "var(--card-border)"}`,
                            }}
                          >
                            {s.title.replace(/^iDock\s*·\s*/i, "").slice(0, 14)}
                          </button>
                        );
                      })}
                    </div>
                  ) : (
                    <span className="text-[11px] font-medium tabular-nums text-[var(--text-tertiary)]">
                      {activeSession.decodeMs.toFixed(1)} ms
                      {activeSession.bitrateKbps > 0
                        ? ` · ${(activeSession.bitrateKbps / 1000).toFixed(1)} Mbps`
                        : ""}
                    </span>
                  )
                }
              />

              <GlassCard className="p-3">
                {activeSession.canRetryWifi && (
                  <div className="mb-2.5 flex items-center justify-between rounded-2xl px-3 py-2 text-[12px]"
                    style={{
                      backgroundColor: "var(--amber-soft)",
                      color: "var(--amber)",
                    }}
                  >
                    <span className="truncate">
                      {activeSession.recoveryNote || "Wi-Fi"}
                    </span>
                    <IosButton
                      variant="secondary"
                      size="xs"
                      onClick={() => onRetryWifi(activeSession.sessionId)}
                    >
                      {strings.btnRetryWifi}
                    </IosButton>
                  </div>
                )}

                <div className="grid grid-cols-4 gap-2">
                  {[
                    {
                      id: "back",
                      icon: ArrowLeft,
                      label: strings.ctrlBack,
                      onClick: () => onButton("back"),
                      active: false,
                    },
                    {
                      id: "home",
                      icon: Home,
                      label: strings.ctrlHome,
                      onClick: () => onButton("home"),
                      active: false,
                    },
                    {
                      id: "apps",
                      icon: LayoutGrid,
                      label: strings.ctrlApps,
                      onClick: () => onButton("app_switcher"),
                      active: false,
                    },
                    {
                      id: "rotate",
                      icon: RotateCw,
                      label: strings.ctrlRotate,
                      onClick: onRotate,
                      active: activeSession.isLandscape,
                    },
                    {
                      id: "volDown",
                      icon: Volume1,
                      label: strings.ctrlVolDown,
                      onClick: () => onButton("volume_down"),
                      active: false,
                    },
                    {
                      id: "volUp",
                      icon: Volume2,
                      label: strings.ctrlVolUp,
                      onClick: () => onButton("volume_up"),
                      active: false,
                    },
                    {
                      id: "screenshot",
                      icon: Camera,
                      label: strings.ctrlScreenshot,
                      onClick: onScreenshot,
                      active: false,
                    },
                    {
                      id: "pin",
                      icon: Pin,
                      label: activeSession.alwaysOnTop ? strings.ctrlPinned : strings.ctrlPin,
                      onClick: onToggleTop,
                      active: activeSession.alwaysOnTop,
                    },
                    {
                      id: "smaller",
                      icon: ZoomOut,
                      label: strings.ctrlSmaller,
                      onClick: () => onScale(-0.1),
                      active: false,
                    },
                    {
                      id: "larger",
                      icon: ZoomIn,
                      label: strings.ctrlLarger,
                      onClick: () => onScale(0.1),
                      active: false,
                    },
                    activeSession.platform === "android"
                      ? {
                          id: "screen",
                          icon: Power,
                          label: activeSession.displayPowerOn
                            ? strings.ctrlScreenOff
                            : strings.ctrlScreenOn,
                          onClick: () => onButton("toggle_display_power"),
                          active: !activeSession.displayPowerOn,
                        }
                      : {
                          id: "lock",
                          icon: Lock,
                          label: strings.ctrlLock,
                          onClick: () => onButton("lock"),
                          active: false,
                        },
                    activeSession.platform === "android"
                      ? {
                          id: "notif",
                          icon: Bell,
                          label: strings.ctrlNotif,
                          onClick: () => onButton("expand_notifications"),
                          active: false,
                        }
                      : {
                          id: "mute",
                          icon: VolumeX,
                          label: strings.audioMute,
                          onClick: () => onButton("mute"),
                          active: false,
                        },
                  ].map((ctrl) => {
                    const Icon = ctrl.icon;
                    return (
                      <motion.button
                        key={ctrl.id}
                        type="button"
                        whileTap={{ scale: 0.94 }}
                        transition={SPRING_SNAPPY}
                        onClick={ctrl.onClick}
                        className="flex cursor-pointer flex-col items-center justify-center gap-1 rounded-[14px] px-1.5 py-2.5 text-[11px] font-medium transition-colors hover:brightness-105"
                        style={{
                          backgroundColor: ctrl.active
                            ? "var(--accent-soft)"
                            : "var(--surface-subtle)",
                          color: ctrl.active ? "var(--accent)" : "var(--text-primary)",
                          border: `1px solid ${ctrl.active ? "var(--accent-border)" : "var(--card-border)"}`,
                        }}
                      >
                        <Icon className="h-[15px] w-[15px]" strokeWidth={1.9} />
                        <span className="max-w-full truncate">{ctrl.label}</span>
                      </motion.button>
                    );
                  })}
                </div>
              </GlassCard>
            </section>

            {/* Per-Device Live Audio Card */}
            {activeSession.hasAudioCtrl && (
              <section>
                <SectionHeader title={strings.sectionAudio} />
                <GlassCard className="space-y-3 p-3.5">
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex items-center gap-2.5">
                      <button
                        type="button"
                        onClick={() =>
                          onAudioChange({
                            enabled: activeSession.audioEnabled,
                            volume: activeSession.audioVolume,
                            muted: !activeSession.audioMuted,
                            deviceName: audioOutputDevice,
                            autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                          })
                        }
                        className="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full transition-colors"
                        style={{
                          backgroundColor:
                            activeSession.audioEnabled && !activeSession.audioMuted
                              ? "var(--accent-soft)"
                              : "var(--surface-subtle)",
                          color:
                            activeSession.audioEnabled && !activeSession.audioMuted
                              ? "var(--accent)"
                              : "var(--text-secondary)",
                        }}
                      >
                        {activeSession.audioMuted || !activeSession.audioEnabled ? (
                          <VolumeX className="h-4 w-4" />
                        ) : (
                          <Volume2 className="h-4 w-4" />
                        )}
                      </button>
                      <span className="text-[13px] font-medium text-[var(--text-primary)]">
                        {strings.audioPcOutput}
                      </span>
                    </div>
                    <IosSwitch
                      checked={activeSession.audioEnabled}
                      onChange={(enabled) =>
                        onAudioChange({
                          enabled,
                          volume: activeSession.audioVolume,
                          muted: activeSession.audioMuted,
                          deviceName: audioOutputDevice,
                          autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                        })
                      }
                    />
                  </div>

                  {activeSession.audioEnabled && (
                    <div className="flex items-center gap-3">
                      <Volume1 className="h-3.5 w-3.5 shrink-0 text-[var(--text-tertiary)]" />
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={Math.round(activeSession.audioVolume * 100)}
                        onChange={(e) => {
                          const v = Number(e.target.value) / 100;
                          onAudioChange({
                            enabled: true,
                            volume: v,
                            muted: v === 0,
                            deviceName: audioOutputDevice,
                            autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                          });
                        }}
                        className="apple-slider flex-1"
                        style={{
                          background: `linear-gradient(to right, var(--accent) ${Math.round(
                            activeSession.audioVolume * 100,
                          )}%, var(--surface-active) ${Math.round(activeSession.audioVolume * 100)}%)`,
                        }}
                      />
                      <span className="w-9 text-right text-[12px] font-medium tabular-nums text-[var(--text-secondary)]">
                        {Math.round(activeSession.audioVolume * 100)}%
                      </span>
                    </div>
                  )}
                </GlassCard>
              </section>
            )}
          </motion.div>
        )}
      </AnimatePresence>

      {/* AirPlay Secondary Card */}
      <GlassCard className="flex items-center justify-between gap-3 p-3.5">
        <div className="flex min-w-0 items-center gap-3">
          <div
            className="flex h-9 w-9 shrink-0 items-center justify-center rounded-2xl"
            style={{
              backgroundColor: "var(--surface-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            <Cast className="h-[18px] w-[18px]" />
          </div>
          <div className="min-w-0">
            <div className="truncate text-[13px] font-semibold text-[var(--text-primary)]">
              {strings.airplayTitle}
            </div>
            <div className="truncate text-[11.5px] text-[var(--text-secondary)]">
              {strings.airplayDesc}
            </div>
          </div>
        </div>
        <IosButton
          variant="secondary"
          size="xs"
          disabled={connectingKey !== null}
          onClick={onStartAirPlay}
        >
          {strings.airplayBtn}
        </IosButton>
      </GlassCard>
    </div>
  );
}
