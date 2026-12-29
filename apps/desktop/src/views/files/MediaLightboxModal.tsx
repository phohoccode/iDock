import { ChevronLeft, ChevronRight, Download, ExternalLink, Film, X } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { IosButton } from "../../components/apple/IosButton";
import { formatBytes } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_SMOOTH } from "../../lib/motion";
import { api, buildPreviewUrl } from "../../lib/tauri";
import type { FileBridgeTransportMode, FileOverviewResponse, MediaItem } from "../../lib/types";

interface MediaLightboxModalProps {
  previewItem: MediaItem | null;
  previewIndex: number | null;
  totalCount: number;
  overviewData: FileOverviewResponse | null;
  targetDto: { physicalId: string | null; transportMode: FileBridgeTransportMode };
  strings: UiStrings;
  onClose: () => void;
  onStep: (nextIndex: number) => void;
  onExportItem: (item: MediaItem) => void;
  onShowToast: (text: string, isError?: boolean) => void;
}

export function MediaLightboxModal({
  previewItem,
  previewIndex,
  totalCount,
  overviewData,
  targetDto,
  strings,
  onClose,
  onStep,
  onExportItem,
  onShowToast,
}: MediaLightboxModalProps) {
  return (
    <AnimatePresence>
      {previewItem && overviewData && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.16 }}
          onClick={onClose}
          className="fixed inset-0 z-50 flex flex-col items-center justify-center bg-black/80 p-4 backdrop-blur-md"
        >
          <motion.div
            initial={{ scale: 0.95, opacity: 0 }}
            animate={{ scale: 1, opacity: 1 }}
            exit={{ scale: 0.96, opacity: 0 }}
            transition={SPRING_SMOOTH}
            onClick={(e) => e.stopPropagation()}
            className="flex max-h-full w-full max-w-[min(92vw,860px)] flex-col overflow-hidden rounded-[18px] border border-white/15 bg-[#15171e] shadow-2xl"
          >
            <div className="flex items-center justify-between border-b border-white/10 px-3.5 py-2.5">
              <div className="min-w-0">
                <div className="truncate text-[13px] font-semibold text-white">
                  {previewItem.name}
                </div>
                <div className="text-[11px] tabular-nums text-white/60">
                  {formatBytes(previewItem.size_bytes)} · {previewItem.modified_label}
                </div>
              </div>
              <button
                type="button"
                onClick={onClose}
                className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-white/10 text-white/80 hover:bg-white/20"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="relative flex min-h-[260px] flex-1 items-center justify-center bg-black/50 p-3">
              {previewItem.kind === "video" ? (
                <div className="flex flex-col items-center gap-3 py-8 text-center text-white/80">
                  <Film className="h-12 w-12 text-[#0a84ff]" />
                  <p className="max-w-[260px] text-[12.5px]">{strings.previewVideoHint}</p>
                </div>
              ) : (
                <img
                  src={buildPreviewUrl(
                    overviewData.target.platform,
                    overviewData.target.transportId,
                    previewItem.remote_path,
                  )}
                  alt={previewItem.name}
                  className="max-h-[min(70vh,680px)] max-w-full rounded-xl object-contain"
                />
              )}

              {previewIndex !== null && previewIndex > 0 && (
                <button
                  type="button"
                  onClick={() => onStep(previewIndex - 1)}
                  className="absolute left-2 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-black/60 text-white hover:bg-black/80"
                >
                  <ChevronLeft className="h-4 w-4" />
                </button>
              )}
              {previewIndex !== null && previewIndex + 1 < totalCount && (
                <button
                  type="button"
                  onClick={() => onStep(previewIndex + 1)}
                  className="absolute right-2 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-black/60 text-white hover:bg-black/80"
                >
                  <ChevronRight className="h-4 w-4" />
                </button>
              )}
            </div>

            <div className="flex items-center justify-between gap-2 border-t border-white/10 px-3.5 py-2.5">
              <IosButton
                variant="secondary"
                size="xs"
                onClick={async () => {
                  try {
                    await api.openMediaExternal(targetDto, previewItem);
                  } catch (e) {
                    onShowToast(String(e), true);
                  }
                }}
              >
                <ExternalLink className="h-3.5 w-3.5" />
                {strings.btnOpenExternal}
              </IosButton>
              <IosButton variant="primary" size="xs" onClick={() => onExportItem(previewItem)}>
                <Download className="h-3.5 w-3.5" />
                {strings.btnDownload}
              </IosButton>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
