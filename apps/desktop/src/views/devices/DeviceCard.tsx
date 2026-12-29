import { AppWindow, Loader2, Square, Usb, Wifi } from "lucide-react";
import { BatteryPill, DeviceGlyph } from "../../components/apple/DeviceGlyph";
import { GlassCard } from "../../components/apple/GlassCard";
import { IosButton } from "../../components/apple/IosButton";
import type { UiStrings } from "../../lib/i18n";
import type { LiveSession, MergedDevice } from "../../lib/types";

interface DeviceCardProps {
  dev: MergedDevice;
  live: LiveSession | undefined;
  isConnecting: boolean;
  isSwitching: boolean;
  anyConnecting: boolean;
  hasAnyActiveSession: boolean;
  busyAction: string | null;
  strings: UiStrings;
  onConnectDevice: (device: MergedDevice, preferConn: "usb" | "wifi") => void;
  onStopSession: (sessionId: number) => void;
  onFocusSession: (sessionId: number) => void;
  onMountDdi: () => void;
  onWifiPair: () => void;
  onRevealDevMode: () => void;
  onAndroidEnableWifi: (serial: string, deviceName: string) => void;
}

export function DeviceCard({
  dev,
  live,
  isConnecting,
  isSwitching,
  anyConnecting,
  hasAnyActiveSession,
  busyAction,
  strings,
  onConnectDevice,
  onStopSession,
  onFocusSession,
  onMountDdi,
  onWifiPair,
  onRevealDevMode,
  onAndroidEnableWifi,
}: DeviceCardProps) {
  const isIos = dev.platform === "ios";
  const preferConn: "usb" | "wifi" = dev.hasUsb ? "usb" : "wifi";
  const needsDevMode = isIos && dev.hasUsb && dev.developerMode === false;
  const needsDdi = isIos && dev.hasUsb && dev.developerMode !== false && !dev.ddiMounted;
  const canPairWifi = isIos && dev.hasUsb && !dev.wifiPaired;
  const canEnableAndroidWifi = !isIos && dev.hasUsb && !dev.hasWifi && !dev.androidUnauthorized;

  return (
    <GlassCard className="p-3.5">
      <div className="flex items-center gap-3">
        <DeviceGlyph platform={dev.platform} active={Boolean(live)} />

        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="truncate text-[14px] font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
              {dev.name}
            </span>
            {dev.batteryPercent !== null && <BatteryPill percent={dev.batteryPercent} />}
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
                title={strings.tooltipShowWindow}
                onClick={() => onFocusSession(live.sessionId)}
              >
                <AppWindow className="h-3.5 w-3.5" />
                {strings.btnShowWindow}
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
                {busyAction === "devmode" && <Loader2 className="h-3 w-3 animate-spin" />}
                {busyAction === "devmode" ? strings.btnWorking : strings.btnShowOnIphone}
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
}
