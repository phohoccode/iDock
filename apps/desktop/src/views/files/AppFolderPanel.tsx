import { ChevronLeft, Download, File, Folder, FolderPlus, Loader2, Trash2, Upload } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { GlassCard } from "../../components/apple/GlassCard";
import { IosButton } from "../../components/apple/IosButton";
import { IosInput } from "../../components/apple/IosInput";
import { IosSelect } from "../../components/apple/IosSelect";
import { formatBytes } from "../../lib/format";
import type { UiStrings } from "../../lib/i18n";
import type { DevicePlatform, RemoteFileEntry } from "../../lib/types";

interface AppFolderPanelProps {
  platform: DevicePlatform;
  selectedBundle: string;
  appSelectOptions: { value: string; label: string }[];
  currentDir: string;
  entries: RemoteFileEntry[];
  entriesLoading: boolean;
  showNewFolder: boolean;
  newFolderName: string;
  confirmDelete: RemoteFileEntry | null;
  strings: UiStrings;
  onSelectBundle: (bundle: string) => void;
  onChangeDir: (dir: string) => void;
  onToggleNewFolder: () => void;
  onNewFolderNameChange: (val: string) => void;
  onCreateFolder: () => void;
  onCancelNewFolder: () => void;
  onPickAndUpload: () => void;
  onDownloadAppFile: (bundleId: string, remotePath: string, sizeBytes: number) => void;
  onRequestDelete: (entry: RemoteFileEntry | null) => void;
  onConfirmDelete: () => void;
}

export function AppFolderPanel({
  platform,
  selectedBundle,
  appSelectOptions,
  currentDir,
  entries,
  entriesLoading,
  showNewFolder,
  newFolderName,
  confirmDelete,
  strings,
  onSelectBundle,
  onChangeDir,
  onToggleNewFolder,
  onNewFolderNameChange,
  onCreateFolder,
  onCancelNewFolder,
  onPickAndUpload,
  onDownloadAppFile,
  onRequestDelete,
  onConfirmDelete,
}: AppFolderPanelProps) {
  return (
    <GlassCard className="space-y-3 p-3">
      {/* Custom Location Picker & Actions */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        {appSelectOptions.length > 0 && (
          <IosSelect
            align="left"
            className="w-[180px]"
            value={selectedBundle}
            options={appSelectOptions}
            onChange={(nextBundle) => {
              onSelectBundle(nextBundle);
              onChangeDir(platform === "android" ? "/" : "/Documents/iDock");
            }}
          />
        )}

        <div className="flex items-center gap-1.5">
          <IosButton variant="secondary" size="xs" onClick={onToggleNewFolder}>
            <FolderPlus className="h-3.5 w-3.5" />
            {strings.btnNewFolder}
          </IosButton>
          <IosButton variant="primary" size="xs" onClick={onPickAndUpload}>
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
              onChangeDir(parent);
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
            <IosInput
              autoFocus
              value={newFolderName}
              onChange={onNewFolderNameChange}
              onSubmit={onCreateFolder}
              placeholder={strings.newFolderPlaceholder}
            />
            <IosButton variant="primary" size="xs" onClick={onCreateFolder}>
              {strings.btnCreate}
            </IosButton>
            <IosButton variant="ghost" size="xs" onClick={onCancelNewFolder}>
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
              className="flex items-center justify-between gap-2 rounded-[10px] px-2.5 py-2 transition-colors hover:bg-[var(--surface-subtle)]"
            >
              <button
                type="button"
                onClick={() => {
                  if (entry.is_dir) {
                    onChangeDir(entry.path);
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
                    onClick={() => onDownloadAppFile(selectedBundle, entry.path, entry.size_bytes)}
                    className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]"
                  >
                    <Download className="h-3.5 w-3.5" />
                  </button>
                )}
                <button
                  type="button"
                  title={strings.btnDelete}
                  onClick={() => onRequestDelete(entry)}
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
            className="flex items-center justify-between gap-2 rounded-[12px] px-3 py-2.5 text-[12px]"
            style={{
              backgroundColor: "var(--red-soft)",
              border: "1px solid var(--red-border)",
            }}
          >
            <span className="truncate font-medium" style={{ color: "var(--red)" }}>
              {strings.confirmDeleteTitle} ({confirmDelete.name})
            </span>
            <div className="flex shrink-0 items-center gap-1.5">
              <IosButton variant="ghost" size="xs" onClick={() => onRequestDelete(null)}>
                {strings.btnCancel}
              </IosButton>
              <IosButton variant="danger" size="xs" onClick={onConfirmDelete}>
                {strings.btnDelete}
              </IosButton>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </GlassCard>
  );
}
