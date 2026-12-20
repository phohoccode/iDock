import React, { useEffect, useRef, useState } from 'react';
import {
  Calendar,
  Camera,
  Compass,
  Folder,
  Image,
  MessageCircle,
  Music,
  Settings,
  StickyNote,
  Trash2,
  X,
} from 'lucide-react';
import type { ActivePhoneApp, HeroSimCopy, TransportChannel } from '../types';
import { SIM_TRACKS } from '../webAudioSynth';

interface AppSwitcherOverlayProps {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  landscape: boolean;
  recentApps: ActivePhoneApp[];
  noteText: string;
  trackIndex: number;
  musicPlaying: boolean;
  soundActive: boolean;
  screenshotsBase: string;
  channel: TransportChannel;
  onOpenApp: (app: ActivePhoneApp) => void;
  onCloseApp: (app: ActivePhoneApp) => void;
  onClearAll: () => void;
  onGoHome: () => void;
}

const APP_STYLES: Record<
  ActivePhoneApp,
  { gradient: string; icon: React.ComponentType<{ className?: string }> }
> = {
  notes: { gradient: 'from-amber-300 via-amber-400 to-orange-500 text-white', icon: StickyNote },
  music: { gradient: 'from-rose-500 via-pink-500 to-fuchsia-600 text-white', icon: Music },
  messages: { gradient: 'from-emerald-400 to-green-600 text-white', icon: MessageCircle },
  safari: { gradient: 'from-sky-400 to-blue-600 text-white', icon: Compass },
  photos: { gradient: 'from-cyan-400 via-indigo-400 to-violet-500 text-white', icon: Image },
  files: { gradient: 'from-sky-400 via-blue-500 to-blue-600 text-white', icon: Folder },
  calendar: { gradient: 'from-slate-100 to-slate-300 text-rose-600', icon: Calendar },
  settings: { gradient: 'from-slate-500 to-zinc-700 text-white', icon: Settings },
  camera: { gradient: 'from-zinc-600 to-zinc-800 text-white', icon: Camera },
};

const PHOTO_THUMBS = [
  'control-hub-devices-360.webp',
  'iphone-pro-floating-360.webp',
  'control-hub-diagnostics-360.webp',
  'control-hub-settings-360.webp',
];

