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
  switching?: boolean;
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
  switching = false,
  toast,
  strings,
  onRescan,
  onMiniMode,
  onIslandClick,
}: WindowShellProps) {
  return (
    <div className="apple-shell relative flex h-full w-full flex-col overflow-hidden rounded-[22px]">
      {/* Flat Apple Header: responsive 3-column grid gives Dynamic Island maximum breathing room */}
      <header
        onMouseDown={(e) => {
          if (e.button !== 0) return;
          if ((e.target as HTMLElement).closest("button")) return;
          void startWindowDrag();
        }}
        className="grid h-[50px] shrink-0 cursor-grab grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-2.5 px-3.5 select-none active:cursor-grabbing"
      >
        {/* Left: Rescan */}
        <motion.button
          type="button"
          title={strings.tooltipRescan}
          whileTap={{ scale: 0.92 }}
          transition={SPRING_SNAPPY}
          onClick={onRescan}
          disabled={scanning}
          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-45"
          style={{
            backgroundColor: "var(--surface-subtle)",
            color: "var(--text-primary)",
          }}
        >
          <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
        </motion.button>

        {/* Center: Dynamic Island */}
        <div className="flex min-w-0 justify-center">
          <DynamicIsland
            sessions={sessions}
            activeSession={activeSession}
            scanning={scanning}
            connecting={connecting}
            switching={switching}
            toast={toast}
            strings={strings}
            onClick={onIslandClick}
          />
        </div>

        {/* Right: Window Actions */}
        <div className="flex items-center gap-1">
          <motion.button
            type="button"
            title={strings.tooltipMiniMode}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={onMiniMode}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[var(--surface-hover)]"
            style={{
              backgroundColor: "var(--surface-subtle)",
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
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[var(--surface-hover)]"
            style={{
              backgroundColor: "var(--surface-subtle)",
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
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:bg-[#ff3b30] hover:text-white"
            style={{
              backgroundColor: "var(--surface-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            <X className="h-[13px] w-[13px]" />
          </motion.button>
        </div>
      </header>

      {/* Main Scrollable Area */}
      <main className="apple-scroll relative flex-1 px-3.5 pt-1 pb-3">{children}</main>

      {/* Flat Integrated Bottom Tab Bar */}
      {footer}

      {/* Overlay (AirDrop drop target) */}
      {overlay}
    </div>
  );
}
