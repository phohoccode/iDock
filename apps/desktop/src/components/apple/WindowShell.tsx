import type { ReactNode } from "react";
import { Copy, Minimize2, Minus, RefreshCw, Square, X } from "lucide-react";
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
  isMaximized?: boolean;
  toast: ToastNotice | null;
  strings: UiStrings;
  onRescan: () => void;
  onMiniMode: () => void;
  onToggleMaximize: () => void;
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
  isMaximized = false,
  toast,
  strings,
  onRescan,
  onMiniMode,
  onToggleMaximize,
  onIslandClick,
}: WindowShellProps) {
  return (
    <div
      className={`apple-shell relative flex h-full w-full flex-col overflow-hidden ${
        isMaximized ? "rounded-none" : "rounded-[22px]"
      }`}
      style={isMaximized ? { border: "none" } : undefined}
    >
      {/* Flat Apple Header: symmetric outer tracks keep Dynamic Island dead-center at all widths */}
      <header
        onMouseDown={(e) => {
          if (e.button !== 0 || e.detail >= 2) return;
          if ((e.target as HTMLElement).closest("button")) return;
          void startWindowDrag();
        }}
        onDoubleClick={(e) => {
          if ((e.target as HTMLElement).closest("button")) return;
          onToggleMaximize();
        }}
        className="grid h-[50px] shrink-0 cursor-grab grid-cols-[92px_minmax(0,1fr)_92px] items-center gap-2 px-3.5 select-none active:cursor-grabbing"
      >
        {/* Left: App Actions (Rescan + Mini Mode) */}
        <div className="flex items-center gap-1 justify-self-start">
          <motion.button
            type="button"
            title={strings.tooltipRescan}
            whileTap={{ scale: 0.92 }}
            transition={SPRING_SNAPPY}
            onClick={onRescan}
            disabled={scanning}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-subtle)] text-[var(--text-primary)] transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-45"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
          </motion.button>
          <motion.button
            type="button"
            title={strings.tooltipMiniMode}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={onMiniMode}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-subtle)] text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
          >
            <Minimize2 className="h-[13px] w-[13px]" />
          </motion.button>
        </div>

        {/* Center: Dynamic Island */}
        <div className="flex w-full min-w-0 justify-center">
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

        {/* Right: Standard Window Controls (Minimize, Maximize/Restore, Close) */}
        <div className="flex items-center gap-1 justify-self-end">
          <motion.button
            type="button"
            title={strings.tooltipMinimize}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={() => void minimizeWindow()}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-subtle)] text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
          >
            <Minus className="h-[13px] w-[13px]" />
          </motion.button>
          <motion.button
            type="button"
            title={isMaximized ? strings.tooltipRestore : strings.tooltipMaximize}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={onToggleMaximize}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-subtle)] text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
          >
            {isMaximized ? (
              <Copy className="h-[11.5px] w-[11.5px]" />
            ) : (
              <Square className="h-[11.5px] w-[11.5px]" />
            )}
          </motion.button>
          <motion.button
            type="button"
            title={strings.tooltipClose}
            whileTap={{ scale: 0.9 }}
            transition={SPRING_SNAPPY}
            onClick={() => void closeWindow()}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-subtle)] text-[var(--text-secondary)] transition-colors hover:bg-[#ff3b30] hover:text-white"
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
