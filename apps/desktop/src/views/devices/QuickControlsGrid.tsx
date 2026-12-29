import {
  ArrowLeft,
  Bell,
  Camera,
  Home,
  LayoutGrid,
  Lock,
  Pin,
  Power,
  RotateCw,
  Volume1,
  Volume2,
  VolumeX,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { motion } from "motion/react";
import { SectionHeader } from "../../components/apple/GlassCard";
import { IosButton } from "../../components/apple/IosButton";
import { formatSessionLabel } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_SNAPPY } from "../../lib/motion";
import type { HardwareButton, LiveSession } from "../../lib/types";

interface QuickControlsGridProps {
  sessions: LiveSession[];
  activeSession: LiveSession;
  strings: UiStrings;
  onSelectSession: (sessionId: number) => void;
  onRetryWifi: (sessionId: number) => void;
  onButton: (button: HardwareButton) => void;
  onRotate: () => void;
  onScreenshot: () => void;
  onToggleTop: () => void;
  onScale: (delta: number) => void;
}

export function QuickControlsGrid({
  sessions,
  activeSession,
  strings,
  onSelectSession,
  onRetryWifi,
  onButton,
  onRotate,
  onScreenshot,
  onToggleTop,
  onScale,
}: QuickControlsGridProps) {
  const airplayTiles = [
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
  ];

  const fullTiles = [
    { id: "back", icon: ArrowLeft, label: strings.ctrlBack, onClick: () => onButton("back"), active: false },
    { id: "home", icon: Home, label: strings.ctrlHome, onClick: () => onButton("home"), active: false },
    { id: "apps", icon: LayoutGrid, label: strings.ctrlApps, onClick: () => onButton("app_switcher"), active: false },
    { id: "rotate", icon: RotateCw, label: strings.ctrlRotate, onClick: onRotate, active: activeSession.isLandscape },
    { id: "volDown", icon: Volume1, label: strings.ctrlVolDown, onClick: () => onButton("volume_down"), active: false },
    { id: "volUp", icon: Volume2, label: strings.ctrlVolUp, onClick: () => onButton("volume_up"), active: false },
    { id: "screenshot", icon: Camera, label: strings.ctrlScreenshot, onClick: onScreenshot, active: false },
    {
      id: "pin",
      icon: Pin,
      label: activeSession.alwaysOnTop ? strings.ctrlPinned : strings.ctrlPin,
      onClick: onToggleTop,
      active: activeSession.alwaysOnTop,
    },
    { id: "smaller", icon: ZoomOut, label: strings.ctrlSmaller, onClick: () => onScale(-65), active: false },
    { id: "larger", icon: ZoomIn, label: strings.ctrlLarger, onClick: () => onScale(65), active: false },
    activeSession.platform === "android"
      ? {
          id: "screen",
          icon: Power,
          label: activeSession.displayPowerOn ? strings.ctrlScreenOff : strings.ctrlScreenOn,
          onClick: () => onButton("toggle_display_power"),
          active: !activeSession.displayPowerOn,
        }
      : { id: "lock", icon: Lock, label: strings.ctrlLock, onClick: () => onButton("lock"), active: false },
    activeSession.platform === "android"
      ? { id: "notif", icon: Bell, label: strings.ctrlNotif, onClick: () => onButton("expand_notifications"), active: false }
      : { id: "mute", icon: VolumeX, label: strings.audioMute, onClick: () => onButton("mute"), active: false },
  ];

  const tiles = activeSession.isAirplay ? airplayTiles : fullTiles;

  return (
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
                      backgroundColor: active ? "var(--accent-soft)" : "var(--surface-subtle)",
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

      {(activeSession.isRecovering || activeSession.recoveryNote) && (
        <div
          className="mb-2.5 flex items-center justify-between gap-2 rounded-[14px] border px-3 py-2 text-[12px]"
          style={{
            backgroundColor: "var(--amber-soft)",
            borderColor: "var(--amber-border)",
            color: "var(--amber)",
          }}
        >
          <span className="min-w-0 flex-1 truncate font-medium">
            {activeSession.recoveryNote || strings.recoveringWifiTitle}
          </span>
          {activeSession.canRetryWifi && (
            <IosButton variant="secondary" size="xs" onClick={() => onRetryWifi(activeSession.sessionId)}>
              {strings.btnRetryWifi}
            </IosButton>
          )}
        </div>
      )}

      <div className={activeSession.isAirplay ? "space-y-2" : undefined}>
        {activeSession.isAirplay && (
          <p className="px-0.5 text-[11.5px] leading-snug text-[var(--text-secondary)]">
            {strings.airplayViewOnlyHint}
          </p>
        )}
        <div className={`grid gap-2 ${activeSession.isAirplay ? "grid-cols-5" : "grid-cols-4"}`}>
          {tiles.map((ctrl) => {
            const Icon = ctrl.icon;
            return (
              <motion.button
                key={ctrl.id}
                type="button"
                whileTap={{ scale: 0.95 }}
                transition={SPRING_SNAPPY}
                onClick={ctrl.onClick}
                className={`flex cursor-pointer flex-col items-center justify-center gap-1 rounded-[14px] border px-1 py-2.5 text-[11px] font-medium transition-colors ${
                  ctrl.active
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)] hover:brightness-95"
                    : "border-[var(--card-border)] bg-[var(--card-bg)] text-[var(--text-primary)] hover:bg-[var(--surface-hover)]"
                }`}
              >
                <Icon className="h-[15px] w-[15px] shrink-0" strokeWidth={1.9} />
                <span className="w-full truncate text-center leading-tight">{ctrl.label}</span>
              </motion.button>
            );
          })}
        </div>
      </div>
    </section>
  );
}
