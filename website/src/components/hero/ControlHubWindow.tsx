import {
  Airplay,
  Camera,
  CodeXml,
  HardDrive,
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
  Wifi,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import type { DoctorCheckItem, HeroSimCopy, HubTab, TransportChannel } from './types';

interface ControlHubWindowProps {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  channel: TransportChannel;
  connected: boolean;
  hubTab: HubTab;
  hubDark: boolean;
  pinned: boolean;
  landscape: boolean;
  zoomLevel: 0 | 1 | 2;
  pcAudioEnabled: boolean;
  pcMuted: boolean;
  pcVolume: number;
  autoMutePhone: boolean;
  typingMode: 'vni' | 'telex';
  speakerName: string;
  speakers: string[];
  toast: { text: string; isError?: boolean } | null;
  doctorRunning: boolean;
  checks: DoctorCheckItem[];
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
  onSpeakerChange: (name: string) => void;
  onTypingModeChange: (mode: 'vni' | 'telex') => void;
  onThemeChange: (dark: boolean) => void;
  onToggleAirPlay: () => void;
  onSwitchTransport: () => void;
  onRescanDoctor: () => void;
  onFixDoctor: (id: string) => void;
}

export default function ControlHubWindow(props: ControlHubWindowProps) {
  const {
    copy,
    locale,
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
    typingMode,
    speakerName,
    speakers,
    toast,
    doctorRunning,
    checks,
  } = props;

  const isVi = locale === 'vi';

  const pal = hubDark
    ? {
        shell: '#0d0e14',
        shellBorder: '#2c303e',
        card: '#181a23',
        cardBorder: '#2a2e3c',
        hairline: '#262a36',
        tile: '#242836',
        tileHover: '#32384a',
        text: '#f8f9fc',
        textSec: '#9aa2b2',
        textTer: '#70788a',
        accent: '#0a84ff',
        green: '#30d158',
        amber: '#ff9f0a',
        red: '#ff453a',
        dock: '#181b25',
        dockPill: '#2a3042',
      }
    : {
        shell: '#f2f3f7',
        shellBorder: '#d2d6e0',
        card: '#ffffff',
        cardBorder: '#e4e7ee',
        hairline: '#e8ebf1',
        tile: '#eceff6',
        tileHover: '#e0e5f0',
        text: '#12141a',
        textSec: '#626a7a',
        textTer: '#8a91a0',
        accent: '#007aff',
        green: '#189a3a',
        amber: '#c47000',
        red: '#dc2e26',
        dock: '#ffffff',
        dockPill: '#e6f2ff',
      };

  const islandText = toast
    ? toast.text
    : !connected
    ? 'iDock'
    : `iDock · ${channel === 'airplay' ? 'AirPlay' : channel === 'wifi' ? 'Wi-Fi' : 'USB'}`;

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

  return (
    <div
      className="flex h-full w-full flex-col overflow-hidden rounded-[20px] select-none transition-colors duration-200"
      style={{
        backgroundColor: pal.shell,
        border: `1px solid ${pal.shellBorder}`,
        color: pal.text,
        boxShadow: '0 22px 48px rgba(0,0,0,0.65)',
      }}
    >
      {/* Top Bar + Dynamic Island */}
      <div className="relative flex shrink-0 items-center justify-between px-3 pt-2.5 pb-1.5">
        <button
          type="button"
          onClick={props.onRescanDoctor}
          title={copy.rescan}
          className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full border transition-colors hover:brightness-110"
          style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.text }}
        >
          <RefreshCw className={`h-3 w-3 ${doctorRunning ? 'animate-spin' : ''}`} />
        </button>

        {/* Centered Dynamic Island */}
        <div
          className="flex h-6 max-w-[175px] items-center gap-1.5 rounded-full bg-[#090a0e] px-2.5 text-[10px] font-medium text-white transition-all"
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
          <button
            type="button"
            onClick={props.onToggleConnect}
            title={connected ? copy.disconnect : copy.connect}
            className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full border transition-colors hover:bg-[#ff453a] hover:text-white"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: pal.textSec }}
          >
            <X className="h-2.5 w-2.5" />
          </button>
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
            {/* Hero iPhone Card */}
            <div
              className="flex items-center justify-between gap-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex min-w-0 items-center gap-2.5">
                {/* Mini Titanium iPhone SVG Thumbnail */}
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
                          backgroundColor: channel === 'airplay' ? `${pal.accent}22` : `${pal.green}22`,
                          color: channel === 'airplay' ? pal.accent : pal.green,
                          border: `1px solid ${channel === 'airplay' ? pal.accent : pal.green}66`,
                        }}
                      >
                        {channel === 'usb' ? (
                          <Usb className="h-2.5 w-2.5" />
                        ) : channel === 'airplay' ? (
                          <Airplay className="h-2.5 w-2.5" />
                        ) : (
                          <Wifi className="h-2.5 w-2.5" />
                        )}
                        {channel === 'usb' ? 'USB' : channel === 'airplay' ? 'AirPlay' : 'Wi-Fi'}
                      </span>
                    )}
                  </div>
                  <div className="truncate text-[10px]" style={{ color: pal.textSec }}>
                    {copy.deviceSubtitle}
                  </div>
                </div>
              </div>

              <button
                type="button"
                onClick={props.onToggleConnect}
                className="shrink-0 cursor-pointer rounded-full px-3 py-1 text-[10.5px] font-semibold text-white transition-transform active:scale-95"
                style={{ backgroundColor: connected ? pal.red : pal.accent }}
              >
                {connected ? copy.disconnect : copy.connect}
              </button>
            </div>

            {/* Control Center 4x2 Grid */}
            <div>
              <div className="mb-1.5 flex items-center justify-between px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
                <span>{copy.sectionControlCenter}</span>
                <span className="font-mono tabular-nums" style={{ color: pal.textSec }}>
                  {connected ? (isVi ? 'Mượt mà' : 'Smooth') : (isVi ? 'Đang chờ' : 'Standby')}
                </span>
              </div>
              <div className="grid grid-cols-4 gap-1.5">
                {tiles.map((t) => {
                  const Icon = t.icon;
                  return (
                    <button
                      key={t.id}
                      type="button"
                      onClick={t.onClick}
                      className="flex h-[52px] cursor-pointer flex-col items-center justify-center gap-1 rounded-[12px] border px-1 transition-all active:scale-95"
                      style={{
                        backgroundColor: t.active ? pal.accent : pal.tile,
                        borderColor: t.active ? 'rgba(255,255,255,0.28)' : pal.cardBorder,
                        color: t.active ? '#ffffff' : pal.text,
                      }}
                    >
                      <Icon className="h-3.5 w-3.5" />
                      <span
                        className="w-full truncate text-center text-[9.5px] font-medium"
                        style={{ color: t.active ? '#ffffff' : pal.textSec }}
                      >
                        {t.label}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Inline Audio Controls Card */}
            <div
              className="rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[11px] font-medium">{copy.audioLabel}</span>
                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    onClick={props.onToggleMute}
                    className="cursor-pointer rounded-full px-2 py-0.5 text-[10px] font-medium transition-colors"
                    style={{
                      backgroundColor: pcMuted ? `${pal.red}33` : pal.tile,
                      color: pcMuted ? pal.red : pal.textSec,
                    }}
                  >
                    {pcMuted ? copy.muted : copy.mute}
                  </button>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={pcAudioEnabled}
                    aria-label={copy.audioLabel}
                    onClick={props.onTogglePcAudio}
                    className="relative h-5 w-9 cursor-pointer rounded-full transition-colors"
                    style={{ backgroundColor: pcAudioEnabled ? pal.green : pal.tileHover }}
                  >
                    <span
                      className="absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all"
                      style={{ left: pcAudioEnabled ? '18px' : '2px' }}
                    />
                  </button>
                </div>
              </div>
              <div className="mt-2 flex items-center gap-2">
                <input
                  type="range"
                  min={0}
                  max={100}
                  value={effectiveVol}
                  aria-label={copy.audioLabel}
                  onChange={(e) => props.onVolumeChange(Number(e.target.value))}
                  className="h-1.5 flex-1 cursor-pointer accent-[#0a84ff]"
                />
                <span className="w-8 text-right font-mono text-[10.5px] font-semibold tabular-nums" style={{ color: pal.accent }}>
                  {effectiveVol}%
                </span>
              </div>
            </div>

            {/* Quick Setup Card */}
            <div>
              <div className="mb-1.5 px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
                {copy.quickSetup}
              </div>
              <div
                className="space-y-2 rounded-[14px] p-2.5"
                style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
              >
                {/* Dev Mode */}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-[6px] bg-indigo-500 text-white">
                      <CodeXml className="h-3.5 w-3.5" />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-[11px] font-medium">{copy.devModeTitle}</div>
                      <div className="truncate text-[9.5px]" style={{ color: pal.textSec }}>
                        {copy.devModeSub}
                      </div>
                    </div>
                  </div>
                  <span
                    className="shrink-0 rounded-full px-2 py-0.5 text-[9.5px] font-semibold"
                    style={{ backgroundColor: `${pal.green}28`, color: pal.green }}
                  >
                    {copy.devModeBadge}
                  </span>
                </div>

                <div className="h-px" style={{ backgroundColor: pal.hairline }} />

                {/* AirPlay View-Only */}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-[6px] bg-sky-500 text-white">
                      <Airplay className="h-3.5 w-3.5" />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-[11px] font-medium">{copy.airplayTitle}</div>
                      <div className="truncate text-[9.5px]" style={{ color: pal.textSec }}>
                        {copy.airplaySub}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={props.onToggleAirPlay}
                    className="shrink-0 cursor-pointer rounded-full px-2.5 py-1 text-[9.5px] font-semibold transition-colors"
                    style={{
                      backgroundColor: channel === 'airplay' ? pal.accent : pal.tile,
                      color: channel === 'airplay' ? '#ffffff' : pal.text,
                    }}
                  >
                    {channel === 'airplay' ? copy.airplayActive : copy.airplayOpen}
                  </button>
                </div>

                <div className="h-px" style={{ backgroundColor: pal.hairline }} />

                {/* DDI */}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-[6px] bg-amber-500 text-white">
                      <HardDrive className="h-3.5 w-3.5" />
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-[11px] font-medium">{copy.ddiTitle}</div>
                      <div className="truncate text-[9.5px]" style={{ color: pal.textSec }}>
                        {copy.ddiSub}
                      </div>
                    </div>
                  </div>
                  <span
                    className="shrink-0 rounded-full px-2 py-0.5 text-[9.5px] font-semibold"
                    style={{ backgroundColor: `${pal.green}28`, color: pal.green }}
                  >
                    {copy.ddiBadge}
                  </span>
                </div>

                <div className="h-px" style={{ backgroundColor: pal.hairline }} />

                {/* Wireless Wi-Fi / USB Hot-Swap */}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className="flex h-6 w-6 shrink-0 items-center justify-center rounded-[6px] text-white"
                      style={{ backgroundColor: pal.green }}
                    >
                      {channel === 'usb' ? <Usb className="h-3.5 w-3.5" /> : <Wifi className="h-3.5 w-3.5" />}
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-[11px] font-medium">{copy.wirelessTitle}</div>
                      <div className="truncate text-[9.5px]" style={{ color: pal.textSec }}>
                        {channel === 'usb' ? copy.wirelessSubUsb : copy.wirelessSubWifi}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={props.onSwitchTransport}
                    className="shrink-0 cursor-pointer rounded-full px-2 py-1 text-[9.5px] font-semibold text-white transition-transform active:scale-95"
                    style={{ backgroundColor: pal.green }}
                  >
                    {channel === 'usb' ? copy.switchWifi : copy.switchUsb}
                  </button>
                </div>
              </div>
            </div>
          </>
        )}

        {hubTab === 'doctor' && (
          <>
            <div className="flex items-center justify-between px-0.5">
              <span className="text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
                {copy.doctorTitle}
              </span>
              <button
                type="button"
                onClick={props.onRescanDoctor}
                disabled={doctorRunning}
                className="cursor-pointer rounded-full px-2.5 py-0.5 text-[10px] font-semibold text-white disabled:opacity-60"
                style={{ backgroundColor: pal.accent }}
              >
                {copy.rescan}
              </button>
            </div>
            <div
              className="space-y-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              {checks.map((c, idx) => (
                <div key={c.id}>
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex min-w-0 items-center gap-1.5">
                      <span
                        className="shrink-0 rounded-full px-1.5 py-0.5 text-[8.5px] font-bold"
                        style={{
                          backgroundColor: c.status === 'pass' ? `${pal.green}24` : `${pal.amber}24`,
                          color: c.status === 'pass' ? pal.green : pal.amber,
                        }}
                      >
                        {c.status === 'pass' ? copy.badgeOk : copy.badgeWarn}
                      </span>
                      <span className="truncate text-[10.5px] font-semibold">{c.title}</span>
                    </div>
                    {c.status === 'warn' && c.fixable && (
                      <button
                        type="button"
                        onClick={() => props.onFixDoctor(c.id)}
                        className="shrink-0 cursor-pointer rounded-full px-2 py-0.5 text-[9.5px] font-semibold text-white"
                        style={{ backgroundColor: pal.accent }}
                      >
                        {copy.fixNow}
                      </button>
                    )}
                  </div>
                  <p className="mt-0.5 text-[9.5px] leading-snug" style={{ color: pal.textSec }}>
                    {c.summary}
                  </p>
                  {idx + 1 < checks.length && <div className="mt-2 h-px" style={{ backgroundColor: pal.hairline }} />}
                </div>
              ))}
            </div>
          </>
        )}

        {hubTab === 'settings' && (
          <>
            <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
              {copy.settings.audioSection}
            </div>
            <div
              className="space-y-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[11px] font-medium">{copy.settings.pcAudio}</span>
                <button
                  type="button"
                  onClick={props.onTogglePcAudio}
                  className="relative h-5 w-9 shrink-0 cursor-pointer rounded-full transition-colors"
                  style={{ backgroundColor: pcAudioEnabled ? pal.green : pal.tileHover }}
                >
                  <span
                    className="absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all"
                    style={{ left: pcAudioEnabled ? '18px' : '2px' }}
                  />
                </button>
              </div>
              <div className="h-px" style={{ backgroundColor: pal.hairline }} />
              <div>
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[11px] font-medium">{copy.settings.autoMute}</span>
                  <button
                    type="button"
                    onClick={props.onToggleAutoMutePhone}
                    className="relative h-5 w-9 shrink-0 cursor-pointer rounded-full transition-colors"
                    style={{ backgroundColor: autoMutePhone ? pal.green : pal.tileHover }}
                  >
                    <span
                      className="absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all"
                      style={{ left: autoMutePhone ? '18px' : '2px' }}
                    />
                  </button>
                </div>
                <p className="mt-1 text-[9.5px] leading-snug" style={{ color: pal.textTer }}>
                  {copy.settings.autoMuteHint}
                </p>
              </div>
              <div className="h-px" style={{ backgroundColor: pal.hairline }} />
              <div>
                <div className="mb-1 text-[10.5px] font-medium">{copy.settings.speakerLabel}</div>
                <div className="flex flex-wrap gap-1">
                  {speakers.map((s) => {
                    const active = s === speakerName;
                    return (
                      <button
                        key={s}
                        type="button"
                        onClick={() => props.onSpeakerChange(s)}
                        className="cursor-pointer rounded-lg px-2 py-1 text-[9.5px] font-medium transition-colors"
                        style={{
                          backgroundColor: active ? pal.accent : pal.tile,
                          color: active ? '#ffffff' : pal.textSec,
                        }}
                      >
                        {s}
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>

            <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
              {copy.settings.inputSection}
            </div>
            <div
              className="flex items-center justify-between gap-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <span className="text-[11px] font-medium">{copy.settings.typingMode}</span>
              <div className="flex rounded-lg p-0.5" style={{ backgroundColor: pal.tile }}>
                {(['vni', 'telex'] as const).map((m) => (
                  <button
                    key={m}
                    type="button"
                    onClick={() => props.onTypingModeChange(m)}
                    className="cursor-pointer rounded-md px-2 py-0.5 text-[9.5px] font-semibold uppercase"
                    style={{
                      backgroundColor: typingMode === m ? pal.accent : 'transparent',
                      color: typingMode === m ? '#ffffff' : pal.textSec,
                    }}
                  >
                    {m}
                  </button>
                ))}
              </div>
            </div>

            <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
              {copy.settings.themeSection}
            </div>
            <div
              className="flex items-center justify-between gap-2 rounded-[14px] p-2.5"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <span className="text-[11px] font-medium">{isVi ? 'Chủ đề giao diện' : 'Appearance'}</span>
              <div className="flex rounded-lg p-0.5" style={{ backgroundColor: pal.tile }}>
                <button
                  type="button"
                  onClick={() => props.onThemeChange(true)}
                  className="cursor-pointer rounded-md px-2 py-0.5 text-[9.5px] font-semibold"
                  style={{
                    backgroundColor: hubDark ? pal.accent : 'transparent',
                    color: hubDark ? '#ffffff' : pal.textSec,
                  }}
                >
                  {copy.settings.darkMode}
                </button>
                <button
                  type="button"
                  onClick={() => props.onThemeChange(false)}
                  className="cursor-pointer rounded-md px-2 py-0.5 text-[9.5px] font-semibold"
                  style={{
                    backgroundColor: !hubDark ? pal.accent : 'transparent',
                    color: !hubDark ? '#ffffff' : pal.textSec,
                  }}
                >
                  {copy.settings.lightMode}
                </button>
              </div>
            </div>
          </>
        )}
      </div>

      {/* Bottom Floating Pill Dock */}
      <div className="shrink-0 px-3 pt-1 pb-2">
        <div
          className="mx-auto flex items-center justify-between gap-1 rounded-full p-1"
          style={{
            backgroundColor: pal.dock,
            border: `1px solid ${pal.cardBorder}`,
            boxShadow: '0 2px 10px rgba(0,0,0,0.28)',
          }}
        >
          {(
            [
              ['devices', Smartphone, copy.tabs.devices],
              ['doctor', ShieldCheck, copy.tabs.doctor],
              ['settings', SlidersHorizontal, copy.tabs.settings],
            ] as const
          ).map(([id, Icon, label]) => {
            const active = hubTab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => props.onSetHubTab(id)}
                className="flex flex-1 cursor-pointer items-center justify-center gap-1 rounded-full py-1 text-[10px] font-semibold transition-colors"
                style={{
                  backgroundColor: active ? pal.dockPill : 'transparent',
                  color: active ? (hubDark ? '#ffffff' : pal.accent) : pal.textSec,
                }}
              >
                <Icon className="h-3 w-3" style={{ color: active ? pal.accent : pal.textSec }} />
                <span>{label}</span>
              </button>
            );
          })}
        </div>
        <div className="mt-1 flex items-center justify-center gap-1 text-[8.5px]" style={{ color: pal.textTer }}>
          <span>iDock v0.5.0</span>
          <span>·</span>
          <span>phohoccode</span>
        </div>
      </div>
    </div>
  );
}