export default function AppSwitcherOverlay(props: AppSwitcherOverlayProps) {
  const {
    copy,
    locale,
    landscape,
    recentApps,
    noteText,
    trackIndex,
    musicPlaying,
    soundActive,
    screenshotsBase,
    channel,
    onOpenApp,
    onCloseApp,
    onClearAll,
    onGoHome,
  } = props;

  const isVi = locale === 'vi';
  const trackRef = useRef<HTMLDivElement | null>(null);
  const closeTimersRef = useRef<number[]>([]);

  const dragMeta = useRef<{
    appId: ActivePhoneApp | null;
    startX: number;
    startY: number;
    startScrollLeft: number;
    mode: 'undecided' | 'vertical' | 'horizontal';
    dy: number;
  } | null>(null);

  const [cardDrag, setCardDrag] = useState<{ appId: ActivePhoneApp; dy: number } | null>(null);
  const [closingIds, setClosingIds] = useState<ActivePhoneApp[]>([]);

  useEffect(() => {
    return () => {
      closeTimersRef.current.forEach((id) => window.clearTimeout(id));
    };
  }, []);

  const dismissCard = (appId: ActivePhoneApp) => {
    if (closingIds.includes(appId)) return;
    setClosingIds((prev) => [...prev, appId]);
    const tid = window.setTimeout(() => {
      setClosingIds((prev) => prev.filter((item) => item !== appId));
      setCardDrag(null);
      onCloseApp(appId);
    }, 170);
    closeTimersRef.current.push(tid);
  };

  const handlePointerDown = (appId: ActivePhoneApp | null, e: React.PointerEvent<HTMLDivElement>) => {
    e.stopPropagation();
    dragMeta.current = {
      appId,
      startX: e.clientX,
      startY: e.clientY,
      startScrollLeft: trackRef.current?.scrollLeft ?? 0,
      mode: appId ? 'undecided' : 'horizontal',
      dy: 0,
    };
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const d = dragMeta.current;
    if (!d) return;
    const dx = e.clientX - d.startX;
    const dy = e.clientY - d.startY;

    if (d.mode === 'undecided' && (Math.abs(dx) > 5 || Math.abs(dy) > 5)) {
      if (d.appId && dy < -3 && Math.abs(dy) >= Math.abs(dx) * 0.85) {
        d.mode = 'vertical';
        e.currentTarget.setPointerCapture(e.pointerId);
      } else {
        d.mode = 'horizontal';
        e.currentTarget.setPointerCapture(e.pointerId);
      }
    }

    if (d.mode === 'vertical' && d.appId) {
      const clampedDy = Math.min(18, Math.max(-150, dy));
      d.dy = clampedDy;
      setCardDrag({ appId: d.appId, dy: clampedDy });
    } else if (d.mode === 'horizontal' && trackRef.current) {
      trackRef.current.scrollLeft = d.startScrollLeft - dx;
    }
  };

  const handlePointerUp = (appId: ActivePhoneApp | null, e: React.PointerEvent<HTMLDivElement>) => {
    const d = dragMeta.current;
    dragMeta.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
    if (!d) return;

    if (d.mode === 'undecided' && appId) {
      setCardDrag(null);
      onOpenApp(appId);
      return;
    }

    if (d.mode === 'vertical' && appId) {
      if (d.dy <= -40) {
        dismissCard(appId);
      } else {
        setCardDrag(null);
      }
    }
  };

  const activeTrack = SIM_TRACKS[((trackIndex % SIM_TRACKS.length) + SIM_TRACKS.length) % SIM_TRACKS.length];

  const renderAppPreview = (appId: ActivePhoneApp) => {
    if (appId === 'notes') {
      return (
        <div className="flex h-full flex-col bg-[#14171f] p-2.5 text-left">
          <div className="flex items-center justify-between border-b border-white/10 pb-1">
            <span className="text-[8px] font-bold text-amber-400">{copy.phoneApps.notes}</span>
            <span className="rounded bg-amber-400/20 px-1 text-[6.5px] font-mono text-amber-300">VNI</span>
          </div>
          <p className="mt-1.5 line-clamp-6 text-[8px] leading-relaxed text-slate-200">
            {noteText || copy.notesInitial}
          </p>
        </div>
      );
    }

    if (appId === 'music') {
      return (
        <div
          className="flex h-full flex-col justify-between p-2.5 text-left"
          style={{
            background:
              'radial-gradient(110% 90% at 20% 10%, rgba(225,29,72,0.45) 0%, #160c18 65%, #090b12 100%)',
          }}
        >
          <div className="flex items-center gap-2">
            <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-rose-500 to-indigo-600 shadow">
              <Music className="h-3.5 w-3.5 text-white" />
            </div>
            <div className="min-w-0">
              <div className="truncate text-[8.5px] font-semibold text-white">{activeTrack.title}</div>
              <div className="truncate text-[7px] text-rose-200/80">{activeTrack.artist}</div>
            </div>
          </div>
          <div className="flex items-end gap-[2px] h-5">
            {[45, 85, 60, 95, 55, 78, 40].map((pct, i) => (
              <span
                key={i}
                className={`w-1 rounded-full ${musicPlaying && soundActive ? 'bg-emerald-400' : 'bg-white/30'}`}
                style={{ height: `${musicPlaying && soundActive ? pct : 25}%` }}
              />
            ))}
          </div>
          <div className="text-[7px] font-mono text-emerald-300">
            {musicPlaying && soundActive ? (isVi ? 'Đang phát' : 'Playing') : isVi ? 'Đang tạm dừng' : 'Paused'}
          </div>
        </div>
      );
    }

    if (appId === 'messages') {
      return (
        <div className="flex h-full flex-col justify-between bg-[#0b1019] p-2.5 text-left">
          <div className="flex items-center gap-1.5 border-b border-white/10 pb-1">
            <span className="flex h-4 w-4 items-center justify-center rounded-full bg-emerald-500 text-[7px] font-bold text-white">
              MA
            </span>
            <span className="text-[8px] font-semibold text-white">Minh Anh</span>
          </div>
          <div className="space-y-1 my-auto">
            <div className="ml-auto w-[80%] rounded-lg rounded-br-none bg-sky-500 px-1.5 py-1 text-[7px] text-white">
              {isVi ? 'Gõ tiếng Việt từ máy tính!' : 'Typing from my computer!'}
            </div>
            <div className="w-[75%] rounded-lg rounded-bl-none bg-white/12 px-1.5 py-1 text-[7px] text-slate-200">
              {isVi ? 'Nhìn mượt như cầm máy!' : 'Looks super smooth!'}
            </div>
          </div>
          <div className="rounded-full border border-white/10 bg-white/5 px-2 py-0.5 text-[6.5px] text-slate-400">
            iMessage · VNI
          </div>
        </div>
      );
    }

    if (appId === 'safari') {
      return (
        <div className="flex h-full flex-col justify-between bg-[#0b1220] p-2.5 text-left">
          <div className="rounded-lg bg-gradient-to-br from-sky-500/30 to-indigo-600/30 p-2 border border-sky-400/25">
            <div className="text-[8px] font-bold text-sky-200">iDock</div>
            <div className="mt-0.5 text-[6.5px] text-slate-300">{isVi ? 'Dùng cáp hoặc Wi-Fi' : 'Use USB or Wi-Fi'}</div>
          </div>
          <div className="space-y-1">
            <div className="h-1.5 w-4/5 rounded bg-white/15" />
            <div className="h-1.5 w-3/5 rounded bg-white/10" />
          </div>
          <div className="rounded-full bg-white/12 px-2 py-0.5 text-center font-mono text-[6.5px] text-slate-200">
            idock.phohoccode.dev
          </div>
        </div>
      );
    }

    if (appId === 'photos') {
      return (
        <div className="flex h-full flex-col bg-[#0b0e14] p-2 text-left">
          <div className="mb-1 text-[7.5px] font-semibold text-white">
            {isVi ? 'Thư viện ảnh' : 'Photos'}
          </div>
          <div className="grid flex-1 grid-cols-2 gap-1 overflow-hidden rounded-lg">
            {PHOTO_THUMBS.map((name) => (
              <img
                key={name}
                src={`${screenshotsBase}${locale === 'en' && name.startsWith('control-hub-') ? 'en/' : ''}${name}`}
                alt={name}
                className="h-full w-full object-cover rounded-[3px]"
                loading="lazy"
              />
            ))}
          </div>
        </div>
      );
    }

    if (appId === 'files') {
      return (
        <div className="flex h-full flex-col gap-1.5 bg-[#0d1018] p-2.5 text-left">
          <div className="flex items-center justify-between border-b border-white/10 pb-1">
            <span className="text-[8px] font-bold text-sky-400">{copy.phoneApps.files}</span>
            <span className="font-mono text-[6.5px] text-emerald-400">iDock</span>
          </div>
          <div className="space-y-1 text-[7px] text-slate-200">
            <div className="truncate">📁 CongViec</div>
            <div className="truncate">📄 BaoCao_Q4_2026.pdf</div>
            <div className="truncate">📄 Slide_GioiThieu.pptx</div>
          </div>
        </div>
      );
    }

    if (appId === 'calendar') {
      return (
        <div className="flex h-full flex-col justify-between bg-[#11141d] p-2.5 text-left">
          <div className="text-[7.5px] font-semibold text-rose-400">
            {isVi ? 'Tháng 12, 2026' : 'December 2026'}
          </div>
          <div className="my-auto flex items-center gap-2">
            <span className="flex h-7 w-7 items-center justify-center rounded-lg bg-rose-500 text-xs font-bold text-white">
              11
            </span>
            <div className="text-[7px] text-slate-200 leading-tight">
              <div className="font-semibold">iDock</div>
              <div className="text-slate-400">{isVi ? 'Bản mới nhất' : 'Latest Release'}</div>
            </div>
          </div>
          <div className="h-1.5 w-full rounded bg-white/10" />
        </div>
      );
    }

    if (appId === 'settings') {
      return (
        <div className="flex h-full flex-col gap-1.5 bg-[#0e1118] p-2.5 text-left">
          <div className="text-[8px] font-bold text-white">{copy.phoneApps.settings}</div>
          <div className="space-y-1 rounded-lg bg-white/6 p-1.5 text-[7px] text-slate-200">
            <div className="flex justify-between">
              <span>{channel === 'usb' ? 'USB' : 'Wi-Fi'}</span>
              <span className="text-emerald-400">{isVi ? 'Bật' : 'On'}</span>
            </div>
            <div className="flex justify-between border-t border-white/10 pt-1">
              <span>{copy.devModeTitle}</span>
              <span className="text-emerald-400">{isVi ? 'Bật' : 'On'}</span>
            </div>
          </div>
        </div>
      );
    }

    return (
      <div className="relative flex h-full flex-col items-center justify-between bg-zinc-950 p-2.5">
        <span className="rounded bg-amber-400/20 px-1.5 py-0.5 font-mono text-[7px] text-amber-300">1x</span>
        <div className="h-8 w-8 rounded-lg border border-amber-300/40" />
        <span className="h-5 w-5 rounded-full border-2 border-white bg-white/80" />
      </div>
    );
  };

  return (
    <div
      className={`relative flex h-full w-full flex-col justify-between bg-slate-950/65 ${
        landscape ? 'pt-5 pb-1' : 'pt-8 pb-2'
      }`}
    >
      {/* Top Hint (plus compact Clear All button in Landscape so nothing crowds bottom) */}
      <div className="flex items-center justify-center gap-2 px-3 text-center">
        <div className="text-[8px] font-medium text-slate-300/85">
          {recentApps.length > 0
            ? isVi
              ? 'Vuốt thẻ lên hoặc bấm ✕ để đóng'
              : 'Swipe up or tap ✕ to close'
            : isVi
            ? 'Không có ứng dụng mở gần đây'
            : 'No Recent Apps'}
        </div>
        {landscape && recentApps.length > 0 && (
          <button
            type="button"
            onClick={onClearAll}
            className="inline-flex cursor-pointer items-center gap-1 rounded-full border border-white/15 bg-white/10 px-2 py-[1px] text-[7.5px] font-medium text-white/90 transition-colors hover:border-rose-400/50 hover:bg-rose-500/80"
          >
            <Trash2 className="h-2.5 w-2.5" />
            <span>{isVi ? 'Xóa hết' : 'Clear'}</span>
          </button>
        )}
      </div>

      {/* Horizontal Card Deck */}
      {recentApps.length > 0 ? (
        <div
          ref={trackRef}
          onPointerDown={(e) => {
            if (e.target === e.currentTarget) handlePointerDown(null, e);
          }}
          onPointerMove={handlePointerMove}
          onPointerUp={(e) => handlePointerUp(null, e)}
          onPointerCancel={(e) => handlePointerUp(null, e)}
          className={`thin-scrollbar overscroll-contain my-auto flex w-full snap-x snap-mandatory items-center overflow-x-auto overflow-y-hidden ${
            landscape || recentApps.length > 1 ? 'gap-2.5 px-6' : 'justify-center px-6'
          }`}
        >
          {recentApps.map((appId) => {
            const styleMeta = APP_STYLES[appId];
            const Icon = styleMeta.icon;
            const isDraggingThis = cardDrag?.appId === appId;
            const isClosingThis = closingIds.includes(appId);
            const dy = isDraggingThis ? cardDrag.dy : 0;
            const dragAmt = Math.min(1, Math.max(0, -dy / 110));
            const willDismiss = dy <= -40;

            return (
              <div
                key={appId}
                className="flex shrink-0 snap-center flex-col items-stretch"
                style={{
                  transform: isClosingThis
                    ? 'translate3d(0, -140px, 0) scale(0.78)'
                    : isDraggingThis
                    ? `translate3d(0, ${dy}px, 0) scale(${(1 - dragAmt * 0.12).toFixed(3)})`
                    : undefined,
                  opacity: isClosingThis ? 0 : isDraggingThis ? Math.max(0.22, 1 - dragAmt * 0.72) : 1,
                  transition: isDraggingThis
                    ? 'none'
                    : 'transform 180ms cubic-bezier(0.16, 1, 0.3, 1), opacity 180ms ease',
                }}
              >
                {/* Card Header: App Icon + Title + Close Button */}
                <div className="mb-1 flex items-center justify-between gap-1.5 px-0.5">
                  <button
                    type="button"
                    onClick={() => onOpenApp(appId)}
                    className="flex min-w-0 cursor-pointer items-center gap-1"
                  >
                    <span
                      className={`flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-[4px] bg-gradient-to-br ${styleMeta.gradient}`}
                    >
                      <Icon className="h-2.5 w-2.5" />
                    </span>
                    <span className="truncate text-[8.5px] font-semibold text-white">
                      {copy.phoneApps[appId]}
                    </span>
                  </button>

                  <button
                    type="button"
                    onPointerDown={(e) => e.stopPropagation()}
                    onClick={(e) => {
                      e.stopPropagation();
                      dismissCard(appId);
                    }}
                    aria-label={isVi ? `Đóng ${copy.phoneApps[appId]}` : `Close ${copy.phoneApps[appId]}`}
                    title={isVi ? `Đóng ${copy.phoneApps[appId]}` : `Close ${copy.phoneApps[appId]}`}
                    className="flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded-full bg-white/15 text-slate-200 transition-colors hover:bg-rose-500 hover:text-white"
                  >
                    <X className="h-2.5 w-2.5" />
                  </button>
                </div>

                {/* Live Miniature Card Preview */}
                <div
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      onOpenApp(appId);
                    }
                  }}
                  onPointerDown={(e) => handlePointerDown(appId, e)}
                  onPointerMove={handlePointerMove}
                  onPointerUp={(e) => handlePointerUp(appId, e)}
                  onPointerCancel={(e) => handlePointerUp(appId, e)}
                  style={{ touchAction: 'none' }}
                  className={`relative cursor-grab overflow-hidden border shadow-[0_14px_30px_rgba(0,0,0,0.6)] active:cursor-grabbing ${
                    willDismiss ? 'border-rose-400/80 ring-1 ring-rose-400/60' : 'border-white/20 hover:border-white/35'
                  } ${landscape ? 'h-[62px] sm:h-[74px] w-[132px] sm:w-[152px] rounded-[13px]' : 'h-[234px] w-[124px] rounded-[20px]'}`}
                >
                  {renderAppPreview(appId)}

                  {willDismiss && (
                    <div className="pointer-events-none absolute inset-x-0 bottom-1.5 flex justify-center">
                      <span className="rounded-full bg-rose-500/90 px-2 py-0.5 text-[7.5px] font-semibold text-white shadow">
                        {isVi ? 'Thả để đóng' : 'Release to close'}
                      </span>
                    </div>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      ) : (
        <button
          type="button"
          onClick={onGoHome}
          className="my-auto flex flex-1 cursor-pointer items-center justify-center px-4 text-center text-[9.5px] text-slate-300/80"
        >
          {isVi ? 'Chạm để về Màn hình chính' : 'Tap to return Home'}
        </button>
      )}

      {/* Bottom Clear All (Portrait) + Home Indicator */}
      <div className="flex flex-col items-center gap-1.5 px-3">
        {!landscape && recentApps.length > 0 && (
          <button
            type="button"
            onClick={onClearAll}
            className="inline-flex cursor-pointer items-center gap-1 rounded-full border border-white/15 bg-white/10 px-2.5 py-0.5 text-[8px] font-medium text-white/90 transition-colors hover:border-rose-400/50 hover:bg-rose-500/80"
          >
            <Trash2 className="h-2.5 w-2.5" />
            <span>{isVi ? 'Xóa tất cả' : 'Clear all'}</span>
          </button>
        )}

        <button
          type="button"
          onClick={onGoHome}
          className="mx-auto h-1 w-16 cursor-pointer rounded-full bg-white/80 transition-transform hover:scale-x-110"
          aria-label="Home"
        />
      </div>
    </div>
  );
}
