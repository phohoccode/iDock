import { AnimatePresence, motion } from "motion/react";
import { UploadCloud } from "lucide-react";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_SMOOTH } from "../../lib/motion";

interface AirDropOverlayProps {
  visible: boolean;
  deviceName: string;
  strings: UiStrings;
}

export function AirDropOverlay({ visible, deviceName, strings }: AirDropOverlayProps) {
  return (
    <AnimatePresence>
      {visible && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.16 }}
          className="pointer-events-none absolute inset-0 z-50 flex items-center justify-center rounded-[26px] p-6"
          style={{
            backgroundColor: "rgba(10, 14, 24, 0.72)",
            backdropFilter: "blur(18px)",
          }}
        >
          <motion.div
            initial={{ scale: 0.92, y: 8 }}
            animate={{ scale: 1, y: 0 }}
            exit={{ scale: 0.94, y: 6 }}
            transition={SPRING_SMOOTH}
            className="flex max-w-[340px] flex-col items-center rounded-[26px] border border-[#0a84ff]/50 bg-[#0a84ff]/15 px-8 py-7 text-center shadow-[0_20px_50px_rgba(10,132,255,0.28)]"
          >
            <div className="mb-3.5 flex h-14 w-14 items-center justify-center rounded-full bg-[#0a84ff] text-white shadow-[0_0_28px_rgba(10,132,255,0.6)]">
              <UploadCloud className="h-7 w-7" />
            </div>
            <div className="text-[15px] font-semibold text-white">{strings.airdropDropTitle}</div>
            <div className="mt-1 text-[12.5px] text-white/75">
              {strings.airdropDropSubtitle(deviceName || "iPhone / Android")}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
