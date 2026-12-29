import { useCallback, useRef, useState } from "react";
import type { UiStrings } from "../lib/i18n";
import { api, isTauriEnv } from "../lib/tauri";
import type {
  FileBridgeTransportMode,
  FileOverviewResponse,
  HubTab,
  MediaItem,
  TransferProgress,
  TransferSummary,
} from "../lib/types";

interface UseFileBridgeStateParams {
  transportMode: FileBridgeTransportMode;
  strings: UiStrings;
  showToast: (text: string, isError?: boolean, durationMs?: number) => void;
  onSelectTab: (tab: HubTab) => void;
}

export function useFileBridgeState({
  transportMode,
  strings,
  showToast,
  onSelectTab,
}: UseFileBridgeStateParams) {
  const [fileDeviceKey, setFileDeviceKey] = useState<string | null>(null);
  const [fileOverview, setFileOverview] = useState<FileOverviewResponse | null>(null);
  const [fileLoading, setFileLoading] = useState(false);
  const [fileError, setFileError] = useState<string | null>(null);
  const [transferProgress, setTransferProgress] = useState<TransferProgress | null>(null);
  const [transferSummary, setTransferSummary] = useState<TransferSummary | null>(null);
  const [appDirRefreshTick, setAppDirRefreshTick] = useState(0);
  const [dragHovering, setDragHovering] = useState(false);
  const [dragTargetPhys, setDragTargetPhys] = useState<string | null>(null);

  // Request sequence counter to ignore stale File Bridge responses when switching modes rapidly
  const fileReqIdRef = useRef(0);

  const loadFiles = useCallback(
    async (
      physicalId: string | null,
      mode: FileBridgeTransportMode,
      invalidate = false,
    ) => {
      if (!isTauriEnv()) return;
      const reqId = ++fileReqIdRef.current;
      setFileLoading(true);
      setFileError(null);
      try {
        const res = await api.loadFileOverview({ physicalId, transportMode: mode }, invalidate);
        if (fileReqIdRef.current !== reqId) return;
        setFileOverview(res);
      } catch (e) {
        if (fileReqIdRef.current !== reqId) return;
        setFileError(String(e));
        setFileOverview(null);
      } finally {
        if (fileReqIdRef.current === reqId) {
          setFileLoading(false);
        }
      }
    },
    [],
  );

  const handleDropUpload = useCallback(
    async (paths: string[], targetPhysicalId?: string | null) => {
      if (!isTauriEnv() || paths.length === 0) return;
      const phys = targetPhysicalId ?? fileOverview?.target.physicalId ?? fileDeviceKey ?? null;
      try {
        let ov = fileOverview;
        if (!ov || (phys && ov.target.physicalId !== phys)) {
          ov = await api.loadFileOverview(
            { physicalId: phys, transportMode },
            false,
          );
          setFileOverview(ov);
        }
        const firstApp = ov.overview.apps[0];
        if (!firstApp) {
          showToast(strings.emptyFolder, true);
          return;
        }
        const remoteDir = ov.target.platform === "android" ? "/" : "/Documents/iDock";
        onSelectTab("files");
        const summary = await api.uploadFiles(
          { physicalId: ov.target.physicalId, transportMode },
          firstApp.bundle_id,
          firstApp.display_name,
          remoteDir,
          paths,
        );
        setTransferProgress(null);
        setTransferSummary(summary);
        setAppDirRefreshTick((t) => t + 1);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [fileDeviceKey, fileOverview, onSelectTab, showToast, strings.emptyFolder, transportMode],
  );

  const handleDropUploadRef = useRef(handleDropUpload);
  handleDropUploadRef.current = handleDropUpload;

  const handleExportMedia = useCallback(
    async (items: MediaItem[], skipExisting: boolean) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.exportDcimMedia(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode,
          },
          items,
          skipExisting,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
        const exported = await api.listLocalExportedFiles();
        setFileOverview((prev) => (prev ? { ...prev, localExportedFiles: exported } : prev));
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [fileOverview, showToast, transportMode],
  );

  const handleUploadFiles = useCallback(
    async (bundleId: string, appName: string, remoteDir: string, paths: string[]) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.uploadFiles(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode,
          },
          bundleId,
          appName,
          remoteDir,
          paths,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
        setAppDirRefreshTick((t) => t + 1);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [fileOverview, showToast, transportMode],
  );

  const handleDownloadAppFile = useCallback(
    async (bundleId: string, remotePath: string, sizeBytes: number) => {
      if (!fileOverview) return;
      setTransferSummary(null);
      try {
        const sum = await api.downloadAppFile(
          {
            physicalId: fileOverview.target.physicalId,
            transportMode,
          },
          bundleId,
          remotePath,
          sizeBytes,
        );
        setTransferProgress(null);
        setTransferSummary(sum);
      } catch (e) {
        setTransferProgress(null);
        showToast(String(e), true);
      }
    },
    [fileOverview, showToast, transportMode],
  );

  return {
    fileDeviceKey,
    setFileDeviceKey,
    fileOverview,
    fileLoading,
    fileError,
    transferProgress,
    setTransferProgress,
    transferSummary,
    setTransferSummary,
    appDirRefreshTick,
    dragHovering,
    setDragHovering,
    dragTargetPhys,
    setDragTargetPhys,
    loadFiles,
    handleDropUploadRef,
    handleExportMedia,
    handleUploadFiles,
    handleDownloadAppFile,
  };
}
