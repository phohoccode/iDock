import { useVirtualizer } from "@tanstack/react-virtual";
import {
  Check,
  ChevronLeft,
  ChevronRight,
  Download,
  ExternalLink,
  File,
  Film,
  Folder,
  FolderOpen,
  FolderPlus,
  Grid2x2,
  HardDrive,
  Image as ImageIcon,
  List,
  Loader2,
  RefreshCw,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useMemo, useRef, useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSegmented } from "../components/apple/IosSegmented";
import { formatBytes } from "../lib/format";
import type { UiStrings } from "../lib/i18n";
import { EASE_APPLE, SPRING_SMOOTH } from "../lib/motion";
import { api, buildPreviewUrl, buildThumbUrl } from "../lib/tauri";
import type {
  FileBridgeTransportMode,
  FileOverviewResponse,
  MediaFilter,
  MediaItem,
  MediaViewMode,
  MergedDevice,
  RemoteFileEntry,
  TransferProgress,
  TransferSummary,
} from "../lib/types";

interface FilesViewProps {
  devices: MergedDevice[];
  selectedDeviceKey: string | null;
  onSelectDeviceKey: (key: string) => void;
  transportMode: FileBridgeTransportMode;
  onChangeTransportMode: (mode: FileBridgeTransportMode) => void;
  mediaViewMode: MediaViewMode;
  onChangeMediaViewMode: (mode: MediaViewMode) => void;
  exportDir: string;
  onExportDirChanged: (dir: string) => void;
  overviewData: FileOverviewResponse | null;
  loading: boolean;
  error: string | null;
  onRefresh: (invalidate?: boolean) => void;
  transferProgress: TransferProgress | null;
  transferSummary: TransferSummary | null;
  onDismissSummary: () => void;
  onExportMedia: (items: MediaItem[], skipExisting: boolean) => void;
  onUploadFiles: (bundleId: string, appName: string, remoteDir: string, paths: string[]) => void;
  onDownloadAppFile: (bundleId: string, remotePath: string, sizeBytes: number) => void;
  onShowToast: (text: string, isError?: boolean) => void;
  strings: UiStrings;
  appDirRefreshTick: number;
}

