import React, { useRef, useState } from 'react';
import {
  Camera,
  Compass,
  Folder,
  Image,
  Lock,
  MessageCircle,
  Music,
  Settings,
  StickyNote,
  Wifi,
} from 'lucide-react';
import { CalendarApp, MessagesApp, NotesApp } from './apps/ProductivityApps';
import { CameraApp, MusicApp, PhotosApp } from './apps/MediaWebApps';
import { IosSettingsApp, SafariApp } from './apps/SystemApps';
import FilesApp from './apps/FilesApp';
import AppSwitcherOverlay from './apps/AppSwitcherOverlay';
import { PhoneBezelControls, PhoneStatusOverlays } from './PhoneBezelChrome';
import type { ActivePhoneApp, HeroSimCopy, PhoneApp, SimFolderItem, SimPlatform, TransportChannel } from './types';

interface FloatingPhoneWindowProps {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  screenshotsBase: string;
  platform: SimPlatform;
  androidScreenOff: boolean;
  channel: TransportChannel;
  connected: boolean;
  pinned: boolean;
  landscape: boolean;
  zoomLevel: 0 | 1 | 2;
  locked: boolean;
  appSwitcher: boolean;
  activeApp: PhoneApp;
  recentApps: ActivePhoneApp[];
  silent: boolean;
  pcAudioEnabled: boolean;
  pcMuted: boolean;
  pcVolume: number;
  autoMutePhone: boolean;
  typingMode: 'vni' | 'telex';
  noteText: string;
  musicPlaying: boolean;
  trackIndex: number;
  flash: boolean;
  hudToast: string | null;
  volumeHudVisible: boolean;
  phoneRingerLevel: number;
  hasInteracted: boolean;
  hudVisible: boolean;
  folderItems: SimFolderItem[];
  onToggleHud: () => void;
  onUserInteract: () => void;
  onOpenApp: (app: PhoneApp) => void;
  onCloseRecentApp: (app: ActivePhoneApp) => void;
  onClearAllApps: () => void;
  onGoHome: () => void;
  onOpenSwitcher: () => void;
  onUnlock: () => void;
  onToggleSideButton: (btn: 'silent' | 'volUp' | 'volDown' | 'power') => void;
  onClosePhone: () => void;
  onNoteChange: (text: string) => void;
  onInsertQuickNote: (phrase: string) => void;
  onPasteNote: () => void;
  onToggleMusic: () => void;
  onStepTrack: (delta: -1 | 1) => void;
  onCapturePhoto: () => void;
  onTapIconFeedback: (label: string) => void;
}

interface Ripple {
  id: number;
  x: number;
  y: number;
}

