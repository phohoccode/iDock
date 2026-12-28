import type { ReactNode } from "react";
import { Minimize2, Minus, RefreshCw, X } from "lucide-react";
import { motion } from "motion/react";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_SNAPPY } from "../../lib/motion";
import { closeWindow, minimizeWindow, startWindowDrag } from "../../lib/tauri";
import type { LiveSession, ToastNotice } from "../../lib/types";
import { DynamicIsland } from "./DynamicIsland";

interface WindowShellProps {
  children: ReactNode;
  footer: ReactNode;
  overlay?: ReactNode;
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  scanning: boolean;
  connecting: boolean;
  toast: ToastNotice | null;
  strings: UiStrings;
  onRescan: () => void;
  onMiniMode: () => void;
  onIslandClick: () => void;
}

export function WindowShell({
  children,
  footer,
  overlay,
  sessions,
  activeSession,
  scanning,
  connecting,
  toast,
  strings,
  onRescan,
  onMiniMode,
  onIslandClick,
}: WindowShellProps) {
  return (
    <div className="apple-shell relative flex h-full w-full flex-col overflow-hidden rounded-[26px]">
      {/* Frameless Apple Title Bar + Dynamic Island */}
      <header
        onMouseDown={(e) => {
          if (e.button !== 0) return;
          if ((e.target as HTMLElement).closest("button")) return;
          void startWindowDrag();
        }}
        className="flex h-[54px] shrink-0 cursor-grab items-center justify-between px-4 select-none active:cursor-grabbing"
      >
        {/* Left: Rescan Pill */}
        <div className="flex w-[88px] items-center">
          <motion.button
            type="button"
            title={strings.tooltipRescan}
            whileTap={{ scale: 0.92 }}
            transition={SPRING_SNAPPY}
            onClick={onRescan}
            disabled={scanning}
            className="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110 disabled:opacity-50"
            style={{
              backgroundColor: "var(--surface-subtle)",
              border: "1px solid var(--card-border)",
              color: "var(--text-primary)",
            }}
          >
            <RefreshCw className={`h-[14px] w-[14px] ${scanning ? "animate-spin" : ""}`} />
          </motion.button>
        </div>

        {/* Center: Dynamic Island */}
        <DynamicIsland
          sessions={sessions}
          activeSession={activeSession}
          scanning={scanning}
          connecting={connecting}
          toast={toast}
          strings={strings}
          onClick={onIslandClick}
        />

        {/* Right: Apple Circular Window Controls */}
        <div className="flex w-[88px] items-center justify-end gap-1.5">
          <motion.button
            type="button"
            title={strings.tooltipMiniMode}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={onMiniMode}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110"
            style={{
              backgroundColor: "var(--surface-subtle)",
              border: "1px solid var(--card-border)",
              color: "var(--text-secondary)",
            }}
          >
            <Minimize2 className="h-[13px] w-[13px]" />
          </motion.button>
          <motion.button
            type="button"
            title={strings.tooltipMinimize}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={() => void minimizeWindow()}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110"
            style={{
              backgroundColor: "var(--surface-subtle)",
              border: "1px solid var(--card-border)",
              color: "var(--text-secondary)",
            }}
          >
            <Minus className="h-[13px] w-[13px]" />
          </motion.button>
          <motion.button
            type="button"
            title={strings.tooltipClose}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={() => void closeWindow()}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[#ff453a] hover:text-white"
            style={{
              backgroundColor: "var(--surface-subtle)",
              border: "1px solid var(--card-border)",
              color: "var(--text-secondary)",
            }}
          >
            <X className="h-[13px] w-[13px]" />
          </motion.button>
        </div>
      </header>

      {/* Main Scrollable Content Area */}
      <main className="apple-scroll relative flex-1 px-4 pb-2">{children}</main>

      {/* Floating Bottom Tab Bar */}
      {footer}

      {/* Modals / AirDrop Drop Overlay */}
      {overlay}
    </div>
  );
}
