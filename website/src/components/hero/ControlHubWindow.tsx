import { lazy, Suspense } from 'react';
import {
  Folder,
  Minimize2,
  Minus,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal,
  Smartphone,
  Square,
  X,
} from 'lucide-react';
import { UiButton, UiTabs } from '@/components/ui';
import { useRelease } from '@/lib/release-client';
import ControlHubDevicesTab from './ControlHubDevicesTab';
import ControlHubDoctorTab from './ControlHubDoctorTab';
import ControlHubSettingsTab from './ControlHubSettingsTab';
import type { HubPalette } from './ControlHubFilesTab';
import type {
  DoctorCheckItem,
  DoctorFilter,
  FileTransportPref,
  FilesSubTab,
  HeroSimCopy,
  HubTab,
  MediaFilter,
  MediaViewMode,
  SimFolderItem,
  SimMediaItem,
  SimPlatform,
  TransportChannel,
} from './types';

const ControlHubFilesTab = lazy(() => import('./ControlHubFilesTab'));

interface ControlHubWindowProps {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  channel: TransportChannel;
  connected: boolean;
  hubTab: HubTab;
  hubDark: boolean;
  language: 'auto' | 'vi' | 'en';
  onLanguageChange: (value: 'auto' | 'vi' | 'en') => void;
  platform: SimPlatform;
  androidScreenOff: boolean;
  doctorFilter: DoctorFilter;
  refreshingAudio: boolean;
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
  onSwitchPlatform: (platform: SimPlatform) => void;
  onFocusWindow: () => void;
  onToggleAndroidScreenOff: () => void;
  onSetDoctorFilter: (filter: DoctorFilter) => void;
  onRefreshAudio: () => void;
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
    platform,
    channel,
    connected,
    hubTab,
    hubDark,
    pcAudioEnabled,
    pcMuted,
    pcVolume,
    toast,
    doctorRunning,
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

  const isAndroid = platform === 'android';

  const islandText = toast
    ? toast.text
    : !connected
    ? 'iDock'
    : channel === 'airplay' && !isAndroid
    ? 'iDock · AirPlay'
    : `${isAndroid ? copy.androidDeviceName : copy.deviceName} · ${channel === 'wifi' ? 'Wi-Fi' : 'USB'}`;

  const islandDot = toast
    ? toast.isError
      ? pal.red
      : pal.green
    : !connected
    ? '#3b82f6'
    : channel === 'airplay' && !isAndroid
    ? pal.accent
    : pal.green;