export default function FloatingPhoneWindow(props: FloatingPhoneWindowProps) {
  const {
    copy,
    locale,
    screenshotsBase,
    platform,
    androidScreenOff,
    channel,
    connected,
    pinned,
    landscape,
    zoomLevel,
    locked,
    appSwitcher,
    activeApp,
    recentApps,
    silent,
    pcAudioEnabled,
    pcMuted,
    pcVolume,
    autoMutePhone,
    typingMode,
    noteText,
    musicPlaying,
    trackIndex,
    flash,
    hudToast,
    volumeHudVisible,
    phoneRingerLevel,
    hasInteracted,
    hudVisible,
    folderItems,
  } = props;

  const isVi = locale === 'vi';
  const [ripples, setRipples] = useState<Ripple[]>([]);
  const [hovered, setHovered] = useState(false);
  const rippleId = useRef(1);

  const [dragState, setDragState] = useState<{
    active: boolean;
    origin: 'top' | 'bottom';
    startY: number;
    dy: number;
  } | null>(null);

  const scale = zoomLevel === 0 ? 0.92 : zoomLevel === 2 ? 1.04 : 1;

  const triggerRipple = (e: React.PointerEvent<HTMLDivElement>) => {
    props.onUserInteract();
    const rect = e.currentTarget.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const id = rippleId.current++;
    setRipples((prev) => [...prev.slice(-3), { id, x, y }]);
    window.setTimeout(() => {
      setRipples((prev) => prev.filter((r) => r.id !== id));
    }, 480);
  };

  const soundActive = pcAudioEnabled && !pcMuted && pcVolume > 0;
  const isAirPlay = channel === 'airplay';

  const appIcons: Array<{
    id: PhoneApp;
    name: string;
    gradient: string;
    icon: React.ComponentType<{ className?: string }>;
  }> = [
    { id: 'notes', name: copy.phoneApps.notes, gradient: 'from-amber-300 via-amber-400 to-orange-500', icon: StickyNote },
    { id: 'music', name: copy.phoneApps.music, gradient: 'from-rose-500 via-pink-500 to-fuchsia-600', icon: Music },
    { id: 'messages', name: copy.phoneApps.messages, gradient: 'from-emerald-400 to-green-600', icon: MessageCircle },
    { id: 'safari', name: copy.phoneApps.safari, gradient: 'from-sky-400 to-blue-600', icon: Compass },
    { id: 'photos', name: copy.phoneApps.photos, gradient: 'from-cyan-400 via-indigo-400 to-violet-500', icon: Image },
    { id: 'files', name: copy.phoneApps.files, gradient: 'from-sky-400 via-blue-500 to-blue-600', icon: Folder },
    { id: 'settings', name: copy.phoneApps.settings, gradient: 'from-slate-500 to-zinc-700', icon: Settings },
    { id: 'camera', name: copy.phoneApps.camera, gradient: 'from-zinc-600 to-zinc-800', icon: Camera },
  ];

  const handleTileTap = (appId: PhoneApp) => {
    if (!connected || isAirPlay) {
      props.onTapIconFeedback(isAirPlay ? copy.toasts.airplayBlocked : copy.phoneDisconnectedTitle);
      return;
    }
    props.onOpenApp(appId);
  };

  const beginAppDrag = (origin: 'top' | 'bottom', e: React.PointerEvent<HTMLDivElement>) => {
    e.stopPropagation();
    props.onUserInteract();
    e.currentTarget.setPointerCapture(e.pointerId);
    setDragState({ active: true, origin, startY: e.clientY, dy: 0 });
  };

  const moveAppDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragState?.active) return;
    const rawDy = e.clientY - dragState.startY;
    const effective =
      dragState.origin === 'top' ? Math.max(0, rawDy) : Math.max(0, Math.abs(rawDy));
    setDragState((prev) => (prev ? { ...prev, dy: effective } : null));
  };

  const endAppDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragState?.active) return;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
    const dist = dragState.dy;
    const isBottomTap = dragState.origin === 'bottom' && dist < 8;
    setDragState(null);

    if (dist > 68) {
      props.onOpenSwitcher();
    } else if (dist > 34 || isBottomTap) {
      props.onGoHome();
    }
  };

  const dragProgress = dragState ? Math.min(1, dragState.dy / 130) : 0;
  const appTransform =
    dragState && dragState.dy > 0
      ? `translate3d(0, ${
          dragState.origin === 'top' ? Math.round(dragState.dy * 0.45) : -Math.round(dragState.dy * 0.35)
        }px, 0) scale(${(1 - dragProgress * 0.34).toFixed(3)})`
      : undefined;

  return (
    <div
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="relative flex flex-col items-center transition-transform duration-300"
      style={zoomLevel !== 1 ? { transform: `scale(${scale})` } : undefined}
    >
      {/* 3D Titanium Chassis */}
      <div
        className={`titanium-bezel relative select-none transition-all duration-300 ${
          landscape ? 'w-[280px] sm:w-[336px]' : 'w-[210px]'
        }`}
        style={{
          borderRadius: landscape ? '32px' : '38px',
          padding: '7px',
          boxShadow: pinned
            ? '0 0 0 1.5px rgba(10,132,255,0.7), 0 22px 46px rgba(0,0,0,0.72)'
            : undefined,
        }}
      >
        <PhoneBezelControls
          isVi={isVi}
          connected={connected}
          hovered={hovered}
          hudVisible={hudVisible}
          landscape={landscape}
          onToggleHud={props.onToggleHud}
          onClosePhone={props.onClosePhone}
          onToggleSideButton={props.onToggleSideButton}
        />

        {/* Inner OLED Screen */}
        <div
          onPointerDown={triggerRipple}
          className="relative flex flex-col overflow-hidden bg-black text-white"
          style={{
            borderRadius: landscape ? '25px' : '31px',
            aspectRatio: landscape ? '19.3 / 9.4' : '9 / 19.3',
            background: !connected
              ? '#07090e'
              : locked
              ? 'radial-gradient(120% 90% at 25% 15%, #1e3a8a 0%, #090e1c 58%, #04060b 100%)'
              : 'radial-gradient(125% 95% at 18% 12%, #2563eb 0%, #101d3b 48%, #070b16 100%)',
          }}
        >
          {flash && <div className="pointer-events-none absolute inset-0 z-50 bg-white/85" />}

          {ripples.map((r) => (
            <span
              key={r.id}
              className="animate-touch-ripple pointer-events-none absolute z-30 h-7 w-7 rounded-full border-2 border-sky-300 bg-sky-400/30"
              style={{ left: r.x, top: r.y }}
            />
          ))}

          {!hasInteracted && connected && !locked && activeApp === 'home' && !appSwitcher && (
            <div className="pointer-events-none absolute top-[24%] left-[29%] z-30" aria-hidden="true">
              <span className="hero-click-ring absolute top-0 left-0 h-6 w-6 rounded-full border-2 border-sky-300/90 bg-sky-400/20" />
              <svg viewBox="0 0 24 24" className="hero-cursor-pointer relative h-5 w-5 drop-shadow-[0_3px_6px_rgba(0,0,0,0.85)]">
                <path
                  d="M5.5 3.2L18.2 12.6L11.7 13.6L14.5 19.6L12.1 20.7L9.3 14.7L5.5 18.4V3.2Z"
                  fill="#ffffff"
                  stroke="#090d16"
                  strokeWidth="1.6"
                  strokeLinejoin="round"
                />
              </svg>
            </div>
          )}

          <PhoneStatusOverlays
            copy={copy}
            isVi={isVi}
            platform={platform}
            androidScreenOff={androidScreenOff}
            channel={channel}
            connected={connected}
            locked={locked}
            isAirPlay={isAirPlay}
            landscape={landscape}
            silent={silent}
            musicPlaying={musicPlaying}
            soundActive={soundActive}
            hudVisible={hudVisible}
            hudToast={hudToast}
            volumeHudVisible={volumeHudVisible}
            phoneRingerLevel={phoneRingerLevel}
            onTapMusic={() => handleTileTap('music')}
          />

          {!connected ? (
            <div className="flex h-full flex-col items-center justify-center px-4 text-center">
              <div className="flex h-9 w-9 items-center justify-center rounded-2xl border border-white/10 bg-white/5 text-slate-400">
                <Wifi className="h-4.5 w-4.5" />
              </div>
              <div className="mt-2 text-xs font-semibold text-white">{copy.phoneDisconnectedTitle}</div>
              <p className="mt-1 text-[9.5px] leading-relaxed text-slate-400">{copy.phoneDisconnectedSub}</p>
            </div>
          ) : locked ? (
            <button
              type="button"
              onClick={props.onUnlock}
              className={`flex h-full w-full cursor-pointer items-center px-4 pt-8 text-center ${
                landscape ? 'flex-row justify-around pb-4' : 'flex-col justify-between pb-6'
              }`}
            >
              <div>
                <Lock className="mx-auto mb-1 h-4 w-4 text-white/80" />
                <div className="text-[10px] text-sky-200/90">{copy.phoneLockDate}</div>
                <div className={`font-semibold tracking-tight tabular-nums ${landscape ? 'text-2xl' : 'text-4xl'}`}>13:04</div>
              </div>
              <div className="space-y-1.5">
                <div className="rounded-xl border border-white/15 bg-black/35 px-3 py-1.5 text-[9.5px] text-slate-200">
                  {copy.phoneLockedTitle}
                </div>
                <div className="text-[9px] text-slate-300/80">{copy.phoneLockedSub}</div>
              </div>
            </button>
          ) : appSwitcher ? (
            <AppSwitcherOverlay
              copy={copy}
              locale={locale}
              landscape={landscape}
              recentApps={recentApps}
              noteText={noteText}
              trackIndex={trackIndex}
              musicPlaying={musicPlaying}
              soundActive={soundActive}
              screenshotsBase={screenshotsBase}
              channel={channel}
              onOpenApp={props.onOpenApp}
              onCloseApp={props.onCloseRecentApp}
              onClearAll={props.onClearAllApps}
              onGoHome={props.onGoHome}
            />
          ) : activeApp === 'home' ? (
            <div className={`flex h-full flex-col justify-between px-3 pt-8 ${landscape ? 'pb-1.5' : 'pb-2'}`}>
              {isAirPlay && (
                <div className="mb-1 rounded-lg border border-sky-400/35 bg-sky-500/20 px-2 py-0.5 text-center text-[8px] font-medium text-sky-100">
                  {copy.phoneAirplayBanner}
                </div>
              )}

              <div className={`grid ${landscape ? 'grid-cols-8 gap-1.5 pt-0.5' : 'grid-cols-4 gap-x-2 gap-y-2.5 pt-1'}`}>
                {appIcons.map((app) => {
                  const Icon = app.icon;
                  return (
                    <button
                      key={app.id}
                      type="button"
                      onClick={() => handleTileTap(app.id)}
                      className="group flex cursor-pointer flex-col items-center gap-0.5"
                    >
                      <span
                        className={`relative flex items-center justify-center rounded-[10px] bg-gradient-to-br ${app.gradient} shadow-md transition-transform group-hover:scale-105 group-active:scale-95 ${
                          landscape ? 'h-7 w-7' : 'h-9 w-9'
                        }`}
                      >
                        <Icon className={landscape ? 'h-3.5 w-3.5' : 'h-4.5 w-4.5'} />
                      </span>
                      <span className="w-full truncate text-center text-[7.5px] font-medium text-white/95">{app.name}</span>
                    </button>
                  );
                })}
              </div>

              {!landscape && (
                <div className="mt-1 rounded-xl border border-white/15 bg-black/30 p-2">
                  <div className="flex items-center justify-between text-[8.5px]">
                    <span className="font-semibold text-sky-300">
                      {isVi ? 'Chạm icon để mở app' : 'Tap any icon to open'}
                    </span>
                    <span className="font-mono text-[8px] uppercase text-emerald-300">{typingMode}</span>
                  </div>
                  <div className="mt-1 flex items-center justify-between text-[8px] text-slate-300">
                    <span>{soundActive ? (isVi ? `Loa máy: ${pcVolume}%` : `PC Audio: ${pcVolume}%`) : copy.muted}</span>
                    <span>{autoMutePhone ? (isVi ? 'Loa iPhone tắt' : 'Phone silenced') : isVi ? 'Loa iPhone bật' : 'Phone sound on'}</span>
                  </div>
                </div>
              )}

              <div className="mt-auto">
                <div className={`mx-auto flex items-center justify-around rounded-[14px] border border-white/15 bg-white/12 px-2 ${landscape ? 'max-w-[180px] py-1' : 'py-1.5'}`}>
                  <button type="button" onClick={() => handleTileTap('messages')} className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-[7px] bg-emerald-500 text-white sm:h-7 sm:w-7" aria-label={copy.phoneApps.messages}>
                    <MessageCircle className="h-3.5 w-3.5" />
                  </button>
                  <button type="button" onClick={() => handleTileTap('safari')} className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-[7px] bg-sky-500 text-white sm:h-7 sm:w-7" aria-label={copy.phoneApps.safari}>
                    <Compass className="h-3.5 w-3.5" />
                  </button>
                  <button type="button" onClick={() => handleTileTap('notes')} className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-[7px] bg-amber-400 text-white sm:h-7 sm:w-7" aria-label={copy.phoneApps.notes}>
                    <StickyNote className="h-3.5 w-3.5" />
                  </button>
                  <button type="button" onClick={() => handleTileTap('music')} className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-[7px] bg-pink-500 text-white sm:h-7 sm:w-7" aria-label={copy.phoneApps.music}>
                    <Music className="h-3.5 w-3.5" />
                  </button>
                </div>
                <button
                  type="button"
                  onClick={props.onOpenSwitcher}
                  title={isVi ? 'Xem các ứng dụng đang mở' : 'Tap for App Switcher'}
                  aria-label={copy.tiles.switcher}
                  className="mx-auto mt-0.5 flex h-5 w-24 touch-none cursor-pointer items-center justify-center"
                >
                  <span className="h-1 w-16 rounded-full bg-white/75 transition-transform hover:scale-x-125 hover:bg-white" />
                </button>
              </div>
            </div>
          ) : (
            <>
              <div
                className="pointer-events-none absolute inset-0 bg-black/35 transition-opacity"
                style={{ opacity: dragProgress > 0.05 ? 1 : 0 }}
                aria-hidden="true"
              />

              <div
                className="relative z-10 h-full w-full overflow-hidden shadow-2xl"
                style={{
                  transform: appTransform,
                  borderRadius: dragState && dragState.dy > 4 ? '24px' : undefined,
                  transition: dragState?.active ? 'none' : 'transform 280ms cubic-bezier(0.16, 1, 0.3, 1), border-radius 280ms ease',
                }}
              >
                <div
                  onPointerDown={(e) => beginAppDrag('top', e)}
                  onPointerMove={moveAppDrag}
                  onPointerUp={endAppDrag}
                  onPointerCancel={endAppDrag}
                  title={isVi ? 'Giữ chuột kéo xuống để thoát về màn hình chính' : 'Drag down to exit app'}
                  className="absolute top-0 inset-x-0 z-20 flex h-8 touch-none cursor-grab items-end justify-center pb-0.5 active:cursor-grabbing"
                >
                  <span className="h-[2.5px] w-7 rounded-full bg-white/20 transition-colors hover:bg-white/45" />
                </div>

                {activeApp === 'notes' && (
                  <NotesApp
                    copy={copy}
                    locale={locale}
                    landscape={landscape}
                    isAirPlay={isAirPlay}
                    typingMode={typingMode}
                    noteText={noteText}
                    onNoteChange={props.onNoteChange}
                    onInsertQuickNote={props.onInsertQuickNote}
                    onPasteNote={props.onPasteNote}
                  />
                )}
                {activeApp === 'music' && (
                  <MusicApp
                    locale={locale}
                    landscape={landscape}
                    trackIndex={trackIndex}
                    musicPlaying={musicPlaying}
                    soundActive={soundActive}
                    pcVolume={pcVolume}
                    onToggleMusic={props.onToggleMusic}
                    onStepTrack={props.onStepTrack}
                  />
                )}
                {activeApp === 'messages' && (
                  <MessagesApp locale={locale} landscape={landscape} isAirPlay={isAirPlay} typingMode={typingMode} />
                )}
                {activeApp === 'safari' && <SafariApp locale={locale} landscape={landscape} />}
                {activeApp === 'photos' && (
                  <PhotosApp locale={locale} landscape={landscape} screenshotsBase={screenshotsBase} />
                )}
                {activeApp === 'files' && (
                  <FilesApp
                    locale={locale}
                    folderItems={folderItems}
                    onGoHome={props.onGoHome}
                    onTapItem={props.onTapIconFeedback}
                  />
                )}
                {activeApp === 'calendar' && <CalendarApp locale={locale} landscape={landscape} />}
                {activeApp === 'settings' && (
                  <IosSettingsApp
                    locale={locale}
                    channel={channel}
                    silent={silent}
                    autoMutePhone={autoMutePhone}
                    pcAudioEnabled={pcAudioEnabled}
                    onToggleSilent={() => props.onToggleSideButton('silent')}
                  />
                )}
                {activeApp === 'camera' && (
                  <CameraApp copy={copy} locale={locale} landscape={landscape} onCapture={props.onCapturePhoto} />
                )}

                <div
                  onPointerDown={(e) => beginAppDrag('bottom', e)}
                  onPointerMove={moveAppDrag}
                  onPointerUp={endAppDrag}
                  onPointerCancel={endAppDrag}
                  title={isVi ? 'Bấm hoặc kéo thanh dưới cùng để về màn hình chính' : 'Click or drag the bottom bar to go home'}
                  className="absolute bottom-0 inset-x-0 z-30 flex h-7 touch-none cursor-grab items-end justify-center pb-1.5 active:cursor-grabbing"
                >
                  <span className="h-1 w-16 rounded-full bg-white/80 shadow-sm transition-transform hover:scale-x-110" />
                </div>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
