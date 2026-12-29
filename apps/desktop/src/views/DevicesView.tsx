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
import { BatteryPill, DeviceGlyph } from "../components/apple/DeviceGlyph";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSlider } from "../components/apple/IosSlider";
import { IosSwitch } from "../components/apple/IosSwitch";
import { formatSessionLabel } from "../lib/format";
import type { UiStrings } from "../lib/i18n";
import { EASE_APPLE, SPRING_SNAPPY } from "../lib/motion";
import type {
  AudioStatePayload,
  HardwareButton,
  LiveSession,
  LocalizedError,
  MergedDevice,
} from "../lib/types";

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
              const needsDdi =
                isIos && dev.hasUsb && dev.developerMode !== false && !dev.ddiMounted;
              const canPairWifi = isIos && dev.hasUsb && !dev.wifiPaired;
              const canEnableAndroidWifi =
                !isIos && dev.hasUsb && !dev.hasWifi && !dev.androidUnauthorized;

              return (
                <GlassCard key={`${dev.platform}-${dev.physicalId}`} className="p-3.5">
                  <div className="flex items-center gap-3">
                    <DeviceGlyph platform={dev.platform} active={Boolean(live)} />

                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <span className="truncate text-[14px] font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
                          {dev.name}
                        </span>
                        {dev.batteryPercent !== null && (
                          <BatteryPill percent={dev.batteryPercent} />
                        )}
                      </div>
                      <div className="mt-0.5 truncate text-[12px] text-[var(--text-secondary)]">
                        {dev.osSubtitle}
                      </div>

                      {/* Clean Single-Row Status Pills */}
                      <div className="mt-2 flex flex-wrap items-center gap-1.5">
                        <span
                          className="inline-flex items-center rounded-md px-1.5 py-0.5 text-[10.5px] font-semibold"
                          style={{
                            backgroundColor: isIos ? "var(--accent-soft)" : "var(--green-soft)",
                            color: isIos ? "var(--accent)" : "var(--green)",
                          }}
                        >
                          {isIos ? "iOS" : "Android"}
                        </span>

                        {dev.hasUsb && (
                          <span
                            className="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10.5px] font-medium"
                            style={{
                              backgroundColor: "var(--surface-subtle)",
                              color: "var(--text-secondary)",
                            }}
                          >
                            <Usb className="h-2.5 w-2.5" />
                            {strings.badgeUsb}
                          </span>
                        )}

                        {dev.hasWifi && (
                          <span
                            className="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10.5px] font-medium"
                            style={{
                              backgroundColor: "var(--green-soft)",
                              color: "var(--green)",
                            }}
                          >
                            <Wifi className="h-2.5 w-2.5" />
                            {strings.badgeWifi}
                          </span>
                        )}

                        {live && (
                          <span
                            className="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10.5px] font-semibold whitespace-nowrap tabular-nums"
                            style={{
                              backgroundColor: "var(--green-soft)",
                              color: "var(--green)",
                            }}
                          >
                            <span className="h-1.5 w-1.5 rounded-full bg-[var(--green)]" />
                            {strings.badgeMirroring}
                            {live.fps > 0 ? ` · ${live.fps} FPS` : ""}
                          </span>
                        )}

                        {dev.androidUnauthorized && (
                          <span
                            className="inline-flex items-center rounded-md px-1.5 py-0.5 text-[10.5px] font-semibold"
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
                            disabled={anyConnecting}
                            title={strings.btnShowWindow}
                            onClick={() => onFocusSession(live.sessionId)}
                          >
                            <Eye className="h-3.5 w-3.5" />
                          </IosButton>
                          <IosButton
                            variant="danger"
                            size="xs"
                            disabled={anyConnecting}
                            onClick={() => onStopSession(live.sessionId)}
                          >
                            <Square className="h-2.5 w-2.5 fill-current" />
                            {strings.btnDisconnect}
                          </IosButton>
                        </div>
                      ) : (
                        <IosButton
                          variant={hasAnyActiveSession ? "secondary" : "primary"}
                          size="sm"
                          disabled={anyConnecting || dev.androidUnauthorized}
                          onClick={() => onConnectDevice(dev, preferConn)}
                        >
                          {isConnecting && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                          {isConnecting
                            ? isSwitching
                              ? strings.btnSwitching
                              : strings.btnConnecting
                            : hasAnyActiveSession
                              ? strings.btnSwitchDevice
                              : strings.btnConnect}
                        </IosButton>
                      )}

                      {!live && dev.hasUsb && dev.hasWifi && (
                        <button
                          type="button"
                          disabled={anyConnecting}
                          onClick={() => onConnectDevice(dev, "wifi")}
                          className="cursor-pointer text-[11px] font-semibold text-[var(--accent)] hover:underline disabled:opacity-45"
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
                            {busyAction === "devmode" && (
                              <Loader2 className="h-3 w-3 animate-spin" />
                            )}
                            {busyAction === "devmode"
                              ? strings.btnWorking
                              : strings.btnShowOnIphone}
                          </IosButton>
                        )}
                        {needsDdi && (
                          <IosButton
                            variant="tinted"
                            size="xs"
                            disabled={busyAction !== null}
                            onClick={onMountDdi}
                          >
                            {busyAction === "ddi" && <Loader2 className="h-3 w-3 animate-spin" />}
                            {busyAction === "ddi" ? strings.btnWorking : strings.btnActivate}
                          </IosButton>
                        )}
                        {canPairWifi && (
                          <IosButton
                            variant="secondary"
                            size="xs"
                            disabled={busyAction !== null}
                            onClick={onWifiPair}
                          >
                            {busyAction === "wifipair" ? (
                              <Loader2 className="h-3 w-3 animate-spin" />
                            ) : (
                              <Wifi className="h-3 w-3" />
                            )}
                            {busyAction === "wifipair" ? strings.btnWorking : strings.btnPairWifi}
                          </IosButton>
                        )}
                        {canEnableAndroidWifi && dev.usbTransportId && (
                          <IosButton
                            variant="secondary"
                            size="xs"
                            disabled={busyAction !== null}
                            onClick={() => onAndroidEnableWifi(dev.usbTransportId!, dev.name)}
                          >
                            {busyAction === `androidwifi:${dev.usbTransportId}` ? (
                              <Loader2 className="h-3 w-3 animate-spin" />
                            ) : (
                              <Wifi className="h-3 w-3" />
                            )}
                            {busyAction === `androidwifi:${dev.usbTransportId}`
                              ? strings.btnEnablingWifi
                              : strings.btnEnableWifi}
                          </IosButton>
                        )}
                      </div>
                    </div>
                  )}
                </GlassCard>
              );
            })}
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
            {/* Quick Controls Card */}
            <section>
              <SectionHeader
                title={strings.sectionQuickControls}
                right={
                  sessions.length > 1 ? (
                    <div className="flex flex-wrap items-center justify-end gap-1">
                      {sessions.map((s) => {
                        const active = s.sessionId === activeSession.sessionId;
                        return (
                          <button
                            key={s.sessionId}
                            type="button"
                            onClick={() => onSelectSession(s.sessionId)}
                            className="cursor-pointer rounded-full px-2.5 py-0.5 text-[11px] font-semibold whitespace-nowrap transition-colors"
                            style={{
                              backgroundColor: active
                                ? "var(--accent-soft)"
                                : "var(--surface-subtle)",
                              color: active ? "var(--accent)" : "var(--text-secondary)",
                            }}
                          >
                            {formatSessionLabel(s.title, s.isAirplay)}
                          </button>
                        );
                      })}
                    </div>
                  ) : null
                }
              />

              <GlassCard className="p-3">
                {/* Only show Recovery Banner when session is genuinely recovering or has an error */}
                {(activeSession.isRecovering || activeSession.recoveryNote) && (
                  <div
                    className="mb-2.5 flex items-center justify-between gap-2 rounded-[12px] px-3 py-2 text-[12px]"
                    style={{
                      backgroundColor: "var(--amber-soft)",
                      color: "var(--amber)",
                    }}
                  >
                    <span className="min-w-0 flex-1 truncate font-medium">
                      {activeSession.recoveryNote || strings.recoveringWifiTitle}
                    </span>
                    {activeSession.canRetryWifi && (
                      <IosButton
                        variant="secondary"
                        size="xs"
                        onClick={() => onRetryWifi(activeSession.sessionId)}
                      >
                        {strings.btnRetryWifi}
                      </IosButton>
                    )}
                  </div>
                )}

                {activeSession.isAirplay ? (
                  <div className="space-y-2.5">
                    <p className="px-0.5 text-[11.5px] leading-snug text-[var(--text-secondary)]">
                      {strings.airplayViewOnlyHint}
                    </p>
                    <div className="grid grid-cols-5 gap-2">
                      {[
                        {
                          id: "rotate",
                          icon: RotateCw,
                          label: strings.ctrlRotate,
                          onClick: onRotate,
                          active: activeSession.isLandscape,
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
                          onClick: () => onScale(-65),
                          active: false,
                        },
                        {
                          id: "larger",
                          icon: ZoomIn,
                          label: strings.ctrlLarger,
                          onClick: () => onScale(65),
                          active: false,
                        },
                      ].map((ctrl) => {
                        const Icon = ctrl.icon;
                        return (
                          <motion.button
                            key={ctrl.id}
                            type="button"
                            whileTap={{ scale: 0.95 }}
                            transition={SPRING_SNAPPY}
                            onClick={ctrl.onClick}
                            className="flex cursor-pointer flex-col items-center justify-center gap-1 rounded-[12px] px-1 py-2.5 text-[11px] font-medium transition-colors hover:bg-[var(--surface-hover)]"
                            style={{
                              backgroundColor: ctrl.active
                                ? "var(--accent-soft)"
                                : "var(--surface-subtle)",
                              color: ctrl.active ? "var(--accent)" : "var(--text-primary)",
                            }}
                          >
                            <Icon className="h-[15px] w-[15px] shrink-0" strokeWidth={1.9} />
                            <span className="w-full truncate text-center leading-tight">
                              {ctrl.label}
                            </span>
                          </motion.button>
                        );
                      })}
                    </div>
                  </div>
                ) : (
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
                        onClick: () => onScale(-65),
                        active: false,
                      },
                      {
                        id: "larger",
                        icon: ZoomIn,
                        label: strings.ctrlLarger,
                        onClick: () => onScale(65),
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
                          whileTap={{ scale: 0.95 }}
                          transition={SPRING_SNAPPY}
                          onClick={ctrl.onClick}
                          className="flex cursor-pointer flex-col items-center justify-center gap-1 rounded-[12px] px-1 py-2.5 text-[11px] font-medium transition-colors hover:bg-[var(--surface-hover)]"
                          style={{
                            backgroundColor: ctrl.active
                              ? "var(--accent-soft)"
                              : "var(--surface-subtle)",
                            color: ctrl.active ? "var(--accent)" : "var(--text-primary)",
                          }}
                        >
                          <Icon className="h-[15px] w-[15px] shrink-0" strokeWidth={1.9} />
                          <span className="w-full truncate text-center leading-tight">
                            {ctrl.label}
                          </span>
                        </motion.button>
                      );
                    })}
                  </div>
                )}
              </GlassCard>
            </section>

            {/* Per-Device Live Audio Card */}
            {activeSession.hasAudioCtrl && (
              <section>
                <SectionHeader title={strings.sectionAudio} />
                <GlassCard className="space-y-3 p-3.5">
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex min-w-0 items-center gap-2.5">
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
                        className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors"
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
                      <span className="truncate text-[13px] font-medium text-[var(--text-primary)]">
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
                      <IosSlider
                        ariaLabel={strings.sectionAudio}
                        min={0}
                        max={100}
                        step={1}
                        value={Math.round(activeSession.audioVolume * 100)}
                        onChange={(val) => {
                          const v = val / 100;
                          onAudioChange({
                            enabled: true,
                            volume: v,
                            muted: v === 0,
                            deviceName: audioOutputDevice,
                            autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                          });
                        }}
                      />
                      <span className="w-9 text-right text-[12px] font-semibold tabular-nums text-[var(--text-secondary)]">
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

      {/* AirPlay Card — Live Singleton State */}
      <GlassCard className="flex items-center justify-between gap-3 p-3.5">
        <div className="flex min-w-0 items-center gap-3">
          <div
            className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[12px]"
            style={{
              backgroundColor: airplaySession ? "var(--green-soft)" : "var(--surface-subtle)",
              color: airplaySession ? "var(--green)" : "var(--text-secondary)",
            }}
          >
            <Cast className="h-[18px] w-[18px]" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <span className="truncate text-[13px] font-semibold text-[var(--text-primary)]">
                {strings.airplayTitle}
              </span>
              {airplaySession && (
                <span
                  className="inline-flex shrink-0 items-center gap-1 rounded-md px-1.5 py-0.5 text-[10px] font-semibold"
                  style={{
                    backgroundColor: "var(--green-soft)",
                    color: "var(--green)",
                  }}
                >
                  <span className="h-1.5 w-1.5 rounded-full bg-[var(--green)]" />
                  {strings.airplayRunning}
                </span>
              )}
            </div>
            <div className="mt-0.5 text-[11.5px] leading-snug text-[var(--text-secondary)]">
              {strings.airplayDesc}
            </div>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {airplaySession ? (
            <>
              <IosButton
                variant="tinted"
                size="xs"
                disabled={anyConnecting}
                title={strings.btnShowWindow}
                onClick={() => onFocusSession(airplaySession.sessionId)}
              >
                <Eye className="h-3.5 w-3.5" />
              </IosButton>
              <IosButton
                variant="danger"
                size="xs"
                disabled={anyConnecting}
                onClick={() => onStopSession(airplaySession.sessionId)}
              >
                <Square className="h-2.5 w-2.5 fill-current" />
                {strings.btnDisconnect}
              </IosButton>
            </>
          ) : (
            <IosButton
              variant="secondary"
              size="xs"
              disabled={anyConnecting}
              onClick={onStartAirPlay}
            >
              {isAirplayConnecting && <Loader2 className="h-3 w-3 animate-spin" />}
              {isAirplayConnecting
                ? isSwitching
                  ? strings.btnSwitching
                  : strings.btnConnecting
                : hasAnyActiveSession
                  ? strings.airplaySwitchBtn
                  : strings.airplayBtn}
            </IosButton>
          )}
        </div>
      </GlassCard>
    </div>
  );
}
