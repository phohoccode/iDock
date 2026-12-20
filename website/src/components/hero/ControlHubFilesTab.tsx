import { useState } from 'react';
import {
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
import { UiButton, UiCheckbox, UiTabs } from '@/components/ui';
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
  onDownloadSelectedMedia: (id?: string) => void;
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

  // Only accept dragged items from this demo. No system files or paths are read.
  const [dragged, setDragged] = useState<string | null>(null);
  const activeLink = fileTransport === 'auto' ? (channel === 'usb' ? 'usb' : 'wifi') : fileTransport;
  const filteredMedia = mediaItems.filter((item) => mediaFilter === 'all' || item.kind === mediaFilter);
  const allFilteredSelected =
    filteredMedia.length > 0 && filteredMedia.every((item) => selectedMediaIds.includes(item.id));
  const selectedCount = selectedMediaIds.length;
  const hubTone = hubDark ? 'dark' : 'light';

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
          <UiTabs<FileTransportPref>
            aria-label={copy.files.header}
            value={fileTransport}
            onValueChange={props.onSetFileTransport}
            size="sm"
            tone={hubTone}
            highlightClassName={hubDark ? 'bg-[#151822]' : 'bg-white shadow-xs'}
            className="p-[2px] [&_button]:h-4 [&_button]:px-1.5 [&_button]:text-[8px]"
            options={[
              { value: 'auto', label: copy.files.auto },
              { value: 'usb', label: 'USB' },
              { value: 'wifi', label: 'Wi-Fi' },
            ]}
          />
          <UiButton
            size="sm"
            onClick={props.onRefreshFiles}
            title={copy.files.refresh}
            aria-label={copy.files.refresh}
            className="h-5 w-5 rounded-full border px-0 [&_svg]:size-2.5"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <RefreshCw className="h-2.5 w-2.5" />
          </UiButton>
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
      <UiTabs<FilesSubTab>
        aria-label={copy.files.header}
        value={filesSubTab}
        onValueChange={props.onSetFilesSubTab}
        size="sm"
        tone={hubTone}
        highlightClassName={hubDark ? 'bg-[#151822]' : 'bg-white shadow-xs'}
        className="w-full rounded-[10px] p-0.5 [&_button]:h-6 [&_button]:min-w-0 [&_button]:flex-1 [&_button]:px-1 [&_button]:rounded-[8px] [&_button]:text-[9.5px]"
        options={[
          { value: 'media', label: `${copy.files.mediaTab} (${mediaItems.length})` },
          { value: 'folder', label: copy.files.folderTab },
        ]}
      />

      {filesSubTab === 'media' ? (
        <div className="space-y-1.5">
          {/* Media Filter Segmented Bar */}
          <UiTabs<MediaFilter>
            aria-label={copy.files.mediaTab}
            value={mediaFilter}
            onValueChange={props.onSetMediaFilter}
            size="sm"
            tone={hubTone}
            highlightClassName={hubDark ? 'bg-[#151822]' : 'bg-white shadow-xs'}
            className="w-full rounded-[9px] p-0.5 [&_button]:h-5 [&_button]:min-w-0 [&_button]:flex-1 [&_button]:px-1 [&_button]:rounded-[7px] [&_button]:text-[8.5px]"
            options={[
              { value: 'all', label: copy.files.filterAll },
              { value: 'photo', label: copy.files.filterPhoto },
              { value: 'video', label: copy.files.filterVideo },
            ]}
          />

          {/* Action Toolbar: Select All, Grid/List, Download Selected, Backup New */}
          <div className="flex flex-wrap items-center justify-between gap-1">
            <div className="flex items-center gap-1">
              <UiButton
                size="sm"
                onClick={props.onToggleSelectAllMedia}
                className="!h-6 rounded-full border !px-2 !text-[9px] font-medium"
                style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.textSec }}
              >
                {allFilteredSelected ? copy.files.clearSel : copy.files.selectAll}
              </UiButton>
              <UiTabs<MediaViewMode>
                aria-label={copy.files.viewGrid}
                value={mediaViewMode}
                onValueChange={props.onSetMediaViewMode}
                size="sm"
                tone={hubTone}
                highlightClassName={hubDark ? 'bg-[#151822]' : 'bg-white shadow-xs'}
                className="p-[2px] [&_button]:h-4 [&_button]:px-1.5 [&_button]:text-[8px]"
                options={[
                  { value: 'grid', label: copy.files.viewGrid },
                  { value: 'list', label: copy.files.viewList },
                ]}
              />
            </div>

            <div className="flex items-center gap-1">
              {selectedCount > 0 && (
                <UiButton
                  size="sm"
                  onClick={() => props.onDownloadSelectedMedia()}
                  className="!h-6 rounded-full border !px-2 !text-[9px] font-semibold"
                  style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.text }}
                >
                  {copy.files.downloadSel} ({selectedCount})
                </UiButton>
              )}
              <UiButton
                variant="solid"
                size="sm"
                onClick={props.onBackupNewMedia}
                icon={<Download className="h-2.5 w-2.5" />}
                className="!h-6 gap-1 rounded-full !px-2 !text-[9px] font-semibold text-white [&_svg]:size-2.5"
                style={{ backgroundColor: pal.accent }}
              >
                {copy.files.backupNew}
              </UiButton>
            </div>
          </div>

          {mediaViewMode === 'grid' && (
            <div
              className="hidden rounded-lg border border-dashed py-1 text-center text-[10px] [@media(pointer:fine)]:block"
              style={{ borderColor: dragged ? pal.accent : pal.cardBorder, color: dragged ? pal.accent : pal.textSec }}
              onDragOver={(event) => { if (dragged) event.preventDefault(); }}
              onDrop={(event) => {
                event.preventDefault();
                if (dragged && filteredMedia.some((item) => item.id === dragged)) {
                  props.onDownloadSelectedMedia(dragged);
                }
                setDragged(null);
              }}
            >
              {copy.files.dropMedia}
            </div>
          )}
          {/* 4-Column Apple Photos-Style Grid OR List View */}
          {mediaViewMode === 'grid' ? (
            <div
              className="grid grid-cols-4 gap-1.5 rounded-[12px] p-1.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              {filteredMedia.map((item) => {
                const selected = selectedMediaIds.includes(item.id);
                return (
                  <label
                    key={item.id}
                    className="group relative block aspect-square cursor-pointer overflow-hidden rounded-[8px] text-left transition-transform active:scale-95"
                    style={{
                      background: item.gradient,
                      boxShadow: selected ? `0 0 0 2px ${pal.accent}` : undefined,
                    }}
                    draggable
                    onDragStart={(event) => {
                      event.dataTransfer.setData('application/x-idock-sample', item.id);
                      setDragged(item.id);
                    }}
                    onDragEnd={() => setDragged(null)}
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

                    <UiCheckbox
                      shape="circle"
                      size="xs"
                      tone="dark"
                      checked={selected}
                      onCheckedChange={() => props.onToggleMediaSelect(item.id)}
                      aria-label={item.name}
                      className="absolute top-1 left-1 z-10"
                    />

                    {/* Top-right backed-up green dot */}
                    {item.backedUp && (
                      <span
                        className="absolute top-1 right-1 h-2 w-2 rounded-full ring-1 ring-white/80"
                        style={{ backgroundColor: pal.green }}
                      />
                    )}

                    {/* Bottom size + video pill */}
                    <span className="absolute right-1 bottom-1 left-1 flex items-center justify-between rounded-[4px] bg-black/60 px-1 py-[1px] font-mono text-[6.5px] text-white">
                      <span>{item.kind === 'video' ? <Film className="h-2 w-2" /> : ''}</span>
                      <span>{item.size}</span>
                    </span>
                  </label>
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
                  <label
                    key={item.id}
                    className="flex w-full cursor-pointer items-center justify-between gap-2 py-1.5 text-left text-[9px]"
                    style={{ borderColor: pal.hairline }}
                  >
                    <div className="flex min-w-0 items-center gap-1.5">
                      <UiCheckbox
                        shape="circle"
                        size="xs"
                        tone={hubTone}
                        checked={selected}
                        onCheckedChange={() => props.onToggleMediaSelect(item.id)}
                        aria-label={item.name}
                      />
                      <span className="h-4 w-4 shrink-0 rounded" style={{ background: item.gradient }} />
                      <span className="truncate font-medium" style={{ color: pal.text }}>{item.name}</span>
                    </div>
                    <div className="flex shrink-0 items-center gap-1.5 font-mono text-[8px]" style={{ color: pal.textSec }}>
                      {item.backedUp && <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: pal.green }} />}
                      <span>{item.size}</span>
                    </div>
                  </label>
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
              <UiButton
                size="sm"
                onClick={props.onCreateFolder}
                icon={<FolderPlus className="h-2.5 w-2.5" />}
                className="!h-6 gap-1 rounded-full border !px-2 !text-[9px] font-medium [&_svg]:size-2.5"
                style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.text }}
              >
                {copy.files.newFolder}
              </UiButton>
              <UiButton
                variant="solid"
                size="sm"
                onClick={props.onSendSampleFile}
                icon={<Upload className="h-2.5 w-2.5" />}
                className="!h-6 gap-1 rounded-full !px-2 !text-[9px] font-semibold text-white [&_svg]:size-2.5"
                style={{ backgroundColor: pal.accent }}
              >
                {copy.files.sendFile}
              </UiButton>
            </div>
          </div>

          <div
            draggable
            onDragStart={(event) => {
              event.dataTransfer.setData('application/x-idock-sample', 'file');
              setDragged('file');
            }}
            onDragEnd={() => setDragged(null)}
            className="hidden w-full cursor-grab select-none items-center justify-center gap-2 rounded-lg border border-dashed py-1 text-[10px] active:cursor-grabbing [@media(pointer:fine)]:flex"
            style={{ borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <FileText className="size-3" /> {copy.files.dragFile}
          </div>
          <div
            onDragOver={(event) => { if (dragged === 'file') event.preventDefault(); }}
            onDrop={(event) => {
              event.preventDefault();
              if (dragged === 'file') props.onSendSampleFile();
              setDragged(null);
            }}
            className="divide-y rounded-[12px] px-2.5 py-1"
            style={{ backgroundColor: pal.card, border: `1px solid ${dragged === 'file' ? pal.accent : pal.cardBorder}` }}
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
