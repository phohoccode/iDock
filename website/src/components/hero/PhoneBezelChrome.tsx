import { Activity, BellOff, Music, Wifi, X } from 'lucide-react';
import type { HeroSimCopy, SimPlatform, TransportChannel } from './types';

interface PhoneBezelButtonsProps {
  isVi: boolean;
  connected: boolean;
  hovered: boolean;
  hudVisible: boolean;
  landscape: boolean;
  onToggleHud: () => void;
  onClosePhone: () => void;
  onToggleSideButton: (btn: 'silent' | 'volUp' | 'volDown' | 'power') => void;
}

export function PhoneBezelControls({
  isVi,
  connected,
  hovered,
  hudVisible,
  landscape,
  onToggleHud,
  onClosePhone,
  onToggleSideButton,
}: PhoneBezelButtonsProps) {
  return (
    <>
      {connected && (
        <button
          type="button"
          onClick={onToggleHud}
          title={isVi ? 'Xem hoặc ẩn thông số mẫu (Ctrl+Shift+F)' : 'Show or hide sample readings (Ctrl+Shift+F)'}
          aria-pressed={hudVisible}
          className={`absolute -top-2 -left-1.5 z-40 inline-flex h-5 cursor-pointer items-center gap-1 rounded-full border px-1.5 font-mono text-[8px] font-semibold shadow-md transition-all ${
            hudVisible
              ? 'border-emerald-400/70 bg-emerald-500/90 text-slate-950 opacity-100'
              : hovered
              ? 'border-white/25 bg-slate-900/90 text-slate-200 opacity-100'
              : 'border-white/15 bg-slate-900/75 text-slate-300 opacity-80'
          }`}
        >
          <Activity className="h-2.5 w-2.5" />
          <span>{isVi ? 'Thông số' : 'Stats'}</span>
        </button>
      )}

      <button
        type="button"
        onClick={onClosePhone}
        aria-label={isVi ? 'Đóng cửa sổ iPhone' : 'Close iPhone window'}
        className={`absolute -top-1.5 -right-1.5 z-40 flex h-5 w-5 cursor-pointer items-center justify-center rounded-full bg-[#e6403b] text-white shadow-md transition-opacity ${
          hovered ? 'opacity-100' : 'opacity-0 pointer-events-none'
        }`}
      >
        <X className="h-3 w-3" />
      </button>

      {!landscape ? (
        <>
          <button
            type="button"
            onClick={() => onToggleSideButton('silent')}
            title={isVi ? 'Nút tắt chuông' : 'Silent / Action Switch'}
            className="group absolute top-[54px] -left-[10px] flex h-6 w-4 cursor-pointer items-center justify-end pr-[6px]"
          >
            <span className="h-4 w-[3px] rounded-l bg-slate-300/80 transition-all group-hover:bg-white group-active:translate-x-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('volUp')}
            title={isVi ? 'Tăng âm lượng' : 'Volume Up'}
            className="group absolute top-[88px] -left-[10px] flex h-9 w-4 cursor-pointer items-center justify-end pr-[6px]"
          >
            <span className="h-8 w-[3px] rounded-l bg-slate-300/80 transition-all group-hover:bg-white group-active:translate-x-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('volDown')}
            title={isVi ? 'Giảm âm lượng' : 'Volume Down'}
            className="group absolute top-[130px] -left-[10px] flex h-9 w-4 cursor-pointer items-center justify-end pr-[6px]"
          >
            <span className="h-8 w-[3px] rounded-l bg-slate-300/80 transition-all group-hover:bg-white group-active:translate-x-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('power')}
            title={isVi ? 'Nút Nguồn / Khóa màn hình' : 'Power / Lock'}
            className="group absolute top-[102px] -right-[10px] flex h-12 w-4 cursor-pointer items-center justify-start pl-[6px]"
          >
            <span className="h-11 w-[3px] rounded-r bg-slate-300/80 transition-all group-hover:bg-white group-active:-translate-x-[1px]" />
          </button>
        </>
      ) : (
        <>
          <button
            type="button"
            onClick={() => onToggleSideButton('power')}
            title={isVi ? 'Nút Nguồn / Khóa màn hình' : 'Power / Lock'}
            className="group absolute -top-[10px] left-[88px] flex h-4 w-12 cursor-pointer items-end justify-center pb-[6px]"
          >
            <span className="h-[3px] w-11 rounded-t bg-slate-300/80 transition-all group-hover:bg-white group-active:translate-y-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('silent')}
            title={isVi ? 'Nút tắt chuông' : 'Silent / Action Switch'}
            className="group absolute -bottom-[10px] left-[52px] flex h-4 w-6 cursor-pointer items-start justify-center pt-[6px]"
          >
            <span className="h-[3px] w-4 rounded-b bg-slate-300/80 transition-all group-hover:bg-white group-active:-translate-y-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('volUp')}
            title={isVi ? 'Tăng âm lượng' : 'Volume Up'}
            className="group absolute -bottom-[10px] left-[82px] flex h-4 w-9 cursor-pointer items-start justify-center pt-[6px]"
          >
            <span className="h-[3px] w-8 rounded-b bg-slate-300/80 transition-all group-hover:bg-white group-active:-translate-y-[1px]" />
          </button>
          <button
            type="button"
            onClick={() => onToggleSideButton('volDown')}
            title={isVi ? 'Giảm âm lượng' : 'Volume Down'}
            className="group absolute -bottom-[10px] left-[122px] flex h-4 w-9 cursor-pointer items-start justify-center pt-[6px]"
          >
            <span className="h-[3px] w-8 rounded-b bg-slate-300/80 transition-all group-hover:bg-white group-active:-translate-y-[1px]" />
          </button>
        </>
      )}
    </>
  );
}