export function FilesView({
  devices,
  selectedDeviceKey,
  onSelectDeviceKey,
  transportMode,
  onChangeTransportMode,
  mediaViewMode,
  onChangeMediaViewMode,
  exportDir,
  onExportDirChanged,
  overviewData,
  loading,
  error,
  onRefresh,
  transferProgress,
  transferSummary,
  onDismissSummary,
  onExportMedia,
  onUploadFiles,
  onDownloadAppFile,
  onShowToast,
  strings,
  appDirRefreshTick,
}: FilesViewProps) {
  const [subTab, setSubTab] = useState<"media" | "apps">("media");
  const [mediaFilter, setMediaFilter] = useState<MediaFilter>("all");
  const [skipExisting, setSkipExisting] = useState(true);
  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(new Set());
  const [previewIndex, setPreviewIndex] = useState<number | null>(null);

  // iDock Folder / Shareable App state
  const [selectedBundle, setSelectedBundle] = useState<string>("");
  const [currentDir, setCurrentDir] = useState<string>("/Documents/iDock");
  const [entries, setEntries] = useState<RemoteFileEntry[]>([]);
  const [entriesLoading, setEntriesLoading] = useState(false);
  const [showNewFolder, setShowNewFolder] = useState(false);
  const [newFolderName, setNewFolderName] = useState("");
  const [confirmDelete, setConfirmDelete] = useState<RemoteFileEntry | null>(null);

  const targetDto = useMemo(
    () => ({
      physicalId: overviewData?.target.physicalId ?? selectedDeviceKey,
      transportMode,
    }),
    [overviewData?.target.physicalId, selectedDeviceKey, transportMode],
  );

  // Reset transient selections & lightbox when target device or transport changes
  useEffect(() => {
    setSelectedPaths(new Set());
    setPreviewIndex(null);
    setConfirmDelete(null);
  }, [overviewData?.target.physicalId, transportMode]);

  // Auto-select default shareable app when overview loads
  useEffect(() => {
    const apps = overviewData?.overview.apps ?? [];
    if (apps.length === 0) {
      setSelectedBundle("");
      return;
    }
    const defaultRoot = overviewData?.target.platform === "android" ? "/" : "/Documents/iDock";
    if (!selectedBundle || !apps.some((a) => a.bundle_id === selectedBundle)) {
      const first = apps[0];
      setSelectedBundle(first.bundle_id);
      setCurrentDir(defaultRoot);
    }
  }, [overviewData, selectedBundle]);

  // Fetch folder contents whenever subTab === "apps" and target/dir changes
  useEffect(() => {
    if (subTab !== "apps" || !selectedBundle || !overviewData) return;
    let cancelled = false;
    setEntriesLoading(true);
    api
      .listAppDocuments(targetDto, selectedBundle, currentDir)
      .then((list) => {
        if (!cancelled) setEntries(list);
      })
      .catch((e) => {
        if (!cancelled) onShowToast(String(e), true);
      })
      .finally(() => {
        if (!cancelled) setEntriesLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [subTab, selectedBundle, currentDir, targetDto, overviewData, appDirRefreshTick, onShowToast]);

  const filteredMedia = useMemo(() => {
    const all = overviewData?.overview.media ?? [];
    if (mediaFilter === "photos") return all.filter((m) => m.kind === "photo");
    if (mediaFilter === "videos") return all.filter((m) => m.kind === "video");
    return all;
  }, [overviewData, mediaFilter]);

  const localExported = overviewData?.localExportedFiles ?? {};

  const isSavedLocally = (item: MediaItem) =>
    localExported[item.name] !== undefined && localExported[item.name] === item.size_bytes;

  // Virtualizer for 4-column Apple Photos Grid
  const gridParentRef = useRef<HTMLDivElement | null>(null);
  const rowCount = mediaViewMode === "grid" ? Math.ceil(filteredMedia.length / 4) : filteredMedia.length;
  const rowVirtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => gridParentRef.current,
    estimateSize: () => (mediaViewMode === "grid" ? 116 : 48),
    overscan: 3,
  });

  // Keyboard navigation in Lightbox
  useEffect(() => {
    if (previewIndex === null) return;
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setPreviewIndex(null);
      } else if (e.key === "ArrowRight") {
        setPreviewIndex((i) => (i !== null && i + 1 < filteredMedia.length ? i + 1 : i));
      } else if (e.key === "ArrowLeft") {
        setPreviewIndex((i) => (i !== null && i > 0 ? i - 1 : i));
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [previewIndex, filteredMedia.length]);

  const toggleSelect = (path: string) => {
    setSelectedPaths((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  const selectedItems = useMemo(
    () => filteredMedia.filter((m) => selectedPaths.has(m.remote_path)),
    [filteredMedia, selectedPaths],
  );

  const selectedAppName =
    overviewData?.overview.apps.find((a) => a.bundle_id === selectedBundle)?.display_name ??
    "iDock";

  const handleCreateFolder = async () => {
    const trimmed = newFolderName.trim();
    if (!trimmed || !selectedBundle) return;
    try {
      await api.createAppFolder(targetDto, selectedBundle, currentDir, trimmed);
      setShowNewFolder(false);
      setNewFolderName("");
      const list = await api.listAppDocuments(targetDto, selectedBundle, currentDir);
      setEntries(list);
    } catch (e) {
      onShowToast(String(e), true);
    }
  };

  const handleConfirmDelete = async () => {
    if (!confirmDelete || !selectedBundle) return;
    try {
      await api.deleteAppEntry(targetDto, selectedBundle, confirmDelete.path, confirmDelete.is_dir);
      setConfirmDelete(null);
      const list = await api.listAppDocuments(targetDto, selectedBundle, currentDir);
      setEntries(list);
    } catch (e) {
      onShowToast(String(e), true);
    }
  };

  const handlePickAndUpload = async () => {
    if (!selectedBundle) return;
    try {
      const paths = await api.pickUploadFiles();
      if (paths.length > 0) {
        onUploadFiles(selectedBundle, selectedAppName, currentDir, paths);
      }
    } catch (e) {
      onShowToast(String(e), true);
    }
  };

  const storage = overviewData?.overview.storage;
  const usedBytes = storage ? Math.max(0, storage.total_bytes - storage.free_bytes) : 0;
  const usedPct = storage && storage.total_bytes > 0 ? Math.min(100, (usedBytes / storage.total_bytes) * 100) : 0;

  const previewItem = previewIndex !== null ? filteredMedia[previewIndex] ?? null : null;

  return (
    <div className="space-y-3 pb-2">
      {/* Header + Transport Selector */}
      <SectionHeader
        title={strings.sectionFiles}
        right={
          <div className="flex items-center gap-1.5">
            <IosSegmented<FileBridgeTransportMode>
              layoutId="file-transport-pill"
              value={transportMode}
              onChange={onChangeTransportMode}
              options={[
                { value: "auto", label: strings.transportAuto },
                { value: "usb", label: strings.transportUsb },
                { value: "wifi", label: strings.transportWifi },
              ]}
            />
            <button
              type="button"
              disabled={loading}
              onClick={() => onRefresh(true)}
              className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110 disabled:opacity-45"
              style={{
                backgroundColor: "var(--surface-subtle)",
                border: "1px solid var(--card-border)",
                color: "var(--text-primary)",
              }}
            >
              <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} />
            </button>
          </div>
        }
      />

      {/* Multi-device switcher (when 2+ phones are connected) */}
      {devices.length > 1 && (
        <div className="flex flex-wrap items-center gap-1.5">
          {devices.map((d) => {
            const active =
              (overviewData?.target.physicalId ?? selectedDeviceKey) === d.physicalId;
            return (
              <button
                key={d.physicalId}
                type="button"
                onClick={() => onSelectDeviceKey(d.physicalId)}
                className="cursor-pointer rounded-full px-3 py-1 text-[12px] font-medium transition-colors"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : "var(--surface-subtle)",
                  color: active ? "var(--accent)" : "var(--text-secondary)",
                  border: `1px solid ${active ? "var(--accent-border)" : "var(--card-border)"}`,
                }}
              >
                {d.name}
              </button>
            );
          })}
        </div>
      )}

      {/* Live Transfer Progress Card */}
      <AnimatePresence>
        {transferProgress && (
          <motion.div
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={EASE_APPLE}
          >
            <GlassCard className="p-3">
              <div className="flex items-center justify-between gap-2 text-[12px]">
                <span className="truncate font-semibold text-[var(--text-primary)]">
                  {transferProgress.direction === "download"
                    ? strings.transferringDownload
                    : strings.transferringUpload}
                </span>
                <IosButton variant="danger" size="xs" onClick={() => void api.cancelTransfer()}>
                  {strings.transferCancel}
                </IosButton>
              </div>
              <div className="mt-1 truncate text-[11px] text-[var(--text-secondary)]">
                {transferProgress.current_file} ({transferProgress.files_done}/
                {transferProgress.files_total}) · {transferProgress.speed_mbps.toFixed(1)} MB/s
              </div>
              <div
                className="mt-2 h-1.5 w-full overflow-hidden rounded-full"
                style={{ backgroundColor: "var(--surface-active)" }}
              >
                <div
                  className="h-full rounded-full transition-all duration-150"
                  style={{
                    width: `${
                      transferProgress.bytes_total > 0
                        ? Math.round((transferProgress.bytes_done / transferProgress.bytes_total) * 100)
                        : Math.round(
                            (transferProgress.files_done / Math.max(1, transferProgress.files_total)) *
                              100,
                          )
                    }%`,
                    backgroundColor: "var(--accent)",
                  }}
                />
              </div>
            </GlassCard>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Transfer Completed Summary */}
      <AnimatePresence>
        {transferSummary && !transferProgress && (
          <motion.div
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            className="flex items-center justify-between gap-2 rounded-[16px] px-3.5 py-2.5 text-[12px]"
            style={{
              backgroundColor: transferSummary.cancelled
                ? "var(--amber-soft)"
                : "var(--green-soft)",
              border: `1px solid ${transferSummary.cancelled ? "var(--amber-border)" : "var(--green-border)"}`,
              color: transferSummary.cancelled ? "var(--amber)" : "var(--green)",
            }}
          >
            <span className="truncate font-medium">
              {transferSummary.cancelled
                ? strings.transferCancelled
                : strings.transferDone(
                    transferSummary.files_succeeded,
                    transferSummary.files_skipped,
                  )}
            </span>
            <div className="flex items-center gap-1.5">
              {transferSummary.destination_path && (
                <IosButton
                  variant="secondary"
                  size="xs"
                  onClick={() => void api.openFolder(transferSummary.destination_path!)}
                >
                  {strings.btnOpenFolder}
                </IosButton>
              )}
              <button
                type="button"
                onClick={onDismissSummary}
                className="cursor-pointer rounded-full p-1 opacity-75 hover:opacity-100"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Loading or Error state */}
      {loading && !overviewData ? (
        <GlassCard className="flex flex-col items-center justify-center py-12 text-center">
          <Loader2 className="mb-3 h-6 w-6 animate-spin text-[var(--accent)]" />
          <p className="text-[13px] font-medium text-[var(--text-secondary)]">
            {strings.loadingFiles}
          </p>
        </GlassCard>
      ) : error && !overviewData ? (
        <GlassCard className="space-y-3 py-6 text-center">
          <p className="mx-auto max-w-[360px] text-[12.5px] leading-relaxed text-[var(--text-secondary)]">
            {error}
          </p>
          <div className="flex flex-wrap items-center justify-center gap-2">
            {transportMode !== "auto" && (
              <IosButton
                variant="primary"
                size="sm"
                onClick={() => onChangeTransportMode("auto")}
              >
                {strings.btnSwitchToAuto}
              </IosButton>
            )}
            <IosButton
              variant={transportMode === "auto" ? "primary" : "secondary"}
              size="sm"
              onClick={() => onRefresh(true)}
            >
              <RefreshCw className="h-3.5 w-3.5" />
              {strings.btnRescan}
            </IosButton>
          </div>
        </GlassCard>
      ) : overviewData ? (
        <>
          {/* Storage & Export Destination Card */}
          <GlassCard className="space-y-2.5 p-3.5">
            {storage && (
              <div>
                <div className="flex items-center justify-between text-[12px]">
                  <span className="flex items-center gap-1.5 font-semibold text-[var(--text-primary)]">
                    <HardDrive className="h-3.5 w-3.5 text-[var(--accent)]" />
                    {overviewData.target.displayName}
                    <span
                      className="rounded-full px-1.5 py-0.5 text-[10px] font-semibold uppercase"
                      style={{
                        backgroundColor: overviewData.target.isWifi
                          ? "var(--green-soft)"
                          : "var(--accent-soft)",
                        color: overviewData.target.isWifi ? "var(--green)" : "var(--accent)",
                      }}
                    >
                      {overviewData.target.isWifi ? "Wi-Fi" : "USB"}
                    </span>
                  </span>
                  <span className="tabular-nums text-[11px] text-[var(--text-secondary)]">
                    {strings.storageFree(formatBytes(storage.free_bytes))}
                  </span>
                </div>
                <div
                  className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full"
                  style={{ backgroundColor: "var(--surface-active)" }}
                >
                  <div
                    className="h-full rounded-full transition-all duration-300"
                    style={{
                      width: `${usedPct}%`,
                      backgroundColor: usedPct > 90 ? "var(--red)" : "var(--accent)",
                    }}
                  />
                </div>
                <div className="mt-1 text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
                  {strings.storageUsedOf(formatBytes(usedBytes), formatBytes(storage.total_bytes))}
                </div>
              </div>
            )}

            <div
              className="flex items-center justify-between gap-2 pt-2 text-[11.5px]"
              style={{ borderTop: "1px solid var(--divider)" }}
            >
              <span className="min-w-0 flex-1 truncate text-[var(--text-secondary)]">
                <span className="text-[var(--text-tertiary)]">{strings.exportFolderLabel}: </span>
                {exportDir}
              </span>
              <div className="flex shrink-0 items-center gap-1">
                <IosButton
                  variant="secondary"
                  size="xs"
                  onClick={async () => {
                    const picked = await api.pickExportFolder();
                    if (picked) onExportDirChanged(picked);
                  }}
                >
                  {strings.btnChangeFolder}
                </IosButton>
                <IosButton
                  variant="secondary"
                  size="xs"
                  onClick={() => void api.openFolder(exportDir)}
                >
                  <FolderOpen className="h-3 w-3" />
                  {strings.btnOpenFolder}
                </IosButton>
              </div>
            </div>
          </GlassCard>

          {/* Sub-Tab Switcher: Photos & Videos vs iDock Folder */}
          <div className="flex items-center justify-between gap-2">
            <IosSegmented<"media" | "apps">
              layoutId="files-subtab-pill"
              value={subTab}
              onChange={setSubTab}
              size="sm"
              options={[
                {
                  value: "media",
                  label: `${strings.subTabPhotos} (${overviewData.overview.media.length})`,
                },
                { value: "apps", label: strings.subTabIdockFolder },
              ]}
            />

            {subTab === "media" && (
              <div className="flex items-center gap-1">
                <button
                  type="button"
                  title={strings.viewGrid}
                  onClick={() => onChangeMediaViewMode("grid")}
                  className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full"
                  style={{
                    backgroundColor:
                      mediaViewMode === "grid" ? "var(--accent-soft)" : "var(--surface-subtle)",
                    color: mediaViewMode === "grid" ? "var(--accent)" : "var(--text-secondary)",
                  }}
                >
                  <Grid2x2 className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  title={strings.viewList}
                  onClick={() => onChangeMediaViewMode("list")}
                  className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full"
                  style={{
                    backgroundColor:
                      mediaViewMode === "list" ? "var(--accent-soft)" : "var(--surface-subtle)",
                    color: mediaViewMode === "list" ? "var(--accent)" : "var(--text-secondary)",
                  }}
                >
                  <List className="h-3.5 w-3.5" />
                </button>
              </div>
            )}
          </div>

          {/* SUB-TAB 1: PHOTOS & VIDEOS */}
          {subTab === "media" && (
            <GlassCard className="space-y-2.5 p-3">
              {/* Filter + Export Actions */}
              <div className="flex flex-wrap items-center justify-between gap-2">
                <IosSegmented<MediaFilter>
                  layoutId="media-filter-pill"
                  value={mediaFilter}
                  onChange={setMediaFilter}
                  options={[
                    { value: "all", label: strings.filterAll },
                    { value: "photos", label: strings.filterPhotos },
                    { value: "videos", label: strings.filterVideos },
                  ]}
                />

                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => {
                      if (selectedItems.length === filteredMedia.length && filteredMedia.length > 0) {
                        setSelectedPaths(new Set());
                      } else {
                        setSelectedPaths(new Set(filteredMedia.map((m) => m.remote_path)));
                      }
                    }}
                    className="cursor-pointer text-[11.5px] font-medium text-[var(--accent)] hover:underline"
                  >
                    {selectedItems.length > 0 ? strings.btnClearSelect : strings.btnSelectAll}
                  </button>

                  <IosButton
                    variant="primary"
                    size="xs"
                    disabled={filteredMedia.length === 0 || transferProgress !== null}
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
                onClick={() => setSkipExisting((v) => !v)}
                className="flex cursor-pointer items-center gap-2 text-[11.5px] text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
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

              {/* Virtualized 4-Column Apple Photos Grid or List */}
              {filteredMedia.length === 0 ? (
                <div className="py-10 text-center text-[12.5px] text-[var(--text-tertiary)]">
                  {strings.emptyMedia}
                </div>
              ) : (
                <div
                  ref={gridParentRef}
                  className="apple-scroll h-[288px] rounded-[14px] pr-1"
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
                            className="flex items-center gap-2.5 rounded-[12px] px-2 transition-colors hover:bg-[var(--surface-hover)]"
                          >
                            <button
                              type="button"
                              onClick={() => toggleSelect(item.remote_path)}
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
                              onClick={() => setPreviewIndex(vRow.index)}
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
                                className="rounded-full px-2 py-0.5 text-[10px] font-semibold"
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

                      // 4-column Photo Grid Row
                      const startIdx = vRow.index * 4;
                      const slice = filteredMedia.slice(startIdx, startIdx + 4);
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
                          }}
                          className="grid grid-cols-4 gap-1.5 pb-1.5"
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
                                className="group relative h-full w-full overflow-hidden rounded-[12px]"
                                style={{
                                  backgroundColor: "var(--surface-subtle)",
                                  border: checked
                                    ? "2px solid var(--accent)"
                                    : "1px solid var(--card-border)",
                                }}
                              >
                                <button
                                  type="button"
                                  onClick={() => setPreviewIndex(absIndex)}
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
                                    toggleSelect(item.remote_path);
                                  }}
                                  className={`absolute top-1.5 right-1.5 flex h-5 w-5 cursor-pointer items-center justify-center rounded-full transition-opacity ${
                                    checked ? "opacity-100" : "opacity-0 group-hover:opacity-100"
                                  }`}
                                  style={{
                                    backgroundColor: checked
                                      ? "var(--accent)"
                                      : "rgba(0,0,0,0.52)",
                                    border: "1.5px solid rgba(255,255,255,0.85)",
                                  }}
                                >
                                  {checked && (
                                    <Check className="h-3 w-3 text-white" strokeWidth={3} />
                                  )}
                                </button>

                                {/* Video / Saved badges */}
                                <div className="pointer-events-none absolute right-1.5 bottom-1.5 left-1.5 flex items-center justify-between">
                                  {item.kind === "video" ? (
                                    <span className="inline-flex items-center gap-0.5 rounded-full bg-black/65 px-1.5 py-0.5 text-[9.5px] font-semibold text-white">
                                      <Film className="h-2.5 w-2.5" />
                                      Video
                                    </span>
                                  ) : (
                                    <span />
                                  )}
                                  {saved && (
                                    <span className="flex h-4 w-4 items-center justify-center rounded-full bg-[#30d158] text-white shadow">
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
          )}

          {/* SUB-TAB 2: iDOCK FOLDER */}
          {subTab === "apps" && (
            <GlassCard className="space-y-3 p-3">
              {/* Location Picker & Actions */}
              <div className="flex flex-wrap items-center justify-between gap-2">
                {overviewData.overview.apps.length > 0 && (
                  <select
                    value={selectedBundle}
                    onChange={(e) => {
                      setSelectedBundle(e.target.value);
                      setCurrentDir(
                        overviewData.target.platform === "android" ? "/" : "/Documents/iDock",
                      );
                    }}
                    className="h-8 max-w-[190px] cursor-pointer rounded-full px-3 text-[12px] font-medium outline-none"
                    style={{
                      backgroundColor: "var(--surface-subtle)",
                      color: "var(--text-primary)",
                      border: "1px solid var(--card-border)",
                    }}
                  >
                    {overviewData.overview.apps.map((app) => (
                      <option key={app.bundle_id} value={app.bundle_id}>
                        {app.display_name}
                      </option>
                    ))}
                  </select>
                )}

                <div className="flex items-center gap-1.5">
                  <IosButton
                    variant="secondary"
                    size="xs"
                    onClick={() => setShowNewFolder((v) => !v)}
                  >
                    <FolderPlus className="h-3.5 w-3.5" />
                    {strings.btnNewFolder}
                  </IosButton>
                  <IosButton variant="primary" size="xs" onClick={handlePickAndUpload}>
                    <Upload className="h-3.5 w-3.5" />
                    {strings.btnUploadFiles}
                  </IosButton>
                </div>
              </div>

              {/* Breadcrumb */}
              <div className="flex items-center gap-1.5 text-[11.5px] text-[var(--text-secondary)]">
                {currentDir !== "/" && currentDir !== "/Documents/iDock" && (
                  <button
                    type="button"
                    onClick={() => {
                      const parent = currentDir.split("/").slice(0, -1).join("/") || "/";
                      setCurrentDir(parent);
                    }}
                    className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full hover:bg-[var(--surface-hover)]"
                  >
                    <ChevronLeft className="h-3.5 w-3.5" />
                  </button>
                )}
                <span className="truncate font-mono text-[11px]">{currentDir}</span>
              </div>

              {/* Inline New Folder Input */}
              <AnimatePresence>
                {showNewFolder && (
                  <motion.div
                    initial={{ opacity: 0, height: 0 }}
                    animate={{ opacity: 1, height: "auto" }}
                    exit={{ opacity: 0, height: 0 }}
                    className="flex items-center gap-1.5 overflow-hidden"
                  >
                    <input
                      type="text"
                      value={newFolderName}
                      onChange={(e) => setNewFolderName(e.target.value)}
                      onKeyDown={(e) => e.key === "Enter" && void handleCreateFolder()}
                      placeholder={strings.newFolderPlaceholder}
                      className="h-8 flex-1 rounded-full px-3 text-[12px] outline-none"
                      style={{
                        backgroundColor: "var(--surface-subtle)",
                        color: "var(--text-primary)",
                        border: "1px solid var(--card-border)",
                      }}
                    />
                    <IosButton variant="primary" size="xs" onClick={() => void handleCreateFolder()}>
                      {strings.btnCreate}
                    </IosButton>
                    <IosButton variant="ghost" size="xs" onClick={() => setShowNewFolder(false)}>
                      {strings.btnCancel}
                    </IosButton>
                  </motion.div>
                )}
              </AnimatePresence>

              {/* Entries List */}
              {entriesLoading ? (
                <div className="flex justify-center py-10">
                  <Loader2 className="h-5 w-5 animate-spin text-[var(--accent)]" />
                </div>
              ) : entries.length === 0 ? (
                <div className="py-10 text-center text-[12.5px] text-[var(--text-tertiary)]">
                  {strings.emptyFolder}
                </div>
              ) : (
                <div className="apple-scroll max-h-[260px] space-y-1 pr-1">
                  {entries.map((entry) => (
                    <div
                      key={entry.path}
                      className="flex items-center justify-between gap-2 rounded-[12px] px-2.5 py-2 transition-colors hover:bg-[var(--surface-hover)]"
                    >
                      <button
                        type="button"
                        onClick={() => {
                          if (entry.is_dir) {
                            setCurrentDir(entry.path);
                          } else {
                            onDownloadAppFile(selectedBundle, entry.path, entry.size_bytes);
                          }
                        }}
                        className="flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 text-left"
                      >
                        {entry.is_dir ? (
                          <Folder className="h-4 w-4 shrink-0 text-[var(--accent)]" />
                        ) : (
                          <File className="h-4 w-4 shrink-0 text-[var(--text-secondary)]" />
                        )}
                        <div className="min-w-0 flex-1">
                          <div className="truncate text-[12.5px] font-medium text-[var(--text-primary)]">
                            {entry.name}
                          </div>
                          <div className="text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
                            {entry.is_dir
                              ? entry.modified_label
                              : `${formatBytes(entry.size_bytes)} · ${entry.modified_label}`}
                          </div>
                        </div>
                      </button>

                      <div className="flex shrink-0 items-center gap-1">
                        {!entry.is_dir && (
                          <button
                            type="button"
                            title={strings.btnDownload}
                            onClick={() =>
                              onDownloadAppFile(selectedBundle, entry.path, entry.size_bytes)
                            }
                            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-[var(--text-secondary)] hover:bg-[var(--surface-active)] hover:text-[var(--accent)]"
                          >
                            <Download className="h-3.5 w-3.5" />
                          </button>
                        )}
                        <button
                          type="button"
                          title={strings.btnDelete}
                          onClick={() => setConfirmDelete(entry)}
                          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-[var(--text-secondary)] hover:bg-[var(--red-soft)] hover:text-[var(--red)]"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}

              {/* Confirm Delete Dialog */}
              <AnimatePresence>
                {confirmDelete && (
                  <motion.div
                    initial={{ opacity: 0, y: 4 }}
                    animate={{ opacity: 1, y: 0 }}
                    exit={{ opacity: 0, y: 4 }}
                    className="flex items-center justify-between gap-2 rounded-[14px] px-3 py-2.5 text-[12px]"
                    style={{
                      backgroundColor: "var(--red-soft)",
                      border: "1px solid var(--red-border)",
                    }}
                  >
                    <span className="truncate font-medium" style={{ color: "var(--red)" }}>
                      {strings.confirmDeleteTitle} ({confirmDelete.name})
                    </span>
                    <div className="flex shrink-0 items-center gap-1.5">
                      <IosButton
                        variant="ghost"
                        size="xs"
                        onClick={() => setConfirmDelete(null)}
                      >
                        {strings.btnCancel}
                      </IosButton>
                      <IosButton
                        variant="danger"
                        size="xs"
                        onClick={() => void handleConfirmDelete()}
                      >
                        {strings.btnDelete}
                      </IosButton>
                    </div>
                  </motion.div>
                )}
              </AnimatePresence>
            </GlassCard>
          )}
        </>
      ) : null}

      {/* Apple Photos Lightbox Preview Modal */}
      <AnimatePresence>
        {previewItem && overviewData && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.16 }}
            onClick={() => setPreviewIndex(null)}
            className="fixed inset-0 z-50 flex flex-col items-center justify-center rounded-[26px] bg-black/80 p-4 backdrop-blur-xl"
          >
            <motion.div
              initial={{ scale: 0.94, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.95, opacity: 0 }}
              transition={SPRING_SMOOTH}
              onClick={(e) => e.stopPropagation()}
              className="flex max-h-full w-full max-w-[460px] flex-col overflow-hidden rounded-[22px] border border-white/15 bg-[#12141c]/95 shadow-2xl"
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
                  onClick={() => setPreviewIndex(null)}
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
                    className="max-h-[340px] max-w-full rounded-xl object-contain"
                  />
                )}

                {previewIndex !== null && previewIndex > 0 && (
                  <button
                    type="button"
                    onClick={() => setPreviewIndex(previewIndex - 1)}
                    className="absolute left-2 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-black/55 text-white hover:bg-black/80"
                  >
                    <ChevronLeft className="h-4 w-4" />
                  </button>
                )}
                {previewIndex !== null && previewIndex + 1 < filteredMedia.length && (
                  <button
                    type="button"
                    onClick={() => setPreviewIndex(previewIndex + 1)}
                    className="absolute right-2 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-black/55 text-white hover:bg-black/80"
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
                <IosButton
                  variant="primary"
                  size="xs"
                  onClick={() => {
                    onExportMedia([previewItem], false);
                    setPreviewIndex(null);
                  }}
                >
                  <Download className="h-3.5 w-3.5" />
                  {strings.btnDownload}
                </IosButton>
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
