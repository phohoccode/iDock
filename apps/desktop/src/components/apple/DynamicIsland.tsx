import { AnimatePresence, motion } from "motion/react";
import { AlertCircle, CheckCircle2, Loader2, Radio } from "lucide-react";
import { formatSessionLabel } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_ISLAND } from "../../lib/motion";
import type { LiveSession, ToastNotice } from "../../lib/types";

interface DynamicIslandProps {
  sessions: LiveSession[];
  activeSession: LiveSession | null;
  scanning: boolean;
  connecting: boolean;
  switching?: boolean;
  toast: ToastNotice | null;
  strings: UiStrings;
  onClick?: () => void;
}

export function DynamicIsland({
  sessions,
  activeSession,
  scanning,
  connecting,
  switching = false,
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
          ? "rgba(48, 209, 88, 0.40)"
          : mode === "connecting" || mode === "scanning"
            ? "rgba(10, 132, 255, 0.45)"
            : "var(--island-border)";

  const liveLabel = activeSession
    ? formatSessionLabel(activeSession.title, activeSession.isAirplay)
    : "";

  return (
    <motion.button
      type="button"
      layout
      transition={SPRING_ISLAND}
      onClick={onClick}
      className="relative mx-auto flex h-[30px] max-w-full cursor-pointer items-center justify-center gap-1.5 overflow-hidden rounded-full px-3 text-[11.5px] font-semibold whitespace-nowrap select-none"
      style={{
        backgroundColor: "var(--island-bg)",
        color: "var(--island-text)",
        border: `1px solid ${ringColor}`,
      }}
    >
      <AnimatePresence mode="wait" initial={false}>
        {mode === "toast-error" && toast && (
          <motion.div
            key={`err-${toast.id}`}
            initial={{ opacity: 0, y: 5 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -5 }}
            transition={{ duration: 0.16 }}
            className="flex min-w-0 items-center gap-1.5"
          >
            <AlertCircle className="h-3.5 w-3.5 shrink-0 text-[#ff453a]" />
            <span className="truncate">{toast.text}</span>
          </motion.div>
        )}

        {mode === "toast-ok" && toast && (
          <motion.div
            key={`ok-${toast.id}`}
            initial={{ opacity: 0, y: 5 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -5 }}
            transition={{ duration: 0.16 }}
            className="flex min-w-0 items-center gap-1.5"
          >
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-[#30d158]" />
            <span className="truncate">{toast.text}</span>
          </motion.div>
        )}

        {mode === "connecting" && (
          <motion.div
            key="connecting"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.15 }}
            className="flex items-center gap-1.5 whitespace-nowrap"
          >
            <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-[#0a84ff]" />
            <span>{switching ? strings.islandSwitching : strings.islandConnecting}</span>
          </motion.div>
        )}

        {mode === "multi" && (
          <motion.div
            key="multi"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.15 }}
            className="flex items-center gap-1.5 whitespace-nowrap tabular-nums"
          >
            <span className="h-2 w-2 shrink-0 rounded-full bg-[#30d158]" />
            <span>{strings.islandScreensActive(sessions.length)}</span>
            {activeSession && activeSession.fps > 0 && (
              <>
                <span className="text-white/35">·</span>
                <span className="text-[#30d158]">{activeSession.fps} FPS</span>
              </>
            )}
          </motion.div>
        )}

        {mode === "live" && activeSession && (
          <motion.div
            key={`live-${activeSession.sessionId}`}
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.15 }}
            className="flex min-w-0 items-center gap-1.5 whitespace-nowrap tabular-nums"
          >
            <span className="h-2 w-2 shrink-0 rounded-full bg-[#30d158]" />
            <span className="min-w-0 truncate">{liveLabel}</span>
            {!activeSession.isAirplay && (
              <>
                <span className="shrink-0 text-white/35">·</span>
                <span className="shrink-0 text-white/75">
                  {activeSession.isWifi ? "Wi-Fi" : "USB"}
                </span>
              </>
            )}
            {activeSession.fps > 0 && (
              <>
                <span className="shrink-0 text-white/35">·</span>
                <span className="shrink-0 text-[#30d158]">{activeSession.fps} FPS</span>
              </>
            )}
          </motion.div>
        )}

        {mode === "scanning" && (
          <motion.div
            key="scanning"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.15 }}
            className="flex items-center gap-1.5 whitespace-nowrap"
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
            transition={{ duration: 0.15 }}
            className="flex items-center gap-1.5 whitespace-nowrap"
          >
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-white/45" />
            <span className="text-white/90">{strings.islandReady}</span>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.button>
  );
}