  const effectiveVol = pcAudioEnabled && !pcMuted ? pcVolume : 0;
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
      {/* Top Bar + Symmetric Centered Dynamic Island */}
      <div className="grid shrink-0 grid-cols-[64px_minmax(0,1fr)_64px] items-center gap-1.5 px-3 pt-2.5 pb-1.5">
        <div className="flex items-center gap-1 justify-self-start">
          <UiButton
            key={`rescan-${hubTone}`}
            variant="solid"
            size="sm"
            onClick={props.onRescanDoctor}
            title={copy.rescan}
            aria-label={copy.rescan}
            className="h-5 w-5 rounded-full border px-0 [&_svg]:size-2.5"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.text }}
          >
            <RefreshCw className={`h-2.5 w-2.5 ${doctorRunning ? 'animate-spin' : ''}`} />
          </UiButton>
          <span
            className="flex h-5 w-5 items-center justify-center rounded-full border"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
            aria-hidden="true"
          >
            <Minimize2 className="h-2.5 w-2.5" />
          </span>
        </div>

        {/* Mathematically Centered Dynamic Island */}
        <div className="flex w-full min-w-0 justify-center">
          <button
            type="button"
            onClick={props.onFocusWindow}
            className="flex h-6 max-w-full cursor-pointer items-center gap-1.5 rounded-full bg-[#07090e] px-2.5 text-[9.5px] font-medium text-white transition-all"
            style={{ border: `1px solid ${connected || toast ? `${islandDot}99` : 'rgba(255,255,255,0.16)'}` }}
          >
            <span className="h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: islandDot }} />
            <span className="truncate tabular-nums">{islandText}</span>
          </button>
        </div>

        {/* Right Window Controls (Minimize, Maximize, Close) */}
        <div className="flex items-center gap-1 justify-self-end">
          <span
            className="flex h-5 w-5 items-center justify-center rounded-full border"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
            aria-hidden="true"
          >
            <Minus className="h-2.5 w-2.5" />
          </span>
          <span
            className="flex h-5 w-5 items-center justify-center rounded-full border"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
            aria-hidden="true"
          >
            <Square className="h-2 w-2" />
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
          <ControlHubDevicesTab
            copy={copy}
            pal={pal}
            hubDark={hubDark}
            hubTone={hubTone}
            platform={platform}
            androidScreenOff={props.androidScreenOff}
            channel={channel}
            connected={connected}
            pinned={props.pinned}
            landscape={props.landscape}
            zoomLevel={props.zoomLevel}
            pcAudioEnabled={pcAudioEnabled}
            pcMuted={pcMuted}
            effectiveVol={effectiveVol}
            onToggleConnect={props.onToggleConnect}
            onSwitchPlatform={props.onSwitchPlatform}
            onFocusWindow={props.onFocusWindow}
            onToggleAndroidScreenOff={props.onToggleAndroidScreenOff}
            onHome={props.onHome}
            onSwitcher={props.onSwitcher}
            onToggleLock={props.onToggleLock}
            onScreenshot={props.onScreenshot}
            onTogglePin={props.onTogglePin}
            onZoomOut={props.onZoomOut}
            onZoomIn={props.onZoomIn}
            onRotate={props.onRotate}
            onTogglePcAudio={props.onTogglePcAudio}
            onToggleMute={props.onToggleMute}
            onVolumeChange={props.onVolumeChange}
            onSwitchTransport={props.onSwitchTransport}
            onToggleAirPlay={props.onToggleAirPlay}
          />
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
          <ControlHubDoctorTab
            copy={copy}
            pal={pal}
            hubDark={hubDark}
            hubTone={hubTone}
            doctorRunning={doctorRunning}
            doctorFilter={props.doctorFilter}
            checks={props.checks}
            onSetDoctorFilter={props.onSetDoctorFilter}
            onRescanDoctor={props.onRescanDoctor}
            onFixDoctor={props.onFixDoctor}
          />
        )}

        {hubTab === 'settings' && (
          <ControlHubSettingsTab
            copy={copy}
            pal={pal}
            hubDark={hubDark}
            hubTone={hubTone}
            language={props.language}
            pcAudioEnabled={pcAudioEnabled}
            pcMuted={pcMuted}
            effectiveVol={effectiveVol}
            autoMutePhone={props.autoMutePhone}
            speakerName={props.speakerName}
            speakers={props.speakers}
            refreshingAudio={props.refreshingAudio}
            pinned={props.pinned}
            clipboardSync={props.clipboardSync}
            windowHeightPx={props.windowHeightPx}
            typingMode={props.typingMode}
            onLanguageChange={props.onLanguageChange}
            onThemeChange={props.onThemeChange}
            onTogglePcAudio={props.onTogglePcAudio}
            onToggleAutoMutePhone={props.onToggleAutoMutePhone}
            onToggleMute={props.onToggleMute}
            onVolumeChange={props.onVolumeChange}
            onSpeakerChange={props.onSpeakerChange}
            onRefreshAudio={props.onRefreshAudio}
            onTogglePin={props.onTogglePin}
            onToggleClipboardSync={props.onToggleClipboardSync}
            onWindowHeightChange={props.onWindowHeightChange}
            onTypingModeChange={props.onTypingModeChange}
          />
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
