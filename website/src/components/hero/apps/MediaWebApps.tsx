import { useState } from 'react';
import { Camera, Music, Pause, Play, SkipBack, SkipForward, Volume2, VolumeX, X } from 'lucide-react';
import { SIM_TRACKS } from '../webAudioSynth';
import type { HeroSimCopy } from '../types';

export function MusicApp({
  locale,
  landscape,
  trackIndex,
  musicPlaying,
  soundActive,
  pcVolume,
  onToggleMusic,
  onStepTrack,
}: {
  locale: 'en' | 'vi';
  landscape: boolean;
  trackIndex: number;
  musicPlaying: boolean;
  soundActive: boolean;
  pcVolume: number;
  onToggleMusic: () => void;
  onStepTrack: (delta: -1 | 1) => void;
}) {
  const isVi = locale === 'vi';
  const track = SIM_TRACKS[trackIndex % SIM_TRACKS.length];

  return (
    <div className="flex h-full w-full flex-col justify-between bg-gradient-to-b from-rose-950/90 via-[#120b16] to-black px-3.5 pt-8 pb-6 text-white">
      <div className="flex shrink-0 items-center justify-between">
        <span className="text-[10px] font-semibold text-rose-300">Apple Music</span>
        <span className="inline-flex items-center gap-1 rounded-full bg-white/8 px-2 py-0.5 font-mono text-[8.5px] text-emerald-300">
          {soundActive ? <Volume2 className="h-2.5 w-2.5" /> : <VolumeX className="h-2.5 w-2.5 text-zinc-400" />}
          {soundActive ? `${pcVolume}%` : '0%'}
        </span>
      </div>

      <div className={`my-auto flex items-center ${landscape ? 'flex-row justify-around gap-4 text-left' : 'flex-col text-center'}`}>
        <div className={`flex items-center gap-3 ${landscape ? 'flex-row' : 'flex-col'}`}>
          <div
            className={`flex shrink-0 items-center justify-center rounded-2xl bg-gradient-to-br ${track.gradient} shadow-2xl transition-all duration-300 ${
              landscape ? 'h-16 w-16' : 'h-24 w-24'
            }`}
          >
            <Music className={landscape ? 'h-7 w-7 text-white' : 'h-10 w-10 text-white'} />
          </div>
          <div>
            <div className="text-[12px] font-semibold leading-tight">{track.title}</div>
            <div className="mt-0.5 text-[9px] text-zinc-300">{track.artist}</div>
          </div>
        </div>

        <div className="flex flex-col items-center">
          {/* Live Audio Equalizer responding to Control Hub slider */}
          <div className={`flex h-7 w-36 items-end justify-between gap-1 ${landscape ? 'mt-0' : 'mt-4'}`}>
            {[45, 82, 65, 95, 55, 88, 70, 90, 50, 75, 62, 84].map((h, idx) => (
              <span
                key={idx}
                className="w-1.5 rounded-full transition-all duration-150"
                style={{
                  height: musicPlaying && soundActive ? `${Math.max(16, Math.round((h * pcVolume) / 100))}%` : '14%',
                  backgroundColor: soundActive ? '#30d158' : 'rgba(255,255,255,0.2)',
                }}
              />
            ))}
          </div>

          <div className="mt-3 flex items-center gap-4">
            <button
              type="button"
              onClick={() => onStepTrack(-1)}
              className="cursor-pointer text-zinc-300 transition-colors hover:text-white"
              aria-label="Previous track"
            >
              <SkipBack className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={onToggleMusic}
              className="flex h-9 w-9 cursor-pointer items-center justify-center rounded-full bg-white text-black shadow-lg transition-transform active:scale-95"
              aria-label={musicPlaying ? 'Pause' : 'Play'}
            >
              {musicPlaying ? <Pause className="h-4 w-4" /> : <Play className="h-4 w-4 translate-x-[1px]" />}
            </button>
            <button
              type="button"
              onClick={() => onStepTrack(1)}
              className="cursor-pointer text-zinc-300 transition-colors hover:text-white"
              aria-label="Next track"
            >
              <SkipForward className="h-4 w-4" />
            </button>
          </div>
        </div>
      </div>

      <div className="text-center text-[8px] text-zinc-400">
        {musicPlaying && soundActive
          ? isVi
            ? 'Đang phát thử ra loa máy tính'
            : 'Playing preview on PC speakers'
          : isVi
          ? 'Bấm Phát hoặc kéo âm lượng bên trái'
          : 'Tap Play or adjust Volume on the left'}
      </div>
    </div>
  );
}

