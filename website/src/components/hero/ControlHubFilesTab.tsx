import {
  Check,
  Download,
  FileText,
  Film,
  Folder,
  FolderPlus,
  RefreshCw,
  Star,
  Trash2,
  Upload,
  Usb,
  Wifi,
} from 'lucide-react';
import type {
  FileTransportPref,
  FilesSubTab,
  HeroSimCopy,
  MediaFilter,
  MediaViewMode,
  SimFolderItem,
  SimMediaItem,
  TransportChannel,
} from './types';

export interface HubPalette {
  shell: string;
  shellBorder: string;
  card: string;
  cardBorder: string;
  hairline: string;
  tile: string;
  tileHover: string;
  text: string;
  textSec: string;
  textTer: string;
  accent: string;
  green: string;
  amber: string;
  red: string;
  dock: string;
  dockPill: string;
}

interface ControlHubFilesTabProps {
  copy: HeroSimCopy;
  pal: HubPalette;
  hubDark: boolean;
  channel: TransportChannel;
  fileTransport: FileTransportPref;
  filesSubTab: FilesSubTab;
  mediaFilter: MediaFilter;
  mediaViewMode: MediaViewMode;
  mediaItems: SimMediaItem[];
  selectedMediaIds: string[];
  folderItems: SimFolderItem[];
  filesBanner: string | null;
  onSetFileTransport: (pref: FileTransportPref) => void;
  onSetFilesSubTab: (tab: FilesSubTab) => void;
  onSetMediaFilter: (filter: MediaFilter) => void;
  onSetMediaViewMode: (mode: MediaViewMode) => void;
  onToggleMediaSelect: (id: string) => void;
  onToggleSelectAllMedia: () => void;
  onDownloadSelectedMedia: () => void;
  onBackupNewMedia: () => void;
  onCreateFolder: () => void;
  onSendSampleFile: () => void;
  onDownloadFolderItem: (item: SimFolderItem) => void;
  onDeleteFolderItem: (id: string) => void;
  onDismissBanner: () => void;
  onRefreshFiles: () => void;
}

