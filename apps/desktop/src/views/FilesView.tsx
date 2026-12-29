import { FolderOpen, Grid2x2, HardDrive, List, Loader2, RefreshCw, X } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useMemo, useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSegmented } from "../components/apple/IosSegmented";
import { formatBytes } from "../lib/format";
import type { UiStrings } from "../lib/i18n";
import { EASE_APPLE } from "../lib/motion";
import { api } from "../lib/tauri";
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
import { AppFolderPanel } from "./files/AppFolderPanel";
import { MediaGalleryPanel } from "./files/MediaGalleryPanel";
import { MediaLightboxModal } from "./files/MediaLightboxModal";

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

  useEffect(() => {
    setSelectedPaths(new Set());
    setPreviewIndex(null);
    setConfirmDelete(null);
  }, [overviewData?.target.physicalId, transportMode]);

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

  const appSelectOptions = useMemo(
    () =>
      (overviewData?.overview.apps ?? []).map((app) => ({
        value: app.bundle_id,
        label: app.display_name,
      })),
    [overviewData?.overview.apps],
  );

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
  const usedPct =
    storage && storage.total_bytes > 0 ? Math.min(100, (usedBytes / storage.total_bytes) * 100) : 0;

  const previewItem = previewIndex !== null ? (filteredMedia[previewIndex] ?? null) : null;

  return (
    <div className="space-y-3">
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
              className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-[9px] transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-45"
              style={{
                backgroundColor: "var(--surface-subtle)",
                color: "var(--text-primary)",
              }}
            >
              <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} />
            </button>
          </div>
        }
      />

      {/* Multi-device switcher */}
      {devices.length > 1 && (
        <div className="flex flex-wrap items-center gap-1.5">
          {devices.map((d) => {
            const active = (overviewData?.target.physicalId ?? selectedDeviceKey) === d.physicalId;
            return (
              <button
                key={d.physicalId}
                type="button"
                onClick={() => onSelectDeviceKey(d.physicalId)}
                className="cursor-pointer rounded-full px-3 py-1 text-[12px] font-semibold transition-colors"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : "var(--surface-subtle)",
                  color: active ? "var(--accent)" : "var(--text-secondary)",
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
                        ? Math.round(
                            (transferProgress.bytes_done / transferProgress.bytes_total) * 100,
                          )
                        : Math.round(
                            (transferProgress.files_done /
                              Math.max(1, transferProgress.files_total)) *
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
            className="flex items-center justify-between gap-2 rounded-[14px] px-3.5 py-2.5 text-[12px]"
            style={{
              backgroundColor: transferSummary.cancelled
                ? "var(--amber-soft)"
                : "var(--green-soft)",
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
                <div className="flex items-center justify-between gap-2 text-[12px]">
                  <span className="flex min-w-0 items-center gap-1.5 font-semibold text-[var(--text-primary)]">
                    <HardDrive className="h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
                    <span className="truncate">{overviewData.target.displayName}</span>
                    <span
                      className="shrink-0 rounded-md px-1.5 py-0.5 text-[10px] font-semibold uppercase"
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
                  <span className="shrink-0 tabular-nums text-[11px] text-[var(--text-secondary)]">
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
                  className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-[9px]"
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
                  className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-[9px]"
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

          {subTab === "media" && (
            <MediaGalleryPanel
              overviewData={overviewData}
              filteredMedia={filteredMedia}
              selectedPaths={selectedPaths}
              selectedItems={selectedItems}
              mediaFilter={mediaFilter}
              mediaViewMode={mediaViewMode}
              skipExisting={skipExisting}
              transferActive={transferProgress !== null}
              strings={strings}
              onChangeFilter={setMediaFilter}
              onToggleSelect={toggleSelect}
              onToggleSelectAll={() => {
                if (selectedItems.length === filteredMedia.length && filteredMedia.length > 0) {
                  setSelectedPaths(new Set());
                } else {
                  setSelectedPaths(new Set(filteredMedia.map((m) => m.remote_path)));
                }
              }}
              onToggleSkipExisting={() => setSkipExisting((v) => !v)}
              onExportMedia={onExportMedia}
              onOpenPreview={setPreviewIndex}
            />
          )}

          {subTab === "apps" && (
            <AppFolderPanel
              platform={overviewData.target.platform}
              selectedBundle={selectedBundle}
              appSelectOptions={appSelectOptions}
              currentDir={currentDir}
              entries={entries}
              entriesLoading={entriesLoading}
              showNewFolder={showNewFolder}
              newFolderName={newFolderName}
              confirmDelete={confirmDelete}
              strings={strings}
              onSelectBundle={setSelectedBundle}
              onChangeDir={setCurrentDir}
              onToggleNewFolder={() => setShowNewFolder((v) => !v)}
              onNewFolderNameChange={setNewFolderName}
              onCreateFolder={() => void handleCreateFolder()}
              onCancelNewFolder={() => setShowNewFolder(false)}
              onPickAndUpload={() => void handlePickAndUpload()}
              onDownloadAppFile={onDownloadAppFile}
              onRequestDelete={setConfirmDelete}
              onConfirmDelete={() => void handleConfirmDelete()}
            />
          )}
        </>
      ) : null}

      <MediaLightboxModal
        previewItem={previewItem}
        previewIndex={previewIndex}
        totalCount={filteredMedia.length}
        overviewData={overviewData}
        targetDto={targetDto}
        strings={strings}
        onClose={() => setPreviewIndex(null)}
        onStep={setPreviewIndex}
        onExportItem={(item) => {
          onExportMedia([item], false);
          setPreviewIndex(null);
        }}
        onShowToast={onShowToast}
      />
    </div>
  );
}