interface PhoneStatusOverlaysProps {
  copy: HeroSimCopy;
  isVi: boolean;
  platform: SimPlatform;
  androidScreenOff: boolean;
  channel: TransportChannel;
  connected: boolean;
  locked: boolean;
  isAirPlay: boolean;
  landscape: boolean;
  silent: boolean;
  musicPlaying: boolean;
  soundActive: boolean;
  hudVisible: boolean;
  hudToast: string | null;
  volumeHudVisible: boolean;
  phoneRingerLevel: number;
  onTapMusic: () => void;
}

export function PhoneStatusOverlays({
  copy,
  isVi,
  platform,
  androidScreenOff,
  channel,
  connected,
  locked,
  isAirPlay,
  landscape,
  silent,
  musicPlaying,
  soundActive,
  hudVisible,
  hudToast,
  volumeHudVisible,
  phoneRingerLevel,
  onTapMusic,
}: PhoneStatusOverlaysProps) {
  return (
    <>
      {volumeHudVisible && connected && (
        <div className="pointer-events-none absolute top-14 left-2 z-40 flex h-24 w-2 flex-col justify-end overflow-hidden rounded-full bg-white/25 p-[1px]">
          <div className="w-full rounded-full bg-white transition-all duration-150" style={{ height: `${phoneRingerLevel}%` }} />
        </div>
      )}

      {hudVisible && connected && (
        <div
          className="pointer-events-none absolute top-8 right-2 left-2 z-40 rounded-lg border border-emerald-400/35 bg-black/80 px-2 py-1 font-mono text-[7.5px] leading-snug text-slate-100"
          aria-hidden="true"
        >
          <div className="flex items-center justify-between font-semibold text-emerald-400">
            <span>
              {platform === 'android'
                ? channel === 'usb'
                  ? 'Android · USB · 90 FPS'
                  : 'Android · Wi-Fi · 90 FPS'
                : channel === 'airplay'
                ? 'AirPlay'
                : channel === 'usb'
                ? 'USB · 60 FPS'
                : 'Wi-Fi · 60 FPS'}
            </span>
            <span>{isVi ? 'Mẫu · 0 khung mất' : 'Sample · 0 drops'}</span>
          </div>
          <div className="mt-0.5 flex items-center justify-between text-slate-300">
            <span>{isVi ? 'Giải mã' : 'Decode'}: 8.9 ms</span>
            <span>{isVi ? 'Âm thanh' : 'Audio'}: {soundActive ? '48 kHz' : isVi ? 'Tắt' : 'Muted'}</span>
          </div>
        </div>
      )}

      {platform === 'android' && androidScreenOff && connected && !hudToast && (
        <div className="pointer-events-none absolute top-9 left-1/2 z-40 -translate-x-1/2 whitespace-nowrap rounded-full border border-emerald-400/35 bg-black/85 px-2.5 py-0.5 text-[8.5px] font-medium text-emerald-300">
          {copy.androidScreenOffBanner}
        </div>
      )}

      {hudToast && (
        <div className="pointer-events-none absolute top-9 left-1/2 z-40 -translate-x-1/2 whitespace-nowrap rounded-full border border-white/15 bg-black/85 px-2.5 py-0.5 text-[9px] font-medium text-white">
          {hudToast}
        </div>
      )}

      <div className={`pointer-events-none absolute top-0 inset-x-0 z-30 flex items-center justify-between px-4 text-[9px] font-semibold ${landscape ? 'pt-1.5' : 'pt-2.5'}`}>
        <span className="tabular-nums drop-shadow">13:04</span>
        {platform === 'android' ? (
          <span
            className="flex h-3.5 w-3.5 items-center justify-center rounded-full bg-black ring-1 ring-white/15"
            aria-hidden="true"
          >
            <span className="h-1.5 w-1.5 rounded-full bg-slate-800" />
          </span>
        ) : (
          <button
            type="button"
            disabled={!connected || locked || isAirPlay}
            aria-label={`Dynamic Island · ${copy.phoneApps.music}`}
            onClick={onTapMusic}
            className="pointer-events-auto relative flex h-[17px] min-w-[66px] items-center justify-between gap-1.5 rounded-full bg-black px-2 shadow-sm after:absolute after:inset-x-0 after:-inset-y-1.5 enabled:cursor-pointer enabled:hover:ring-1 enabled:hover:ring-white/50 focus-visible:outline-2 focus-visible:outline-white"
          >
            <span className="h-1.5 w-1.5 rounded-full bg-slate-800 ring-1 ring-white/10" />
            {connected && !locked && !isAirPlay && (
              <Music className={musicPlaying ? 'size-3 text-rose-400' : 'size-2.5 text-white/75'} />
            )}
            {connected && (
              <span className="flex items-center gap-1 font-mono text-[8px] text-slate-200">
                {silent ? <BellOff className="h-2.5 w-2.5 text-rose-400" /> : <span className="h-1.5 w-1.5 rounded-full bg-[#30d158]" />}
              </span>
            )}
          </button>
        )}
        <div className="flex items-center gap-1 font-mono text-[8px] drop-shadow">
          <Wifi className="h-2.5 w-2.5" />
          <span className="rounded bg-[#30d158] px-1 text-[7.5px] font-bold text-black">
            {platform === 'android' ? '88' : '96'}
          </span>
        </div>
      </div>
    </>
  );
}