export default function ControlHubFilesTab(props: ControlHubFilesTabProps) {
  const {
    copy,
    pal,
    hubDark,
    channel,
    fileTransport,
    filesSubTab,
    mediaFilter,
    mediaViewMode,
    mediaItems,
    selectedMediaIds,
    folderItems,
    filesBanner,
  } = props;

  const activeLink = fileTransport === 'auto' ? (channel === 'usb' ? 'usb' : 'wifi') : fileTransport;
  const filteredMedia = mediaItems.filter((item) => mediaFilter === 'all' || item.kind === mediaFilter);
  const allFilteredSelected =
    filteredMedia.length > 0 && filteredMedia.every((item) => selectedMediaIds.includes(item.id));
  const selectedCount = selectedMediaIds.length;

  return (
    <div className="space-y-2">
      {/* Top Bar: TỆP TIN & ẢNH + Transport Badge + Segmented Switcher */}
      <div className="flex flex-wrap items-center justify-between gap-1.5 px-0.5">
        <div className="flex items-center gap-1.5">
          <span className="text-[9px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
            {copy.files.header}
          </span>
          <span
            className="inline-flex items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[8.5px] font-semibold"
            style={{
              backgroundColor: activeLink === 'usb' ? `${pal.accent}22` : `${pal.green}22`,
              color: activeLink === 'usb' ? pal.accent : pal.green,
              border: `1px solid ${activeLink === 'usb' ? `${pal.accent}44` : `${pal.green}44`}`,
            }}
          >
            {activeLink === 'usb' ? <Usb className="h-2.5 w-2.5" /> : <Wifi className="h-2.5 w-2.5" />}
            {activeLink === 'usb' ? 'USB' : 'Wi-Fi'}
          </span>
        </div>

        <div className="flex items-center gap-1">
          <div
            className="flex items-center rounded-full p-[2px]"
            style={{ backgroundColor: pal.tile, border: `1px solid ${pal.cardBorder}` }}
          >
            {(
              [
                ['auto', copy.files.auto],
                ['usb', 'USB'],
                ['wifi', 'Wi-Fi'],
              ] as const
            ).map(([id, label]) => {
              const active = fileTransport === id;
              return (
                <button
                  key={id}
                  type="button"
                  onClick={() => props.onSetFileTransport(id)}
                  className="cursor-pointer rounded-full px-1.5 py-0.5 text-[8px] font-semibold transition-colors"
                  style={{
                    backgroundColor: active ? (hubDark ? pal.card : '#ffffff') : 'transparent',
                    color: active ? pal.text : pal.textSec,
                  }}
                >
                  {label}
                </button>
              );
            })}
          </div>
          <button
            type="button"
            onClick={props.onRefreshFiles}
            title={copy.files.refresh}
            className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full border transition-colors hover:brightness-110"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <RefreshCw className="h-2.5 w-2.5" />
          </button>
        </div>
      </div>

      {/* Completion Toast Banner (matches v0.6.0 green "Hoàn tất" card) */}
      {filesBanner && (
        <div
          className="flex items-center justify-between gap-1.5 rounded-[12px] px-2 py-1.5 text-[9px]"
          style={{ backgroundColor: pal.card, border: `1px solid ${pal.green}55` }}
        >
          <div className="flex min-w-0 items-center gap-1.5">
            <span
              className="shrink-0 rounded-full px-1.5 py-0.5 text-[8px] font-semibold"
              style={{ backgroundColor: `${pal.green}22`, color: pal.green }}
            >
              {copy.files.doneBadge}
            </span>
            <span className="truncate font-medium" style={{ color: pal.text }}>
              {filesBanner}
            </span>
          </div>
          <button
            type="button"
            onClick={props.onDismissBanner}
            className="shrink-0 cursor-pointer text-[8.5px] font-medium hover:underline"
            style={{ color: pal.textSec }}
          >
            {copy.files.dismiss}
          </button>
        </div>
      )}

      {/* Compact Storage Bar Card */}
      <div
        className="rounded-[12px] px-2.5 py-2"
        style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
      >
        <div className="flex items-center justify-between gap-2 text-[9px]">
          <span className="font-semibold">{copy.deviceName}</span>
          <span className="truncate font-mono text-[8px]" style={{ color: pal.textSec }}>
            {copy.files.storageSummary}
          </span>
        </div>
        <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full" style={{ backgroundColor: pal.tile }}>
          <div className="h-full w-[63%] rounded-full" style={{ backgroundColor: pal.accent }} />
        </div>
        <div className="mt-1.5 flex items-center justify-between gap-2 text-[8.5px]" style={{ color: pal.textSec }}>
          <span className="truncate">
            {copy.files.saveTo}: <span className="font-mono" style={{ color: pal.text }}>...\Pictures\iDock</span>
          </span>
          <span className="shrink-0 font-medium" style={{ color: pal.textTer }}>
            {copy.files.open} · {copy.files.change}
          </span>
        </div>
      </div>

      {/* Sub-Tabs: Ảnh & Video | Thư mục iDock */}
      <div
        className="grid grid-cols-2 gap-1 rounded-[10px] p-0.5"
        style={{ backgroundColor: pal.tile, border: `1px solid ${pal.cardBorder}` }}
      >
        {(
          [
            ['media', `${copy.files.mediaTab} (${mediaItems.length})`],
            ['folder', copy.files.folderTab],
          ] as const
        ).map(([id, label]) => {
          const active = filesSubTab === id;
          return (
            <button
              key={id}
              type="button"
              onClick={() => props.onSetFilesSubTab(id)}
              className="cursor-pointer rounded-[8px] py-1 text-[9.5px] font-semibold transition-colors"
              style={{
                backgroundColor: active ? (hubDark ? pal.card : '#ffffff') : 'transparent',
                color: active ? pal.text : pal.textSec,
                boxShadow: active ? '0 1px 2px rgba(0,0,0,0.16)' : undefined,
              }}
            >
              {label}
            </button>
          );
        })}
      </div>

      {filesSubTab === 'media' ? (
        <div className="space-y-1.5">
          {/* Media Filter Segmented Bar */}
          <div
            className="grid grid-cols-3 rounded-[9px] p-0.5"
            style={{ backgroundColor: pal.tile }}
          >
            {(
              [
                ['all', copy.files.filterAll],
                ['photo', copy.files.filterPhoto],
                ['video', copy.files.filterVideo],
              ] as const
            ).map(([id, label]) => {
              const active = mediaFilter === id;
              return (
                <button
                  key={id}
                  type="button"
                  onClick={() => props.onSetMediaFilter(id)}
                  className="cursor-pointer rounded-[7px] py-0.5 text-[8.5px] font-semibold transition-colors"
                  style={{
                    backgroundColor: active ? (hubDark ? pal.card : '#ffffff') : 'transparent',
                    color: active ? pal.text : pal.textSec,
                  }}
                >
                  {label}
                </button>
              );
            })}
          </div>

          {/* Action Toolbar: Select All, Grid/List, Download Selected, Backup New */}
          <div className="flex flex-wrap items-center justify-between gap-1">
            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={props.onToggleSelectAllMedia}
                className="cursor-pointer rounded-full border px-2 py-0.5 text-[8px] font-medium transition-colors"
                style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.textSec }}
              >
                {allFilteredSelected ? copy.files.clearSel : copy.files.selectAll}
              </button>
              <div
                className="flex rounded-full p-[2px]"
                style={{ backgroundColor: pal.tile }}
              >
                {(
                  [
                    ['grid', copy.files.viewGrid],
                    ['list', copy.files.viewList],
                  ] as const
                ).map(([mode, label]) => (
                  <button
                    key={mode}
                    type="button"
                    onClick={() => props.onSetMediaViewMode(mode)}
                    className="cursor-pointer rounded-full px-1.5 py-0.5 text-[8px] font-semibold"
                    style={{
                      backgroundColor: mediaViewMode === mode ? (hubDark ? pal.card : '#ffffff') : 'transparent',
                      color: mediaViewMode === mode ? pal.text : pal.textSec,
                    }}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </div>

            <div className="flex items-center gap-1">
              {selectedCount > 0 && (
                <button
                  type="button"
                  onClick={props.onDownloadSelectedMedia}
                  className="cursor-pointer rounded-full border px-2 py-0.5 text-[8px] font-semibold transition-colors"
                  style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.text }}
                >
                  {copy.files.downloadSel} ({selectedCount})
                </button>
              )}
              <button
                type="button"
                onClick={props.onBackupNewMedia}
                className="inline-flex cursor-pointer items-center gap-1 rounded-full px-2 py-0.5 text-[8px] font-semibold text-white transition-transform active:scale-95"
                style={{ backgroundColor: pal.accent }}
              >
                <Download className="h-2.5 w-2.5" />
                <span>{copy.files.backupNew}</span>
              </button>
            </div>
          </div>

          {/* 4-Column Apple Photos-Style Grid OR List View */}
          {mediaViewMode === 'grid' ? (
            <div
              className="grid grid-cols-4 gap-1.5 rounded-[12px] p-1.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              {filteredMedia.map((item) => {
                const selected = selectedMediaIds.includes(item.id);
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => props.onToggleMediaSelect(item.id)}
                    className="group relative aspect-square cursor-pointer overflow-hidden rounded-[8px] text-left transition-transform active:scale-95"
                    style={{
                      background: item.gradient,
                      boxShadow: selected ? `0 0 0 2px ${pal.accent}` : undefined,
                    }}
                    title={item.name}
                  >
                    {/* Subtle stylized landscape hill silhouette matching real v0.6.0 mock tiles */}
                    <svg
                      viewBox="0 0 80 80"
                      className="pointer-events-none absolute inset-0 h-full w-full opacity-45"
                      preserveAspectRatio="none"
                      aria-hidden="true"
                    >
                      <circle cx="54" cy="24" r="9" fill="rgba(255,255,255,0.45)" />
                      <path d="M0 54 Q22 36 46 50 T80 46 L80 80 L0 80 Z" fill="rgba(15,23,42,0.55)" />
                      <path d="M0 64 Q30 48 58 62 T80 58 L80 80 L0 80 Z" fill="rgba(10,14,24,0.75)" />
                    </svg>

                    {/* Top-left selection circle */}
                    <span
                      className="absolute top-1 left-1 flex h-3.5 w-3.5 items-center justify-center rounded-full border text-white transition-colors"
                      style={{
                        backgroundColor: selected ? pal.accent : 'rgba(15,23,42,0.45)',
                        borderColor: selected ? '#ffffff' : 'rgba(255,255,255,0.75)',
                      }}
                    >
                      {selected && <Check className="h-2 w-2 stroke-[3]" />}
                    </span>

                    {/* Top-right backed-up green dot */}
                    {item.backedUp && (
                      <span
                        className="absolute top-1 right-1 h-2 w-2 rounded-full ring-1 ring-white/80"
                        style={{ backgroundColor: pal.green }}
                      />
                    )}

                    {/* Bottom size + video pill */}
                    <span className="absolute right-1 bottom-1 left-1 flex items-center justify-between rounded-[4px] bg-black/60 px-1 py-[1px] font-mono text-[6.5px] text-white backdrop-blur-[2px]">
                      <span>{item.kind === 'video' ? <Film className="h-2 w-2" /> : ''}</span>
                      <span>{item.size}</span>
                    </span>
                  </button>
                );
              })}
            </div>
          ) : (
            <div
              className="divide-y rounded-[12px] px-2 py-1"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              {filteredMedia.map((item) => {
                const selected = selectedMediaIds.includes(item.id);
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => props.onToggleMediaSelect(item.id)}
                    className="flex w-full cursor-pointer items-center justify-between gap-2 py-1.5 text-left text-[9px]"
                    style={{ borderColor: pal.hairline }}
                  >
                    <div className="flex min-w-0 items-center gap-1.5">
                      <span
                        className="flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-full border text-white"
                        style={{
                          backgroundColor: selected ? pal.accent : 'transparent',
                          borderColor: selected ? pal.accent : pal.textTer,
                        }}
                      >
                        {selected && <Check className="h-2 w-2 stroke-[3]" />}
                      </span>
                      <span className="h-4 w-4 shrink-0 rounded" style={{ background: item.gradient }} />
                      <span className="truncate font-medium" style={{ color: pal.text }}>{item.name}</span>
                    </div>
                    <div className="flex shrink-0 items-center gap-1.5 font-mono text-[8px]" style={{ color: pal.textSec }}>
                      {item.backedUp && <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: pal.green }} />}
                      <span>{item.size}</span>
                    </div>
                  </button>
                );
              })}
            </div>
          )}
        </div>
      ) : (
        /* Sub-tab 2: Thư mục iDock (Two-way AirDrop-style folder) */
        <div className="space-y-2">
          <div
            className="rounded-[12px] px-2.5 py-2"
            style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex min-w-0 items-center gap-1.5">
                <Folder className="h-3.5 w-3.5 shrink-0 text-amber-400" />
                <span className="truncate text-[10px] font-semibold">{copy.files.folderTitle}</span>
              </div>
              <span className="shrink-0 text-[8.5px]" style={{ color: pal.textSec }}>
                {copy.files.changeHost}
              </span>
            </div>
            <div className="mt-0.5 truncate text-[8.5px]" style={{ color: pal.textTer }}>
              {copy.files.folderPath}
            </div>
          </div>

          <div className="flex items-center justify-between gap-2 px-0.5">
            <span className="font-mono text-[9.5px] font-semibold" style={{ color: pal.textSec }}>
              iDock
            </span>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={props.onCreateFolder}
                className="inline-flex cursor-pointer items-center gap-1 rounded-full border px-2 py-0.5 text-[8.5px] font-medium transition-colors"
                style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.text }}
              >
                <FolderPlus className="h-2.5 w-2.5" />
                <span>{copy.files.newFolder}</span>
              </button>
              <button
                type="button"
                onClick={props.onSendSampleFile}
                className="inline-flex cursor-pointer items-center gap-1 rounded-full px-2.5 py-0.5 text-[8.5px] font-semibold text-white transition-transform active:scale-95"
                style={{ backgroundColor: pal.accent }}
              >
                <Upload className="h-2.5 w-2.5" />
                <span>{copy.files.sendFile}</span>
              </button>
            </div>
          </div>

          <div
            className="divide-y rounded-[12px] px-2.5 py-1"
            style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
          >
            {folderItems.map((item) => (
              <div
                key={item.id}
                className="flex items-center justify-between gap-1.5 py-1.5"
                style={{ borderColor: pal.hairline }}
              >
                <div className="flex min-w-0 items-center gap-1.5">
                  {item.kind === 'folder' ? (
                    <Folder className="h-3.5 w-3.5 shrink-0 text-amber-400" />
                  ) : (
                    <FileText className="h-3.5 w-3.5 shrink-0" style={{ color: pal.accent }} />
                  )}
                  <span className="truncate text-[9.5px] font-medium">{item.name}</span>
                </div>
                <div className="flex shrink-0 items-center gap-1">
                  {item.isDefault ? (
                    <span
                      className="inline-flex items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[8px] font-medium"
                      style={{ backgroundColor: pal.tile, color: pal.textSec }}
                    >
                      <Star className="h-2 w-2" />
                      {copy.files.defaultBadge}
                    </span>
                  ) : (
                    <>
                      {item.size && (
                        <span className="font-mono text-[8px]" style={{ color: pal.textTer }}>
                          {item.size}
                        </span>
                      )}
                      {item.kind === 'file' && (
                        <button
                          type="button"
                          onClick={() => props.onDownloadFolderItem(item)}
                          className="inline-flex cursor-pointer items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[8px] font-medium"
                          style={{ backgroundColor: pal.tile, color: pal.text }}
                        >
                          <Download className="h-2 w-2" />
                          {copy.files.downloadItem}
                        </button>
                      )}
                    </>
                  )}
                  <button
                    type="button"
                    onClick={() => props.onDeleteFolderItem(item.id)}
                    aria-label={`${copy.files.deleteItem} ${item.name}`}
                    className="cursor-pointer rounded p-0.5 opacity-65 transition-opacity hover:opacity-100"
                    style={{ color: pal.textSec }}
                  >
                    <Trash2 className="h-2.5 w-2.5" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
