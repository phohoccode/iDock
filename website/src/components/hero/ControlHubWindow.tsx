import { lazy, Suspense } from 'react';
import {
  Airplay,
  Camera,
  Folder,
  Home,
  Layers,
  Lock,
  Maximize2,
  Minimize2,
  Minus,
  Pin,
  RefreshCw,
  RotateCw,
  ShieldCheck,
  SlidersHorizontal,
  Smartphone,
  Usb,
  Volume2,
  VolumeX,
  Wifi,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import {
  UiButton,
  UiSelect,
  UiSlider,
  UiSwitch,
  UiTabs,
} from '@/components/ui';
import { useRelease } from '@/lib/release-client';
import type { HubPalette } from './ControlHubFilesTab';

const ControlHubFilesTab = lazy(() => import('./ControlHubFilesTab'));
import type {
  DoctorCheckItem,
  FileTransportPref,
  FilesSubTab,
  HeroSimCopy,
  HubTab,
  MediaFilter,
  MediaViewMode,
  SimFolderItem,
  SimMediaItem,
  TransportChannel,
} from './types';

interface ControlHubWindowProps {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  channel: TransportChannel;
  connected: boolean;
  hubTab: HubTab;
  hubDark: boolean;
  language: 'auto' | 'vi' | 'en';
  onLanguageChange: (value: 'auto' | 'vi' | 'en') => void;
  pinned: boolean;
  landscape: boolean;
  zoomLevel: 0 | 1 | 2;
  pcAudioEnabled: boolean;
  pcMuted: boolean;
  pcVolume: number;
  autoMutePhone: boolean;
  clipboardSync: boolean;
  windowHeightPx: number;
  typingMode: 'vni' | 'telex';
  speakerName: string;
  speakers: string[];
  toast: { text: string; isError?: boolean } | null;
  doctorRunning: boolean;
  checks: DoctorCheckItem[];
  fileTransport: FileTransportPref;
  filesSubTab: FilesSubTab;
  mediaFilter: MediaFilter;
  mediaViewMode: MediaViewMode;
  mediaItems: SimMediaItem[];
  selectedMediaIds: string[];
  folderItems: SimFolderItem[];
  filesBanner: string | null;
  onSetHubTab: (tab: HubTab) => void;
  onToggleConnect: () => void;
  onHome: () => void;
  onSwitcher: () => void;
  onToggleLock: () => void;
  onScreenshot: () => void;
  onTogglePin: () => void;
  onZoomOut: () => void;
  onZoomIn: () => void;
  onRotate: () => void;
  onTogglePcAudio: () => void;
  onToggleMute: () => void;
  onVolumeChange: (val: number) => void;
  onToggleAutoMutePhone: () => void;
  onToggleClipboardSync: () => void;
  onWindowHeightChange: (px: number) => void;
  onSpeakerChange: (name: string) => void;
  onTypingModeChange: (mode: 'vni' | 'telex') => void;
  onThemeChange: (dark: boolean) => void;
  onToggleAirPlay: () => void;
  onSwitchTransport: () => void;
  onRescanDoctor: () => void;
  onFixDoctor: (id: string) => void;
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

export default function ControlHubWindow(props: ControlHubWindowProps) {
  const { release } = useRelease();
  const {
    copy,
    channel,
    connected,
    hubTab,
    hubDark,
    pinned,
    landscape,
    zoomLevel,
    pcAudioEnabled,
    pcMuted,
    pcVolume,
    autoMutePhone,
    clipboardSync,
    windowHeightPx,
    typingMode,
    speakerName,
    speakers,
    toast,
    doctorRunning,
    checks,
  } = props;

  const pal: HubPalette = hubDark
    ? {
        shell: '#0c0e14',
        shellBorder: '#272c3a',
        card: '#151822',
        cardBorder: '#262b39',
        hairline: '#232836',
        tile: '#212634',
        tileHover: '#2d3345',
        text: '#f5f7fb',
        textSec: '#9aa3b4',
        textTer: '#6e7789',
        accent: '#0a84ff',
        green: '#30d158',
        amber: '#ff9f0a',
        red: '#ff453a',
        dock: '#141721',
        dockPill: '#252b3b',
      }
    : {
        shell: '#f2f4f8',
        shellBorder: '#d5dae4',
        card: '#ffffff',
        cardBorder: '#e3e7f0',
        hairline: '#e8ecf4',
        tile: '#edf0f6',
        tileHover: '#e1e6f0',
        text: '#11141b',
        textSec: '#5b6475',
        textTer: '#828b9c',
        accent: '#007aff',
        green: '#189a3a',
        amber: '#c27803',
        red: '#dc2e26',
        dock: '#ffffff',
        dockPill: '#e6f2ff',
      };

  const islandText = toast
    ? toast.text
    : !connected
    ? 'iDock'
    : channel === 'airplay'
    ? 'iDock · AirPlay'
    : (props.locale === 'vi' ? 'Đã kết nối qua ' : 'Connected via ') + (channel === 'wifi' ? 'Wi-Fi' : 'USB');

  const islandDot = toast
    ? toast.isError
      ? pal.red
      : pal.green
    : !connected
    ? '#3b82f6'
    : channel === 'airplay'
    ? pal.accent
    : pal.green;

  const tiles = [
    { id: 'home', label: copy.tiles.home, icon: Home, active: false, onClick: props.onHome },
    { id: 'switcher', label: copy.tiles.switcher, icon: Layers, active: false, onClick: props.onSwitcher },
    { id: 'lock', label: copy.tiles.lock, icon: Lock, active: false, onClick: props.onToggleLock },
    { id: 'shot', label: copy.tiles.screenshot, icon: Camera, active: false, onClick: props.onScreenshot },
    { id: 'pin', label: copy.tiles.pin, icon: Pin, active: pinned, onClick: props.onTogglePin },
    { id: 'zout', label: copy.tiles.zoomOut, icon: ZoomOut, active: zoomLevel === 0, onClick: props.onZoomOut },
    { id: 'zin', label: copy.tiles.zoomIn, icon: ZoomIn, active: zoomLevel === 2, onClick: props.onZoomIn },
    { id: 'rot', label: copy.tiles.rotate, icon: RotateCw, active: landscape, onClick: props.onRotate },
  ];

  const effectiveVol = pcAudioEnabled && !pcMuted ? pcVolume : 0;
  const warnCount = checks.filter((c) => c.status === 'warn').length;
  const hubTone = hubDark ? 'dark' : 'light';

  return (
    <div
      lang={props.locale}
      className="flex h-full w-full flex-col overflow-hidden rounded-[22px] select-none transition-colors duration-200"
      style={{
        backgroundColor: pal.shell,
        border: `1px solid ${pal.shellBorder}`,
        color: pal.text,
        boxShadow: '0 22px 48px rgba(0,0,0,0.65)',
      }}
    >
      {/* Top Bar + Dynamic Island */}
      <div className="relative flex shrink-0 items-center justify-between px-3 pt-2.5 pb-1.5">
        <UiButton
          key={`rescan-${hubTone}`}
          variant="solid"
          size="sm"
          onClick={props.onRescanDoctor}
          title={copy.rescan}
          aria-label={copy.rescan}
          className="h-6 w-6 rounded-full border px-0 [&_svg]:size-3"
          style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.text }}
        >
          <RefreshCw className={`h-3 w-3 ${doctorRunning ? 'animate-spin' : ''}`} />
        </UiButton>

        {/* Centered Dynamic Island (v0.6.0 exact styling) */}
        <div
          className="flex h-6 max-w-[190px] items-center gap-1.5 rounded-full bg-[#07090e] px-2.5 text-[10px] font-medium text-white transition-all"
          style={{ border: `1px solid ${connected || toast ? `${islandDot}99` : 'rgba(255,255,255,0.16)'}` }}
        >
          <span className="h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: islandDot }} />
          <span className="truncate tabular-nums">{islandText}</span>
        </div>

        {/* Right Window Controls */}
        <div className="flex items-center gap-1">
          <span
            className="flex h-5 w-5 items-center justify-center rounded-full border"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            {pinned ? <Minimize2 className="h-2.5 w-2.5" /> : <Maximize2 className="h-2.5 w-2.5" />}
          </span>
          <span
            className="flex h-5 w-5 items-center justify-center rounded-full border"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <Minus className="h-2.5 w-2.5" />
          </span>
          <UiButton
            key={`close-${hubTone}`}
            variant="solid"
            size="sm"
            onClick={props.onToggleConnect}
            title={connected ? copy.disconnect : copy.connect}
            aria-label={connected ? copy.disconnect : copy.connect}
            className="h-5 w-5 rounded-full border px-0 hover:bg-[#ff453a] hover:text-white [&_svg]:size-2.5"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <X className="h-2.5 w-2.5" />
          </UiButton>
        </div>
      </div>

      {/* Scrollable Hub Body */}
      <div
        className={`thin-scrollbar overscroll-contain min-h-0 flex-1 space-y-2.5 overflow-y-auto px-3 py-1.5 ${
          hubDark ? 'surface-scroll-dark' : 'surface-scroll-light'
        }`}
      >
        {hubTab === 'devices' && (
          <>
            {/* Hero iPhone Card (v0.6.0 exact styling) */}
            <div
              className="flex items-center justify-between gap-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex min-w-0 items-center gap-2.5">
                <div className="flex h-9 w-5 shrink-0 flex-col items-center justify-between rounded-[5px] border border-slate-400/70 bg-gradient-to-b from-sky-400 to-blue-600 p-0.5 shadow-inner">
                  <span className="h-[2px] w-2 rounded-full bg-black/90" />
                  <span className="h-[1.5px] w-2.5 rounded-full bg-white/80" />
                </div>
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <span className="truncate text-xs font-semibold">{copy.deviceName}</span>
                    <span className="inline-flex items-center gap-1 text-[10px] font-semibold" style={{ color: pal.textSec }}>
                      <span className="inline-flex h-2.5 w-4 items-center rounded-[2px] border border-current p-[1px]">
                        <span className="h-full w-[90%] rounded-[1px]" style={{ backgroundColor: pal.green }} />
                      </span>
                      96%
                    </span>
                    {connected && (
                      <span
                        className="inline-flex items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[9px] font-semibold"
                        style={{
                          backgroundColor: channel === 'airplay' ? `${pal.accent}24` : `${pal.green}24`,
                          color: channel === 'airplay' ? pal.accent : pal.green,
                          border: `1px solid ${channel === 'airplay' ? `${pal.accent}55` : `${pal.green}55`}`,
                        }}
                      >
                        {channel === 'usb' ? <Usb className="h-2.5 w-2.5" /> : <Wifi className="h-2.5 w-2.5" />}
                        {channel === 'airplay' ? 'AirPlay' : channel === 'usb' ? 'USB' : 'Wi-Fi'}
                      </span>
                    )}
                  </div>
                  <div className="mt-0.5 truncate text-[10px]" style={{ color: pal.textSec }}>
                    {copy.deviceSubtitle}
                  </div>
                </div>
              </div>

              <UiButton
                key={`connect-${hubTone}`}
                variant="solid"
                size="sm"
                onClick={props.onToggleConnect}
                className="h-6 shrink-0 rounded-full px-3 text-[10.5px] font-semibold"
                style={
                  connected
                    ? {
                        backgroundColor: hubDark ? 'rgba(255, 69, 58, 0.24)' : 'rgba(220, 46, 38, 0.14)',
                        color: hubDark ? '#ff8b84' : pal.red,
                        border: `1px solid ${hubDark ? 'rgba(255, 69, 58, 0.45)' : 'rgba(220, 46, 38, 0.35)'}`,
                      }
                    : {
                        backgroundColor: pal.accent,
                        color: '#ffffff',
                        border: `1px solid ${pal.accent}`,
                      }
                }
              >
                {connected ? copy.disconnect : copy.connect}
              </UiButton>
            </div>

            {/* ĐIỀU KHIỂN NHANH 4x2 Tile Grid (v0.6.0 exact label & tiles) */}
            <div>
              <div className="mb-1.5 px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
                {copy.sectionControlCenter}
              </div>
              <div className="grid grid-cols-4 gap-1.5">
                {tiles.map((tile) => {
                  const Icon = tile.icon;
                  return (
                    <UiButton
                      key={`${tile.id}-${hubTone}`}
                      variant={tile.active ? 'solid' : 'outline'}
                      size="sm"
                      onClick={tile.onClick}
                      className="!h-12 w-full rounded-[12px] border !px-0 !text-[9px] font-medium"
                      style={{
                        backgroundColor: tile.active ? pal.accent : pal.tile,
                        borderColor: tile.active ? '#60a5fa' : pal.cardBorder,
                        color: tile.active ? '#ffffff' : pal.text,
                      }}
                    >
                      <span className="flex w-full flex-col items-center justify-center gap-1">
                        <Icon className="h-3.5 w-3.5" />
                        <span className="max-w-full truncate px-0.5">{tile.label}</span>
                      </span>
                    </UiButton>
                  );
                })}
              </div>
            </div>

            {/* Âm thanh iPhone Card (v0.6.0 exact layout with speaker icon) */}
            <div
              className="rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-1.5 text-[11px] font-semibold">
                  {effectiveVol > 0 ? (
                    <Volume2 className="h-3.5 w-3.5" style={{ color: pal.accent }} />
                  ) : (
                    <VolumeX className="h-3.5 w-3.5" style={{ color: pal.textTer }} />
                  )}
                  <span>{copy.audioLabel}</span>
                </div>
                <div className="flex items-center gap-1.5">
                  <UiButton
                    key={`mute-dev-${hubTone}`}
                    variant="solid"
                    size="sm"
                    onClick={props.onToggleMute}
                    className="!h-6 rounded-full !px-2 !text-[9.5px] font-medium"
                    style={{
                      backgroundColor: pcMuted ? `${pal.amber}24` : pal.tile,
                      color: pcMuted ? pal.amber : pal.textSec,
                    }}
                  >
                    {pcMuted ? copy.muted : copy.mute}
                  </UiButton>
                  <UiSwitch
                    size="xs"
                    tone={hubTone}
                    checked={pcAudioEnabled}
                    onCheckedChange={() => props.onTogglePcAudio()}
                    aria-label={copy.audioLabel}
                  />
                </div>
              </div>

              <div className="mt-2.5 flex items-center gap-2">
                <UiSlider
                  size="xs"
                  tone={hubTone}
                  min={0}
                  max={100}
                  value={effectiveVol}
                  onValueChange={props.onVolumeChange}
                  aria-label={copy.audioLabel}
                  className="flex-1"
                />
                <span className="w-7 text-right font-mono text-[10px] font-semibold tabular-nums" style={{ color: pal.accent }}>
                  {effectiveVol}%
                </span>
              </div>
            </div>

            {/* Compact Transport Bar (Switch USB/Wi-Fi & AirPlay cleanly without clutter) */}
            <div className="grid grid-cols-2 gap-1.5">
              <UiButton
                key={`transport-${hubTone}`}
                size="sm"
                onClick={props.onSwitchTransport}
                icon={
                  channel === 'usb' ? (
                    <Wifi className="h-3 w-3" style={{ color: pal.green }} />
                  ) : (
                    <Usb className="h-3 w-3" style={{ color: pal.accent }} />
                  )
                }
                className="h-8 w-full rounded-[11px] border !gap-1 !px-1 !text-[9.5px] font-semibold"
                style={{
                  backgroundColor: pal.card,
                  borderColor: pal.cardBorder,
                  color: pal.text,
                }}
              >
                {channel === 'usb' ? copy.switchWifi : copy.switchUsb}
              </UiButton>
              <UiButton
                key={`airplay-${hubTone}`}
                variant={channel === 'airplay' ? 'solid' : 'outline'}
                size="sm"
                onClick={props.onToggleAirPlay}
                icon={<Airplay className="h-3 w-3" style={{ color: pal.accent }} />}
                className="h-8 w-full rounded-[11px] border !gap-1 !px-1 !text-[9.5px] font-semibold"
                style={{
                  backgroundColor: channel === 'airplay' ? `${pal.accent}22` : pal.card,
                  borderColor: channel === 'airplay' ? pal.accent : pal.cardBorder,
                  color: channel === 'airplay' ? pal.accent : pal.text,
                }}
              >
                {channel === 'airplay' ? copy.airplayActive : copy.airplayOpen}
              </UiButton>
            </div>
          </>
        )}

        {hubTab === 'files' && (
          <Suspense fallback={null}>
            <ControlHubFilesTab
              copy={copy}
              pal={pal}
              hubDark={hubDark}
              channel={channel}
              fileTransport={props.fileTransport}
              filesSubTab={props.filesSubTab}
              mediaFilter={props.mediaFilter}
              mediaViewMode={props.mediaViewMode}
              mediaItems={props.mediaItems}
              selectedMediaIds={props.selectedMediaIds}
              folderItems={props.folderItems}
              filesBanner={props.filesBanner}
              onSetFileTransport={props.onSetFileTransport}
              onSetFilesSubTab={props.onSetFilesSubTab}
              onSetMediaFilter={props.onSetMediaFilter}
              onSetMediaViewMode={props.onSetMediaViewMode}
              onToggleMediaSelect={props.onToggleMediaSelect}
              onToggleSelectAllMedia={props.onToggleSelectAllMedia}
              onDownloadSelectedMedia={props.onDownloadSelectedMedia}
              onBackupNewMedia={props.onBackupNewMedia}
              onCreateFolder={props.onCreateFolder}
              onSendSampleFile={props.onSendSampleFile}
              onDownloadFolderItem={props.onDownloadFolderItem}
              onDeleteFolderItem={props.onDeleteFolderItem}
              onDismissBanner={props.onDismissBanner}
              onRefreshFiles={props.onRefreshFiles}
            />
          </Suspense>
        )}

        {hubTab === 'doctor' && (
          <div className="space-y-2">
            <div className="flex items-center justify-between px-0.5">
              <span className="text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
                {copy.doctorTitle}
              </span>
              <UiButton
                key={`doc-rescan-${hubTone}`}
                size="sm"
                onClick={props.onRescanDoctor}
                disabled={doctorRunning}
                icon={<RefreshCw className={`h-2.5 w-2.5 ${doctorRunning ? 'animate-spin' : ''}`} />}
                className="h-6 rounded-full border px-2.5 text-[9.5px] font-semibold"
                style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.text }}
              >
                {copy.rescan}
              </UiButton>
            </div>

            {/* v0.6.0 Top Summary Card */}
            <div
              className="flex items-center gap-2 rounded-[12px] px-2.5 py-2"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <span
                className="shrink-0 rounded-full px-2 py-0.5 text-[8.5px] font-semibold"
                style={{
                  backgroundColor: warnCount > 0 ? `${pal.amber}22` : `${pal.green}22`,
                  color: warnCount > 0 ? pal.amber : pal.green,
                  border: `1px solid ${warnCount > 0 ? `${pal.amber}55` : `${pal.green}55`}`,
                }}
              >
                {warnCount > 0 ? `${copy.badgeWarn} (${warnCount})` : copy.badgeOk}
              </span>
              <span className="text-[9.5px] leading-snug" style={{ color: pal.textSec }}>
                {warnCount > 0 ? copy.doctorSummaryWarn : copy.doctorSummaryOk}
              </span>
            </div>

            {/* Grouped Diagnostics List */}
            <div
              className="space-y-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              {checks.map((c, idx) => (
                <div key={c.id}>
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex min-w-0 items-center gap-1.5">
                      <span
                        className="shrink-0 rounded-full px-1.5 py-0.5 text-[8.5px] font-semibold"
                        style={{
                          backgroundColor: c.status === 'pass' ? `${pal.green}22` : `${pal.amber}22`,
                          color: c.status === 'pass' ? pal.green : pal.amber,
                          border: `1px solid ${c.status === 'pass' ? `${pal.green}44` : `${pal.amber}44`}`,
                        }}
                      >
                        {c.status === 'pass' ? copy.badgeOk : copy.badgeWarn}
                      </span>
                      <span className="truncate text-[10.5px] font-semibold">{c.title}</span>
                    </div>
                    {c.status === 'warn' && c.fixable && (
                      <UiButton
                        key={`fix-${c.id}-${hubTone}`}
                        variant="solid"
                        size="sm"
                        onClick={() => props.onFixDoctor(c.id)}
                        className="h-5 shrink-0 rounded-full px-2.5 text-[9px] font-semibold text-white"
                        style={{ backgroundColor: pal.accent }}
                      >
                        {copy.fixNow}
                      </UiButton>
                    )}
                  </div>
                  <p className="mt-1 text-[9.5px] leading-snug" style={{ color: pal.textSec }}>
                    {c.summary}
                  </p>
                  {c.hint && c.status === 'warn' && (
                    <p className="mt-0.5 text-[8.5px] leading-snug" style={{ color: pal.textTer }}>
                      {c.hint}
                    </p>
                  )}
                  {idx + 1 < checks.length && <div className="mt-2 h-px" style={{ backgroundColor: pal.hairline }} />}
                </div>
              ))}
            </div>
          </div>
        )}

        {hubTab === 'settings' && (
          <div className="space-y-2">
            {/* ÂM THANH Section (v0.6.0 exact card) */}
            <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
              {copy.settings.audioSection}
            </div>
            <div
              className="space-y-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[10.5px] font-medium">{copy.settings.pcAudio}</span>
                <UiSwitch
                  size="xs"
                  tone={hubTone}
                  checked={pcAudioEnabled}
                  onCheckedChange={() => props.onTogglePcAudio()}
                  aria-label={copy.settings.pcAudio}
                />
              </div>
              <div className="h-px" style={{ backgroundColor: pal.hairline }} />
              <div>
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[10.5px] font-medium">{copy.settings.autoMute}</span>
                  <UiSwitch
                    size="xs"
                    tone={hubTone}
                    checked={autoMutePhone}
                    onCheckedChange={() => props.onToggleAutoMutePhone()}
                    aria-label={copy.settings.autoMute}
                  />
                </div>
                <p className="mt-1 text-[9px] leading-snug" style={{ color: pal.textTer }}>
                  {copy.settings.autoMuteHint}
                </p>
              </div>
              <div className="h-px" style={{ backgroundColor: pal.hairline }} />
              <div>
                <div className="flex items-center justify-between gap-2 text-[10px]">
                  <span className="font-medium">{copy.settings.volumeLabel}</span>
                  <div className="flex items-center gap-1.5">
                    <span className="font-mono font-semibold tabular-nums" style={{ color: pal.accent }}>
                      {effectiveVol}%
                    </span>
                    <UiButton
                      key={`mute-set-${hubTone}`}
                      variant="solid"
                      size="sm"
                      onClick={props.onToggleMute}
                      className="!h-6 rounded-full !px-2 !text-[9px] font-medium"
                      style={{ backgroundColor: pal.tile, color: pal.textSec }}
                    >
                      {pcMuted ? copy.muted : copy.mute}
                    </UiButton>
                  </div>
                </div>
                <UiSlider
                  size="xs"
                  tone={hubTone}
                  min={0}
                  max={100}
                  value={effectiveVol}
                  onValueChange={props.onVolumeChange}
                  aria-label={copy.settings.volumeLabel}
                  className="mt-1.5"
                />
              </div>
              <div className="h-px" style={{ backgroundColor: pal.hairline }} />
              <div>
                <UiSelect
                  label={copy.settings.speakerLabel}
                  value={speakerName}
                  onValueChange={props.onSpeakerChange}
                  options={speakers}
                  tone={hubTone}
                />
              </div>
            </div>

            {/* GIAO DIỆN & CỬA SỔ Section (v0.6.0 exact card) */}
            <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
              {copy.settings.windowSection}
            </div>
            <div
              className="space-y-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div>
                <div className="mb-1 text-[10px] font-medium">{copy.settings.language}</div>
                <UiTabs<'auto' | 'vi' | 'en'>
                  aria-label={copy.settings.language}
                  value={props.language}
                  onValueChange={props.onLanguageChange}
                  size="sm"
                  tone={hubTone}
                  highlightClassName={hubDark ? 'bg-[#343b50]' : 'bg-[#0068d9]'}
                  className="w-full rounded-lg p-0.5 [&_button]:h-7 [&_button]:flex-1 [&_button]:rounded-md [&_button]:px-1 [&_button]:text-[10px] [&_button[aria-checked=true]]:text-white"
                  options={[
                    { value: 'auto', label: copy.settings.autoLanguage },
                    { value: 'vi', label: 'Tiếng Việt' },
                    { value: 'en', label: 'English' },
                  ]}
                />
              </div>
              <div>
                <div className="mb-1 text-[10px] font-medium">{copy.settings.themeLabel}</div>
                <UiTabs<'dark' | 'light'>
                  aria-label={copy.settings.themeLabel}
                  value={hubDark ? 'dark' : 'light'}
                  onValueChange={(next) => props.onThemeChange(next === 'dark')}
                  size="sm"
                  tone={hubTone}
                  highlightClassName={hubDark ? 'bg-[#252b3b]' : 'bg-[#007aff]'}
                  className="w-full rounded-lg p-0.5 [&_button]:h-6 [&_button]:flex-1 [&_button]:rounded-md [&_button]:text-[9.5px] [&_button[aria-checked=true]]:text-white"
                  options={[
                    { value: 'dark', label: copy.settings.darkMode },
                    { value: 'light', label: copy.settings.lightMode },
                  ]}
                />
              </div>

              <div className="h-px" style={{ backgroundColor: pal.hairline }} />

              <div className="flex items-center justify-between gap-2">
                <span className="text-[10.5px] font-medium">{copy.settings.pinTop}</span>
                <UiSwitch
                  size="xs"
                  tone={hubTone}
                  checked={pinned}
                  onCheckedChange={() => props.onTogglePin()}
                  aria-label={copy.settings.pinTop}
                />
              </div>

              <div className="h-px" style={{ backgroundColor: pal.hairline }} />

              <div className="flex items-center justify-between gap-2">
                <span className="text-[10.5px] font-medium">{copy.settings.clipboardSync}</span>
                <UiSwitch
                  size="xs"
                  tone={hubTone}
                  checked={clipboardSync}
                  onCheckedChange={() => props.onToggleClipboardSync()}
                  aria-label={copy.settings.clipboardSync}
                />
              </div>

              <div className="h-px" style={{ backgroundColor: pal.hairline }} />

              <div>
                <div className="flex items-center justify-between text-[10px]">
                  <span className="font-medium">{copy.settings.windowSize}</span>
                  <span className="font-mono font-semibold tabular-nums" style={{ color: pal.accent }}>
                    {windowHeightPx} px
                  </span>
                </div>
                <UiSlider
                  size="xs"
                  tone={hubTone}
                  min={640}
                  max={1020}
                  step={20}
                  value={windowHeightPx}
                  onValueChange={props.onWindowHeightChange}
                  aria-label={copy.settings.windowSize}
                  className="mt-1.5"
                />
              </div>

              <div className="h-px" style={{ backgroundColor: pal.hairline }} />

              <div className="flex items-center justify-between gap-2">
                <span className="text-[10.5px] font-medium">{copy.settings.typingMode}</span>
                <UiTabs<'vni' | 'telex'>
                  aria-label={copy.settings.typingMode}
                  value={typingMode}
                  onValueChange={props.onTypingModeChange}
                  size="sm"
                  tone={hubTone}
                  highlightClassName="bg-[#007aff]"
                  className="rounded-lg p-0.5 [&_button]:h-5 [&_button]:rounded-md [&_button]:px-2 [&_button]:text-[9px] [&_button]:uppercase [&_button[aria-checked=true]]:text-white"
                  options={[
                    { value: 'vni', label: 'VNI' },
                    { value: 'telex', label: 'Telex' },
                  ]}
                />
              </div>
            </div>
          </div>
        )}
      </div>

      <div className="shrink-0 px-3 pt-1 pb-2">
        <UiTabs<HubTab>
          aria-label={props.locale === 'vi' ? 'Bảng điều khiển' : 'Control panel'}
          value={hubTab}
          onValueChange={props.onSetHubTab}
          size="sm"
          tone={hubTone}
          highlightClassName={hubDark ? 'bg-[#252b3b]' : 'bg-[#e6f2ff]'}
          className="w-full border border-current/15 p-1 [&_button]:h-6 [&_button]:min-w-0 [&_button]:flex-1 [&_button]:gap-0.5 [&_button]:px-0 [&_button]:text-[9.5px] max-[360px]:[&_button_svg]:hidden [&_button_svg]:size-3"
          options={(
            [
              ['devices', Smartphone, copy.tabs.devices],
              ['files', Folder, copy.tabs.files],
              ['doctor', ShieldCheck, copy.tabs.doctor],
              ['settings', SlidersHorizontal, copy.tabs.settings],
            ] as const
          ).map(([id, Icon, label]) => ({
            value: id,
            label: <span className="truncate">{label}</span>,
            icon: <Icon className="h-3 w-3 shrink-0" style={{ color: hubTab === id ? pal.accent : pal.textSec }} />,
          }))}
        />
        <div className="mt-1 flex items-center justify-center gap-1 font-mono text-[8.5px]" style={{ color: pal.textTer }}>
          <span>iDock{release?.tag ? ` ${release.tag}` : ''}</span>
          <span>·</span>
          <span>by phohoccode</span>
        </div>
      </div>
    </div>
  );
}
