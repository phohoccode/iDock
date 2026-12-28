import { AnimatePresence, motion } from "motion/react";
import { AlertCircle, CheckCircle2, Loader2, Radio } from "lucide-react";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_ISLAND } from "../../lib/motion";
import type { LiveSession, ToastNotice } from "../../lib/types";

interface DynamicIslandProps {
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  scanning: boolean;
  connecting: boolean;
  toast: ToastNotice | null;
  strings: UiStrings;
  onClick?: () => void;
}

export function DynamicIsland({
  sessions,
  activeSession,
  scanning,
  connecting,
  toast,
  strings,
  onClick,
}: DynamicIslandProps) {
  const mode = toast
    ? toast.isError
      ? "toast-error"
      : "toast-ok"
    : connecting
      ? "connecting"
      : sessions.length > 1
        ? "multi"
        : activeSession
          ? "live"
          : scanning
            ? "scanning"
            : "idle";

  const ringColor =
    mode === "toast-error"
      ? "rgba(255, 69, 58, 0.55)"
      : mode === "toast-ok"
        ? "rgba(48, 209, 88, 0.55)"
        : mode === "live" || mode === "multi"
          ? "rgba(48, 209, 88, 0.42)"
          : mode === "connecting" || mode === "scanning"
            ? "rgba(10, 132, 255, 0.48)"
            : "var(--island-border)";

  return (
    <motion.button
      type="button"
      layout
      transition={SPRING_ISLAND}
      onClick={onClick}
      className="relative flex h-[32px] max-w-[235px] sm:max-w-[290px] cursor-pointer items-center justify-center gap-2 overflow-hidden rounded-full px-3.5 text-[12px] font-medium select-none"
      style={{
        backgroundColor: "var(--island-bg)",
        color: "var(--island-text)",
        border: `1px solid ${ringColor}`,
        boxShadow: "0 4px 16px rgba(0, 0, 0, 0.28), inset 0 1px 0 rgba(255,255,255,0.08)",
      }}
    >
      <AnimatePresence mode="wait" initial={false}>
        {mode === "toast-error" && toast && (
          <motion.div
            key={`err-${toast.id}`}
            initial={{ opacity: 0, y: 6, scale: 0.96 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -6, scale: 0.96 }}
            transition={{ duration: 0.18 }}
            className="flex items-center gap-1.5 truncate"
          >
            <AlertCircle className="h-3.5 w-3.5 shrink-0 text-[#ff453a]" />
            <span className="truncate">{toast.text}</span>
          </motion.div>
        )}

        {mode === "toast-ok" && toast && (
          <motion.div
            key={`ok-${toast.id}`}
            initial={{ opacity: 0, y: 6, scale: 0.96 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -6, scale: 0.96 }}
            transition={{ duration: 0.18 }}
            className="flex items-center gap-1.5 truncate"
          >
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-[#30d158]" />
            <span className="truncate">{toast.text}</span>
          </motion.div>
        )}

        {mode === "connecting" && (
          <motion.div
            key="connecting"
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            transition={{ duration: 0.16 }}
            className="flex items-center gap-1.5"
          >
            <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-[#0a84ff]" />
            <span className="truncate">{strings.islandConnecting}</span>
          </motion.div>
        )}

        {mode === "multi" && (
          <motion.div
            key="multi"
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            transition={{ duration: 0.16 }}
            className="flex items-center gap-2 tabular-nums"
          >
            <span className="relative flex h-2 w-2 shrink-0">
              <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-[#30d158] opacity-65" />
              <span className="relative inline-flex h-2 w-2 rounded-full bg-[#30d158]" />
            </span>
            <span className="truncate">{strings.islandScreensActive(sessions.length)}</span>
            {activeSession && activeSession.fps > 0 && (
              <span className="text-[11px] text-white/70">{activeSession.fps} FPS</span>
            )}
          </motion.div>
        )}

        {mode === "live" && activeSession && (
          <motion.div
            key={`live-${activeSession.sessionId}`}
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            transition={{ duration: 0.16 }}
            className="flex items-center gap-2 tabular-nums"
          >
            <span className="relative flex h-2 w-2 shrink-0">
              <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-[#30d158] opacity-60" />
              <span className="relative inline-flex h-2 w-2 rounded-full bg-[#30d158]" />
            </span>
            <span className="max-w-[110px] truncate">{activeSession.title.replace(/^iDock\s*·\s*/i, "")}</span>
            <span className="text-white/40">·</span>
            <span className="text-[11px] text-white/80">
              {activeSession.isWifi ? "Wi-Fi" : "USB"}
            </span>
            <span className="text-white/40">·</span>
            <span className="text-[11px] font-semibold text-[#30d158]">
              {activeSession.fps} FPS
            </span>
          </motion.div>
        )}

        {mode === "scanning" && (
          <motion.div
            key="scanning"
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            transition={{ duration: 0.16 }}
            className="flex items-center gap-1.5"
          >
            <Radio className="h-3.5 w-3.5 shrink-0 animate-pulse text-[#0a84ff]" />
            <span>{strings.islandScanning}</span>
          </motion.div>
        )}

        {mode === "idle" && (
          <motion.div
            key="idle"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.16 }}
            className="flex items-center gap-1.5"
          >
            <span className="h-1.5 w-1.5 rounded-full bg-white/45" />
            <span className="text-white/90">{strings.islandReady}</span>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.button>
  );
}