export function PhotosApp({
  locale,
  landscape,
  screenshotsBase = '/screenshots/',
}: {
  locale: 'en' | 'vi';
  landscape: boolean;
  screenshotsBase?: string;
}) {
  const isVi = locale === 'vi';
  const [selected, setSelected] = useState<number | null>(null);
  const items = [
    { src: `${screenshotsBase}${isVi ? '' : 'en/'}control-hub-devices-360.webp`, label: isVi ? 'Bảng điều khiển' : 'Control Panel' },
    { src: `${screenshotsBase}iphone-pro-floating-360.webp`, label: 'iPhone Pro' },
    { src: `${screenshotsBase}${isVi ? '' : 'en/'}control-hub-diagnostics-360.webp`, label: isVi ? 'Kiểm tra lỗi' : 'Connection checks' },
    { src: `${screenshotsBase}${isVi ? '' : 'en/'}control-hub-settings-360.webp`, label: isVi ? 'Cài đặt' : 'Settings' },
  ];

  return (
    <div className="relative flex h-full w-full flex-col bg-black pt-8 pb-5 px-2.5 text-white">
      <div className="flex shrink-0 items-center justify-between border-b border-white/10 pb-1.5 px-0.5">
        <span className="text-[11px] font-semibold">{isVi ? 'Thư viện ảnh' : 'Photos'}</span>
        <span className="text-[8.5px] text-zinc-400">4 {isVi ? 'mục' : 'items'}</span>
      </div>

      <div className={`thin-scrollbar surface-scroll-dark min-h-0 flex-1 overflow-y-auto pt-2 grid gap-1.5 ${landscape ? 'grid-cols-4' : 'grid-cols-2'}`}>
        {items.map((item, idx) => (
          <button
            key={item.label}
            type="button"
            onClick={() => setSelected(idx)}
            className="group relative flex flex-col overflow-hidden rounded-lg border border-white/10 bg-zinc-900 text-left cursor-pointer"
          >
            <img src={item.src} alt={item.label} className="h-24 w-full object-cover object-top transition-transform group-hover:scale-105" />
            <span className="truncate bg-black/75 px-1.5 py-0.5 text-[8px] text-zinc-200">{item.label}</span>
          </button>
        ))}
      </div>

      {selected !== null && (
        <div className="absolute inset-0 z-30 flex flex-col items-center justify-center bg-black/95 p-4 pt-9">
          <button
            type="button"
            onClick={() => setSelected(null)}
            className="absolute top-8 right-3 flex h-6 w-6 cursor-pointer items-center justify-center rounded-full bg-white/15 text-white"
            aria-label="Close preview"
          >
            <X className="h-3.5 w-3.5" />
          </button>
          <img
            src={items[selected].src}
            alt={items[selected].label}
            className="max-h-[75%] w-auto rounded-lg object-contain shadow-xl"
          />
          <span className="mt-2 text-[9px] text-zinc-300">{items[selected].label}</span>
        </div>
      )}
    </div>
  );
}

export function CameraApp({
  copy,
  locale,
  landscape,
  onCapture,
}: {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  landscape: boolean;
  onCapture: () => void;
}) {
  const isVi = locale === 'vi';
  const [zoom, setZoom] = useState<'1x' | '2x'>('1x');

  return (
    <div className="flex h-full w-full flex-col justify-between bg-black pt-8 pb-5 text-white">
      <div className="flex shrink-0 items-center justify-between px-3 text-[8.5px] font-mono text-amber-400">
        <span>HDR · 4K 60</span>
        <span className="text-zinc-400">{zoom}</span>
      </div>

      {/* Simulated Live Viewfinder */}
      <div className="relative mx-2 my-1.5 min-h-0 flex-1 overflow-hidden rounded-xl border border-white/15 bg-gradient-to-tr from-sky-950 via-indigo-900 to-amber-900/50">
        <div
          className="flex h-full w-full flex-col items-center justify-center transition-transform duration-300"
          style={{ transform: zoom === '2x' ? 'scale(1.22)' : 'scale(1)' }}
        >
          <div className="h-12 w-12 rounded-full border border-amber-300/60 bg-amber-400/15" />
          <span className="mt-1.5 font-mono text-[8.5px] text-amber-200/90">
            {isVi ? 'Chạm nút chụp để lưu PNG' : 'Tap shutter to capture'}
          </span>
        </div>
        <button
          type="button"
          onClick={() => setZoom((z) => (z === '1x' ? '2x' : '1x'))}
          className="absolute bottom-2 left-1/2 -translate-x-1/2 cursor-pointer rounded-full bg-black/65 px-2 py-0.5 font-mono text-[8.5px] font-semibold text-amber-300"
        >
          {zoom}
        </button>
      </div>

      {/* Shutter Controls */}
      <div className={`flex shrink-0 items-center justify-center gap-4 px-3 ${landscape ? 'py-0' : 'py-1'}`}>
        <span className="text-[8px] font-semibold tracking-wider text-amber-400 uppercase">{copy.phoneApps.camera}</span>
        <button
          type="button"
          onClick={onCapture}
          className="flex h-10 w-10 cursor-pointer items-center justify-center rounded-full border-2 border-white p-0.5 transition-transform active:scale-90"
          aria-label="Capture photo"
        >
          <span className="flex h-full w-full items-center justify-center rounded-full bg-white text-black">
            <Camera className="h-4 w-4" />
          </span>
        </button>
        <span className="text-[8px] text-zinc-400">PORTRAIT</span>
      </div>
    </div>
  );
}
