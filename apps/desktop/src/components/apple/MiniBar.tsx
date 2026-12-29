import {
  ArrowLeft,
  Camera,
  Home,
  Maximize2,
  Pin,
  Power,
  RotateCw,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { motion } from "motion/react";
import { formatSessionLabel } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_SNAPPY } from "../../lib/motion";
import { closeWindow, startWindowDrag } from "../../lib/tauri";
import type { HardwareButton, LiveSession, ToastNotice } from "../../lib/types";
import { DynamicIsland } from "./DynamicIsland";

interface MiniBarProps {
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  toast: ToastNotice | null;
  strings: UiStrings;
  onExpand: () => void;
  onSelectSession: (id: number) => void;
  onButton: (button: HardwareButton) => void;
  onRotate: () => void;
  onScreenshot: () => void;
  onToggleTop: () => void;
  onToggleMute: () => void;
}

export function MiniBar({
  sessions,
  activeSession,
  toast,
  strings,
  onExpand,
  onSelectSession,
  onButton,
  onRotate,
  onScreenshot,
  onToggleTop,
  onToggleMute,
}: MiniBarProps) {
  const actions = [
    {
      id: "back",
      icon: ArrowLeft,
      title: strings.ctrlBack,
      onClick: () => onButton("back"),
      active: false,
    },
    {
      id: "home",
      icon: Home,
      title: strings.ctrlHome,
      onClick: () => onButton("home"),
      active: false,
    },
    {
      id: "rotate",
      icon: RotateCw,
      title: strings.ctrlRotate,
      onClick: onRotate,
      active: activeSession?.isLandscape ?? false,
    },
    {
      id: "screen",
      icon: Power,
      title: activeSession?.displayPowerOn ? strings.ctrlScreenOff : strings.ctrlScreenOn,
      onClick: () => onButton("toggle_display_power"),
      active: activeSession ? !activeSession.displayPowerOn : false,
    },
    {
      id: "audio",
      icon: activeSession?.audioMuted || !activeSession?.audioEnabled ? VolumeX : Volume2,
      title: activeSession?.audioMuted ? strings.audioUnmute : strings.audioMute,
      onClick: onToggleMute,
      active: Boolean(activeSession?.audioEnabled && !activeSession?.audioMuted),
    },
    {
      id: "shot",
      icon: Camera,
      title: strings.ctrlScreenshot,
      onClick: onScreenshot,
      active: false,
    },
    {
      id: "pin",
      icon: Pin,
      title: activeSession?.alwaysOnTop ? strings.ctrlPinned : strings.ctrlPin,
      onClick: onToggleTop,
      active: activeSession?.alwaysOnTop ?? false,
    },
  ];

  return (
    <div className="apple-shell flex h-full w-full flex-col justify-between rounded-[24px] px-3.5 py-2.5">
      {/* Top Drag Row */}
      <div
        onMouseDown={(e) => {
          if (e.button !== 0) return;
          if ((e.target as HTMLElement).closest("button")) return;
          void startWindowDrag();
        }}
        className="flex cursor-grab items-center justify-between gap-2 active:cursor-grabbing"
      >
        <div className="flex items-center gap-1.5">
          {sessions.length > 1 ? (
            sessions.map((s) => (
              <button
                key={s.sessionId}
                type="button"
                onClick={() => onSelectSession(s.sessionId)}
                className="cursor-pointer rounded-full px-2 py-0.5 text-[11px] font-medium transition-colors"
                style={{
                  backgroundColor:
                    activeSession?.sessionId === s.sessionId
                      ? "var(--accent-soft)"
                      : "var(--surface-subtle)",
                  color:
                    activeSession?.sessionId === s.sessionId
                      ? "var(--accent)"
                      : "var(--text-secondary)",
                }}
              >
                {formatSessionLabel(s.title, s.isAirplay)}
              </button>
            ))
          ) : (
            <DynamicIsland
              sessions={sessions}
              activeSession={activeSession}
              scanning={false}
              connecting={false}
              toast={toast}
              strings={strings}
            />
          )}
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            title={strings.tooltipExpandMode}
            onClick={onExpand}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110"
            style={{
              backgroundColor: "var(--surface-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            <Maximize2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            title={strings.tooltipClose}
            onClick={() => void closeWindow()}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[#ff453a] hover:text-white"
            style={{
              backgroundColor: "var(--surface-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Bottom Controls Strip */}
      <div className="mt-2 flex items-center justify-between gap-1.5">
        {actions.map((act) => {
          const Icon = act.icon;
          return (
            <motion.button
              key={act.id}
              type="button"
              title={act.title}
              disabled={!activeSession}
              whileTap={{ scale: 0.92 }}
              transition={SPRING_SNAPPY}
              onClick={act.onClick}
              className="flex h-10 flex-1 cursor-pointer items-center justify-center rounded-[14px] transition-colors disabled:opacity-35"
              style={{
                backgroundColor: act.active ? "var(--accent-soft)" : "var(--surface-subtle)",
                color: act.active ? "var(--accent)" : "var(--text-primary)",
                border: `1px solid ${act.active ? "var(--accent-border)" : "var(--card-border)"}`,
              }}
            >
              <Icon className="h-4 w-4" />
            </motion.button>
          );
        })}
      </div>
    </div>
  );
}
