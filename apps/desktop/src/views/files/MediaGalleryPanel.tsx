import { useVirtualizer } from "@tanstack/react-virtual";
import { Check, Download, Film, Image as ImageIcon } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { GlassCard } from "../../components/apple/GlassCard";
import { IosButton } from "../../components/apple/IosButton";
import { IosSegmented } from "../../components/apple/IosSegmented";
import { formatBytes } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import { buildThumbUrl } from "../../lib/tauri";
import type {
  FileOverviewResponse,
  MediaFilter,
  MediaItem,
  MediaViewMode,
} from "../../lib/types";

interface MediaGalleryPanelProps {
  overviewData: FileOverviewResponse;
  filteredMedia: MediaItem[];
  selectedPaths: Set<string>;
  selectedItems: MediaItem[];
  mediaFilter: MediaFilter;
  mediaViewMode: MediaViewMode;
  skipExisting: boolean;
  transferActive: boolean;
  strings: UiStrings;
  onChangeFilter: (filter: MediaFilter) => void;
  onToggleSelect: (path: string) => void;
  onToggleSelectAll: () => void;
  onToggleSkipExisting: () => void;
  onExportMedia: (items: MediaItem[], skipExisting: boolean) => void;
  onOpenPreview: (index: number) => void;
}

export function MediaGalleryPanel({
  overviewData,
  filteredMedia,
  selectedPaths,
  selectedItems,
  mediaFilter,
  mediaViewMode,
  skipExisting,
  transferActive,
  strings,
  onChangeFilter,
  onToggleSelect,
  onToggleSelectAll,
  onToggleSkipExisting,
  onExportMedia,
  onOpenPreview,
}: MediaGalleryPanelProps) {
  const localExported = overviewData.localExportedFiles;
  const isSavedLocally = (item: MediaItem) =>
    localExported[item.name] !== undefined && localExported[item.name] === item.size_bytes;

  // Responsive Virtualizer for Apple Photos Grid (4 → 5/6/8/10 columns by width)
  const gridParentRef = useRef<HTMLDivElement | null>(null);
  const [gridContainerWidth, setGridContainerWidth] = useState(460);

  useEffect(() => {
    const el = gridParentRef.current;
    if (!el) return;
    const updateWidth = () => {
      const next = el.clientWidth;
      if (next > 0) setGridContainerWidth(next);
    };
    updateWidth();
    const ro = new ResizeObserver(updateWidth);
    ro.observe(el);
    return () => ro.disconnect();
  }, [mediaViewMode, filteredMedia.length]);

  const gridCols =
    gridContainerWidth >= 1280
      ? 10
      : gridContainerWidth >= 1020
        ? 8
        : gridContainerWidth >= 780
          ? 6
          : gridContainerWidth >= 580
            ? 5
            : 4;

  const gridRowHeight = Math.max(
    104,
    Math.min(168, Math.floor((gridContainerWidth - (gridCols - 1) * 6) / gridCols) + 6),
  );

  const rowCount =
    mediaViewMode === "grid" ? Math.ceil(filteredMedia.length / gridCols) : filteredMedia.length;
  const rowVirtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => gridParentRef.current,
    estimateSize: () => (mediaViewMode === "grid" ? gridRowHeight : 48),
    overscan: 3,
  });

  useEffect(() => {
    rowVirtualizer.measure();
  }, [rowVirtualizer, gridCols, gridRowHeight, mediaViewMode]);

  return (
    <GlassCard className="space-y-2.5 p-3">
      {/* Filter + Export Actions */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <IosSegmented<MediaFilter>
          layoutId="media-filter-pill"
          value={mediaFilter}
          onChange={onChangeFilter}
          options={[
            { value: "all", label: strings.filterAll },
            { value: "photos", label: strings.filterPhotos },
            { value: "videos", label: strings.filterVideos },
          ]}
        />

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onToggleSelectAll}
            className="cursor-pointer text-[11.5px] font-semibold text-[var(--accent)] hover:underline"
          >
            {selectedItems.length > 0 ? strings.btnClearSelect : strings.btnSelectAll}
          </button>

          <IosButton
            variant="primary"
            size="xs"
            disabled={filteredMedia.length === 0 || transferActive}
            onClick={() => {
              const batch = selectedItems.length > 0 ? selectedItems : filteredMedia;
              onExportMedia(batch, skipExisting);
            }}
          >
            <Download className="h-3 w-3" />
            {selectedItems.length > 0
              ? strings.btnExportSelected(selectedItems.length)
              : strings.btnExportNew}
          </IosButton>
        </div>
      </div>

      <button
        type="button"
        onClick={onToggleSkipExisting}
        className="flex cursor-pointer items-center gap-2 text-[11.5px] font-medium text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
      >
        <span
          className="flex h-4 w-4 items-center justify-center rounded-[5px] transition-colors"
          style={{
            backgroundColor: skipExisting ? "var(--accent)" : "transparent",
            border: `1.5px solid ${skipExisting ? "var(--accent)" : "var(--text-tertiary)"}`,
          }}
        >
          {skipExisting && <Check className="h-2.5 w-2.5 text-white" strokeWidth={3} />}
        </span>
        {strings.skipExistingLabel}
      </button>

      {/* Virtualized Responsive Apple Photos Grid or List */}
      {filteredMedia.length === 0 ? (
        <div className="py-10 text-center text-[12.5px] text-[var(--text-tertiary)]">
          {strings.emptyMedia}
        </div>
      ) : (
        <div
          ref={gridParentRef}
          className="apple-scroll h-[clamp(288px,calc(100vh-370px),720px)] rounded-[12px] pr-1"
        >
          <div
            className="relative w-full"
            style={{ height: `${rowVirtualizer.getTotalSize()}px` }}
          >
            {rowVirtualizer.getVirtualItems().map((vRow) => {
              if (mediaViewMode === "list") {
                const item = filteredMedia[vRow.index];
                if (!item) return null;
                const checked = selectedPaths.has(item.remote_path);
                const saved = isSavedLocally(item);
                return (
                  <div
                    key={item.remote_path}
                    style={{
                      position: "absolute",
                      top: 0,
                      left: 0,
                      width: "100%",
                      height: `${vRow.size}px`,
                      transform: `translateY(${vRow.start}px)`,
                    }}
                    className="flex items-center gap-2.5 rounded-[10px] px-2 transition-colors hover:bg-[var(--surface-subtle)]"
                  >
                    <button
                      type="button"
                      onClick={() => onToggleSelect(item.remote_path)}
                      className="flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded-[5px]"
                      style={{
                        backgroundColor: checked ? "var(--accent)" : "transparent",
                        border: `1.5px solid ${checked ? "var(--accent)" : "var(--text-tertiary)"}`,
                      }}
                    >
                      {checked && <Check className="h-3 w-3 text-white" strokeWidth={3} />}
                    </button>
                    {item.kind === "video" ? (
                      <Film className="h-4 w-4 shrink-0 text-[var(--accent)]" />
                    ) : (
                      <ImageIcon className="h-4 w-4 shrink-0 text-[var(--text-secondary)]" />
                    )}
                    <button
                      type="button"
                      onClick={() => onOpenPreview(vRow.index)}
                      className="min-w-0 flex-1 cursor-pointer text-left"
                    >
                      <div className="truncate text-[12.5px] font-medium text-[var(--text-primary)]">
                        {item.name}
                      </div>
                      <div className="text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
                        {item.modified_label} · {formatBytes(item.size_bytes)}
                      </div>
                    </button>
                    {saved && (
                      <span
                        className="rounded-md px-1.5 py-0.5 text-[10px] font-semibold"
                        style={{
                          backgroundColor: "var(--green-soft)",
                          color: "var(--green)",
                        }}
                      >
                        {strings.badgeSaved}
                      </span>
                    )}
                  </div>
                );
              }

              // Responsive Photo Grid Row
              const startIdx = vRow.index * gridCols;
              const slice = filteredMedia.slice(startIdx, startIdx + gridCols);
              return (
                <div
                  key={vRow.key}
                  style={{
                    position: "absolute",
                    top: 0,
                    left: 0,
                    width: "100%",
                    height: `${vRow.size}px`,
                    transform: `translateY(${vRow.start}px)`,
                    gridTemplateColumns: `repeat(${gridCols}, minmax(0, 1fr))`,
                  }}
                  className="grid gap-1.5 pb-1.5"
                >
                  {slice.map((item, colIdx) => {
                    const absIndex = startIdx + colIdx;
                    const checked = selectedPaths.has(item.remote_path);
                    const saved = isSavedLocally(item);
                    const thumbSrc = buildThumbUrl(
                      overviewData.target.platform,
                      overviewData.target.physicalId,
                      overviewData.target.transportId,
                      item.remote_path,
                    );
                    return (
                      <div
                        key={item.remote_path}
                        className="group relative h-full w-full overflow-hidden rounded-[10px]"
                        style={{
                          backgroundColor: "var(--surface-subtle)",
                          border: checked
                            ? "2px solid var(--accent)"
                            : "1px solid var(--card-border)",
                        }}
                      >
                        <button
                          type="button"
                          onClick={() => onOpenPreview(absIndex)}
                          className="relative flex h-full w-full cursor-pointer items-center justify-center"
                        >
                          <span className="pointer-events-none flex flex-col items-center justify-center gap-1 text-[var(--text-tertiary)]">
                            {item.kind === "video" ? (
                              <Film className="h-5 w-5 opacity-65" />
                            ) : (
                              <ImageIcon className="h-5 w-5 opacity-55" />
                            )}
                          </span>
                          <img
                            src={thumbSrc}
                            alt={item.name}
                            loading="lazy"
                            decoding="async"
                            className="absolute inset-0 h-full w-full object-cover transition-transform duration-200 group-hover:scale-105"
                            onError={(e) => {
                              (e.currentTarget as HTMLImageElement).style.display = "none";
                            }}
                          />
                        </button>

                        {/* Select checkbox */}
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            onToggleSelect(item.remote_path);
                          }}
                          className={`absolute top-1.5 right-1.5 flex h-5 w-5 cursor-pointer items-center justify-center rounded-full transition-opacity ${
                            checked ? "opacity-100" : "opacity-0 group-hover:opacity-100"
                          }`}
                          style={{
                            backgroundColor: checked ? "var(--accent)" : "rgba(0,0,0,0.52)",
                            border: "1.5px solid rgba(255,255,255,0.85)",
                          }}
                        >
                          {checked && <Check className="h-3 w-3 text-white" strokeWidth={3} />}
                        </button>

                        {/* Video / Saved badges */}
                        <div className="pointer-events-none absolute right-1.5 bottom-1.5 left-1.5 flex items-center justify-between">
                          {item.kind === "video" ? (
                            <span className="inline-flex items-center gap-0.5 rounded-md bg-black/65 px-1.5 py-0.5 text-[9.5px] font-semibold text-white">
                              <Film className="h-2.5 w-2.5" />
                              Video
                            </span>
                          ) : (
                            <span />
                          )}
                          {saved && (
                            <span className="flex h-4 w-4 items-center justify-center rounded-full bg-[#30d158] text-white">
                              <Check className="h-2.5 w-2.5" strokeWidth={3} />
                            </span>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              );
            })}
          </div>
        </div>
      )}
    </GlassCard>
  );
}
