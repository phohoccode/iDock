import {
  Airplay,
  AppWindow,
  Camera,
  Home,
  Layers,
  Lock,
  Pin,
  Power,
  RotateCw,
  Usb,
  Volume2,
  VolumeX,
  Wifi,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import { UiButton, UiSlider, UiSwitch } from '@/components/ui';
import type { HubPalette } from './ControlHubFilesTab';
import type { HeroSimCopy, SimPlatform, TransportChannel } from './types';

interface ControlHubDevicesTabProps {
  copy: HeroSimCopy;
  pal: HubPalette;
  hubDark: boolean;
  hubTone: 'dark' | 'light';
  platform: SimPlatform;
  androidScreenOff: boolean;
  channel: TransportChannel;
  connected: boolean;
  pinned: boolean;
  landscape: boolean;
  zoomLevel: 0 | 1 | 2;
  pcAudioEnabled: boolean;
  pcMuted: boolean;
  effectiveVol: number;
  onToggleConnect: () => void;
  onSwitchPlatform: (platform: SimPlatform) => void;
  onFocusWindow: () => void;
  onToggleAndroidScreenOff: () => void;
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
  onSwitchTransport: () => void;
  onToggleAirPlay: () => void;
}

export default function ControlHubDevicesTab(props: ControlHubDevicesTabProps) {
  const {
    copy,
    pal,
    hubDark,
    hubTone,
    platform,
    androidScreenOff,
    channel,
    connected,
    pinned,
    landscape,
    zoomLevel,
    pcAudioEnabled,
    pcMuted,
    effectiveVol,
  } = props;

  const isAndroid = platform === 'android';

  const tiles = [
    { id: 'home', label: copy.tiles.home, icon: Home, active: false, onClick: props.onHome },
    { id: 'switcher', label: copy.tiles.switcher, icon: Layers, active: false, onClick: props.onSwitcher },
    isAndroid
      ? {
          id: 'screenOff',
          label: androidScreenOff ? copy.tiles.screenOn : copy.tiles.screenOff,
          icon: Power,
          active: androidScreenOff,
          onClick: props.onToggleAndroidScreenOff,
        }
      : { id: 'lock', label: copy.tiles.lock, icon: Lock, active: false, onClick: props.onToggleLock },
    { id: 'shot', label: copy.tiles.screenshot, icon: Camera, active: false, onClick: props.onScreenshot },
    { id: 'pin', label: copy.tiles.pin, icon: Pin, active: pinned, onClick: props.onTogglePin },
    { id: 'zout', label: copy.tiles.zoomOut, icon: ZoomOut, active: zoomLevel === 0, onClick: props.onZoomOut },
    { id: 'zin', label: copy.tiles.zoomIn, icon: ZoomIn, active: zoomLevel === 2, onClick: props.onZoomIn },
    { id: 'rot', label: copy.tiles.rotate, icon: RotateCw, active: landscape, onClick: props.onRotate },
  ];

  return (
    <>
      {/* Multi-Platform Device Cards (iPhone + Android with live switching) */}
      <div className="space-y-1.5">
        {(
          [
            {
              id: 'ios' as const,
              name: copy.deviceName,
              subtitle: copy.deviceSubtitle,
              battery: 96,
              badge: 'iOS',
              badgeColor: pal.accent,
              glyph: 'from-sky-400 to-blue-600',
            },
            {
              id: 'android' as const,
              name: copy.androidDeviceName,
              subtitle: copy.androidDeviceSubtitle,
              battery: 88,
              badge: 'Android',
              badgeColor: pal.green,
              glyph: 'from-emerald-400 to-teal-600',
            },
          ] as const
        ).map((dev) => {
          const isActive = platform === dev.id;
          const isLive = isActive && connected;
          return (
            <div
              key={dev.id}
              className="flex items-center justify-between gap-2 rounded-[14px] p-2"
              style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
            >
              <div className="flex min-w-0 items-center gap-2">
                <div
                  className={`flex h-8 w-4.5 shrink-0 flex-col items-center justify-between rounded-[5px] border border-slate-400/60 bg-gradient-to-b ${dev.glyph} p-0.5 shadow-inner`}
                >
                  <span
                    className={
                      dev.id === 'ios'
                        ? 'h-[2px] w-2 rounded-full bg-black/90'
                        : 'h-[2.5px] w-[2.5px] rounded-full bg-black/85'
                    }
                  />
                  <span className="h-[1.5px] w-2 rounded-full bg-white/80" />
                </div>
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="truncate text-[11px] font-semibold">{dev.name}</span>
                    <span className="text-[9.5px] font-semibold tabular-nums" style={{ color: pal.textSec }}>
                      {dev.battery}%
                    </span>
                  </div>
                  <div className="mt-0.5 flex flex-wrap items-center gap-1">
                    <span
                      className="rounded px-1 py-0.2 text-[8.5px] font-semibold"
                      style={{ backgroundColor: `${dev.badgeColor}20`, color: dev.badgeColor }}
                    >
                      {dev.badge}
                    </span>
                    {isLive && (
                      <span
                        className="inline-flex items-center gap-0.5 rounded px-1 py-0.2 text-[8.5px] font-semibold"
                        style={{ backgroundColor: `${pal.green}22`, color: pal.green }}
                      >
                        <span className="h-1 w-1 rounded-full" style={{ backgroundColor: pal.green }} />
                        {copy.liveBadge}
                      </span>
                    )}
                  </div>
                </div>
              </div>

              {isLive ? (
                <div className="flex shrink-0 items-center gap-1">
                  <UiButton
                    key={`show-${dev.id}-${hubTone}`}
                    variant="solid"
                    size="sm"
                    onClick={props.onFocusWindow}
                    className="h-6 rounded-full px-2 text-[9px] font-semibold [&_svg]:size-2.5"
                    style={{
                      backgroundColor: `${pal.accent}1f`,
                      color: pal.accent,
                    }}
                  >
                    <AppWindow className="h-2.5 w-2.5" />
                    <span className="hidden min-[330px]:inline">{copy.showWindow}</span>
                  </UiButton>
                  <UiButton
                    key={`stop-${dev.id}-${hubTone}`}
                    variant="solid"
                    size="sm"
                    onClick={props.onToggleConnect}
                    className="h-6 rounded-full px-2 text-[9px] font-semibold"
                    style={{
                      backgroundColor: hubDark ? 'rgba(255, 69, 58, 0.24)' : 'rgba(220, 46, 38, 0.14)',
                      color: hubDark ? '#ff8b84' : pal.red,
                    }}
                  >
                    {copy.disconnect}
                  </UiButton>
                </div>
              ) : (
                <UiButton
                  key={`switch-${dev.id}-${hubTone}`}
                  variant="solid"
                  size="sm"
                  onClick={() => (isActive ? props.onToggleConnect() : props.onSwitchPlatform(dev.id))}
                  className="h-6 shrink-0 rounded-full px-2.5 text-[9.5px] font-semibold"
                  style={
                    !connected && isActive
                      ? { backgroundColor: pal.accent, color: '#ffffff' }
                      : {
                          backgroundColor: pal.tile,
                          color: pal.text,
                          border: `1px solid ${pal.cardBorder}`,
                        }
                  }
                >
                  {!connected && isActive ? copy.connect : copy.switchDevice}
                </UiButton>
              )}
            </div>
          );
        })}
      </div>

      {/* Quick Controls — Cardless Floating Tiles */}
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
                className="!h-11 w-full rounded-[12px] border !px-0 !text-[8.8px] font-medium"
                style={{
                  backgroundColor: tile.active ? `${pal.accent}24` : pal.card,
                  borderColor: tile.active ? `${pal.accent}66` : pal.cardBorder,
                  color: tile.active ? pal.accent : pal.text,
                }}
              >
                <span className="flex w-full flex-col items-center justify-center gap-0.5">
                  <Icon className="h-3.5 w-3.5" />
                  <span className="max-w-full truncate px-0.5">{tile.label}</span>
                </span>
              </UiButton>
            );
          })}
        </div>
      </div>

      {/* Audio Card */}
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
            <span>{isAndroid ? copy.androidAudioLabel : copy.audioLabel}</span>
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

      {/* Compact Transport Bar */}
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
  );
}
