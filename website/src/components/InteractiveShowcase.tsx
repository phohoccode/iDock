import React, { useState, useRef, useEffect } from 'react';
import {
  Wifi,
  Usb,
  Cast,
  RotateCw,
  Home,
  Lock,
  Camera,
  Volume2,
  VolumeX,
  RefreshCw,
  BellOff,
  Bell,
  ChevronDown,
} from 'lucide-react';
import type { Dictionary } from '@/i18n/types';

type TransportMode = 'usb' | 'wifi' | 'airplay';
type ChapterId = 0 | 1 | 2 | 3;

interface Ripple {
  id: number;
  x: number;
  y: number;
}

interface Props {
  dict: Dictionary['showcase'];
  locale: 'en' | 'vi';
}

export default function InteractiveShowcase({ dict, locale }: Props) {
  const isVi = locale === 'vi';
  const [activeChapter, setActiveChapter] = useState<ChapterId>(0);
  const [mode, setMode] = useState<TransportMode>('usb');
  const [hotSwapping, setHotSwapping] = useState(false);
  const [landscape, setLandscape] = useState(false);
  const [locked, setLocked] = useState(false);
  const [silent, setSilent] = useState(false);
  const [activeScreen, setActiveScreen] = useState<0 | 1 | 2>(0);
  const [audioEnabled, setAudioEnabled] = useState(true);
  const [muted, setMuted] = useState(false);
  const [volume, setVolume] = useState(78);
  const [flash, setFlash] = useState(false);
  const [hudToast, setHudToast] = useState<string | null>(null);
  const [ripples, setRipples] = useState<Ripple[]>([]);
  const [eventLog, setEventLog] = useState(dict.device.initialEvent);

  const chapterRefs = useRef<Array<HTMLDivElement | null>>([null, null, null, null]);
  const manualOverrideRef = useRef(false);
  const dragStartRef = useRef<{ x: number; y: number } | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const rippleCounter = useRef(1);

  const chapters = dict.chapters;

  const showToast = (msg: string) => {
    setHudToast(msg);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setHudToast(null), 1600);
  };

  useEffect(() => {
    return () => {
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    };
  }, []);

  const applyChapterState = (idx: ChapterId) => {
    setActiveChapter(idx);
    setLocked(false);
    if (idx === 0) {
      setMode('usb');
      setLandscape(false);
      setActiveScreen(0);
      setEventLog(dict.device.initialEvent);
    } else if (idx === 1) {
      setMode('usb');
      setActiveScreen(1);
      setEventLog(dict.device.controlHintEvent);
    } else if (idx === 2) {
      setMode('usb');
      setLandscape(false);
      setAudioEnabled(true);
      setMuted(false);
      setActiveScreen(2);
      setEventLog(dict.device.audioHintEvent);
    } else if (idx === 3) {
      setLandscape(false);
      setActiveScreen(0);
      setHotSwapping(true);
      setEventLog(dict.device.statusHotSwapping);
      window.setTimeout(() => {
        setMode('wifi');
        setHotSwapping(false);
        setEventLog(dict.device.wifiSwitchEvent);
      }, 450);
    }
  };

  useEffect(() => {
    if (typeof window === 'undefined' || !('IntersectionObserver' in window)) return;
    if (window.innerWidth < 1024) return;
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

    const observer = new IntersectionObserver(
      (entries) => {
        if (manualOverrideRef.current) return;
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          const idx = Number(entry.target.getAttribute('data-chapter-idx')) as ChapterId;
          if (!Number.isNaN(idx)) {
            applyChapterState(idx);
          }
        });
      },
      { rootMargin: '-38% 0px -42% 0px', threshold: 0.1 }
    );

    chapterRefs.current.forEach((el) => {
      if (el) observer.observe(el);
    });

    return () => observer.disconnect();
  }, []);

  const handleModeChange = (next: TransportMode) => {
    manualOverrideRef.current = true;
    window.setTimeout(() => {
      manualOverrideRef.current = false;
    }, 2500);

    if (next === mode) return;
    if ((mode === 'usb' && next === 'wifi') || (mode === 'wifi' && next === 'usb')) {
      setHotSwapping(true);
      setEventLog(dict.device.statusHotSwapping);
      window.setTimeout(() => {
        setMode(next);
        setHotSwapping(false);
        setEventLog(next === 'wifi' ? dict.device.wifiSwitchEvent : dict.device.usbSwitchEvent);
        showToast(next === 'wifi' ? 'Wi-Fi' : 'USB');
      }, 520);
    } else {
      setMode(next);
      setEventLog(
        next === 'airplay'
          ? dict.device.airplaySwitchEvent
          : next === 'wifi'
          ? dict.device.wifiSwitchEvent
          : dict.device.usbSwitchEvent
      );
      showToast(dict.modes[next].label);
    }
  };

  const handleRotate = () => {
    const next = !landscape;
    setLandscape(next);
    setEventLog(dict.device.rotateEvent.replace('{angle}', next ? '90' : '0'));
  };

  const handleScreenshot = () => {
    setFlash(true);
    setEventLog(dict.device.screenshotEvent);
    showToast(isVi ? 'Đã lưu ảnh' : 'Saved PNG');
    window.setTimeout(() => setFlash(false), 240);
  };

  const triggerSideButton = (action: 'silent' | 'volUp' | 'volDown' | 'power') => {
    if (mode === 'airplay') {
      setEventLog(dict.device.viewOnlyBlocked);
      showToast(dict.modes.airplay.label);
      return;
    }
    if (action === 'silent') {
      const next = !silent;
      setSilent(next);
      setEventLog(dict.device.silentEvent);
      showToast(next ? (isVi ? 'Im lặng' : 'Silent On') : isVi ? 'Chuông bật' : 'Ring On');
    } else if (action === 'volUp') {
      const next = Math.min(100, volume + 10);
      setVolume(next);
      setMuted(false);
      setEventLog(dict.device.volumeUpEvent);
      showToast(`${next}%`);
    } else if (action === 'volDown') {
      const next = Math.max(0, volume - 10);
      setVolume(next);
      setEventLog(dict.device.volumeDownEvent);
      showToast(`${next}%`);
    } else if (action === 'power') {
      setLocked((v) => !v);
      setEventLog(dict.device.powerEvent);
    }
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    dragStartRef.current = { x: e.clientX - rect.left, y: e.clientY - rect.top };
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const x = Math.round(e.clientX - rect.left);
    const y = Math.round(e.clientY - rect.top);
    const start = dragStartRef.current;
    dragStartRef.current = null;

    if (mode === 'airplay') {
      setEventLog(dict.device.viewOnlyBlocked);
      showToast(dict.modes.airplay.label);
      return;
    }

    if (locked) {
      setLocked(false);
      setEventLog(dict.device.powerEvent);
      return;
    }

    const id = rippleCounter.current++;
    setRipples((prev) => [...prev.slice(-4), { id, x, y }]);
    window.setTimeout(() => {
      setRipples((prev) => prev.filter((r) => r.id !== id));
    }, 520);

    if (start) {
      const dx = Math.round(x - start.x);
      const dy = Math.round(y - start.y);
      if (Math.hypot(dx, dy) > 28) {
        setEventLog(dict.device.swipeEvent.replace('{dx}', String(dx)).replace('{dy}', String(dy)));
        if (Math.abs(dx) > Math.abs(dy)) {
          setActiveScreen((prev) => ((dx < 0 ? prev + 1 : prev + 2) % 3) as 0 | 1 | 2);
        }
        return;
      }
    }

    const logicalX = Math.round((x / rect.width) * 393);
    const logicalY = Math.round((y / rect.height) * 852);
    setEventLog(dict.device.tapEvent.replace('{x}', String(logicalX)).replace('{y}', String(logicalY)));
  };

  const activeChapterObj = chapters[activeChapter] ?? chapters[0];

  return (
    <section
      id="showcase"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        {/* Editorial Intro */}
        <div className="max-w-2xl">
          <div
            className="mb-3 text-xs font-semibold uppercase tracking-[0.14em]"
            style={{ color: 'var(--accent-text)' }}
          >
            {dict.eyebrow}
          </div>
          <h2
            className="text-3xl font-semibold tracking-tight sm:text-5xl sm:leading-[1.08]"
            style={{ color: 'var(--text)' }}
          >
            {dict.title}
          </h2>
          <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--text-secondary)' }}>
            {dict.subtitle}
          </p>
        </div>

        {/* Mobile / Tablet Compact Chapter Switcher */}
        <div className="mt-8 flex flex-wrap gap-2 lg:hidden">
          {chapters.map((ch, idx) => {
            const active = activeChapter === idx;
            return (
              <button
                key={ch.num}
                type="button"
                onClick={() => applyChapterState(idx as ChapterId)}
                className="btn-press inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-full border px-3.5 text-xs font-medium"
                style={{
                  borderColor: active ? 'var(--accent-border)' : 'var(--border)',
                  backgroundColor: active ? 'var(--accent-soft)' : 'transparent',
                  color: active ? 'var(--accent-text)' : 'var(--text-secondary)',
                }}
              >
                <span className="font-mono text-[11px]">{ch.num}</span>
                <span>{ch.eyebrow}</span>
              </button>
            );
          })}
        </div>

        {/* Open Two-Column Scroll Storytelling Layout */}
        <div className="mt-8 grid grid-cols-1 items-start gap-10 lg:mt-12 lg:grid-cols-12 lg:gap-14">
          {/* Left Column: Level 1 Everyday Chapters + Level 2 Progressive Disclosure */}
          <div className="order-2 space-y-5 lg:order-1 lg:col-span-5 lg:space-y-0">
            {chapters.map((ch, idx) => {
              const active = activeChapter === idx;
              return (
                <div
                  key={ch.num}
                  ref={(el) => {
                    chapterRefs.current[idx] = el;
                  }}
                  data-chapter-idx={idx}
                  onClick={() => {
                    manualOverrideRef.current = true;
                    applyChapterState(idx as ChapterId);
                    window.setTimeout(() => {
                      manualOverrideRef.current = false;
                    }, 2200);
                  }}
                  className={`cursor-pointer border-l-2 py-4 pl-5 transition-all duration-300 lg:py-9 ${
                    active ? 'opacity-100' : 'opacity-78 hover:opacity-95'
                  }`}
                  style={{
                    borderColor: active ? 'var(--accent)' : 'var(--divider)',
                  }}
                >
                  <div className="flex items-center gap-2.5 text-xs font-semibold uppercase tracking-[0.12em]">
                    <span className="font-mono" style={{ color: active ? 'var(--accent-text)' : 'var(--text-muted)' }}>
                      {ch.num}
                    </span>
                    <span style={{ color: active ? 'var(--accent-text)' : 'var(--text-muted)' }}>
                      {ch.eyebrow}
                    </span>
                  </div>
                  <h3
                    className="mt-2.5 text-xl font-semibold tracking-tight sm:text-2xl"
                    style={{ color: 'var(--text)' }}
                  >
                    {ch.title}
                  </h3>
                  <p className="mt-3 text-sm leading-relaxed sm:text-[15px]" style={{ color: 'var(--text-secondary)' }}>
                    {ch.body}
                  </p>
                  <div className="mt-3 text-xs font-medium" style={{ color: 'var(--text-muted)' }}>
                    {ch.benefitTag}
                  </div>
                </div>
              );
            })}

            {/* Level 2 Progressive Disclosure: Technical Note for Active Chapter */}
            <details
              className="group border-t pt-4"
              style={{ borderColor: 'var(--divider)' }}
            >
              <summary
                className="flex cursor-pointer list-none items-center justify-between py-1 text-xs font-semibold select-none"
                style={{ color: 'var(--accent-text)' }}
              >
                <span>{dict.techToggleLabel}</span>
                <ChevronDown className="h-4 w-4 transition-transform group-open:rotate-180" />
              </summary>
              <p className="mt-2.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                <span className="font-semibold" style={{ color: 'var(--text)' }}>
                  {activeChapterObj.eyebrow}:{' '}
                </span>
                {activeChapterObj.techNote}
              </p>
            </details>
          </div>

          {/* Right Column: Sticky Open Interactive Device Stage */}
          <div className="order-1 lg:sticky lg:top-24 lg:order-2 lg:col-span-7">
            {/* Plain-Language Connection Mode Switcher */}
            <div className="flex flex-wrap items-center justify-between gap-3 border-b pb-4" style={{ borderColor: 'var(--divider)' }}>
              <div className="inline-flex flex-wrap items-center gap-1" role="group" aria-label="Connection mode">
                {(['usb', 'wifi', 'airplay'] as TransportMode[]).map((m) => {
                  const active = mode === m;
                  const Icon = m === 'usb' ? Usb : m === 'wifi' ? Wifi : Cast;
                  return (
                    <button
                      key={m}
                      type="button"
                      title={dict.modes[m].detail}
                      onClick={() => handleModeChange(m)}
                      className="btn-press inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg px-3 text-xs font-semibold"
                      style={{
                        backgroundColor: active ? 'var(--accent)' : 'transparent',
                        color: active ? '#ffffff' : 'var(--text-secondary)',
                      }}
                    >
                      <Icon className="h-3.5 w-3.5" />
                      <span>{dict.modes[m].label}</span>
                    </button>
                  );
                })}
              </div>

              <div className="flex items-center gap-2 text-xs font-medium tabular-nums">
                <span
                  className="h-2 w-2 rounded-full"
                  style={{ backgroundColor: hotSwapping ? 'var(--amber)' : 'var(--emerald)' }}
                />
                <span style={{ color: 'var(--text)' }}>
                  {hotSwapping ? dict.controls.hotSwapping : dict.modes[mode].badge}
                </span>
              </div>
            </div>

            {/* Open Floating Device Stage */}
            <div className="relative flex min-h-[470px] flex-col items-center justify-center py-8 sm:py-10">
              <div
                className="pointer-events-none absolute top-1/2 left-1/2 -z-10 h-[340px] w-[340px] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-50 blur-3xl transition-colors duration-500"
                style={{
                  background:
                    mode === 'wifi'
                      ? 'radial-gradient(circle, rgba(52, 211, 102, 0.18), transparent 70%)'
                      : 'radial-gradient(circle, rgba(0, 119, 237, 0.2), transparent 70%)',
                }}
                aria-hidden="true"
              />

              {/* 3D Titanium iPhone Pro with Clickable Hardware Buttons */}
              <div
                className="titanium-bezel relative select-none transition-all duration-500"
                style={{
                  width: landscape ? 'min(100%, 440px)' : '256px',
                  borderRadius: '44px',
                  padding: '9px',
                  transitionTimingFunction: 'var(--ease-out-expo)',
                }}
              >
                {!landscape && (
                  <>
                    <button
                      type="button"
                      onClick={() => triggerSideButton('silent')}
                      aria-label={isVi ? 'Gạt Im lặng' : 'Toggle Silent Switch'}
                      title={isVi ? 'Gạt Im lặng' : 'Silent Switch'}
                      className="group absolute top-[66px] -left-[14px] flex h-8 w-6 cursor-pointer items-center justify-end pr-[9px]"
                    >
                      <span className="h-6 w-[4px] rounded-l bg-slate-300/80 transition-colors group-hover:bg-white" />
                    </button>
                    <button
                      type="button"
                      onClick={() => triggerSideButton('volUp')}
                      aria-label={isVi ? 'Tăng âm lượng' : 'Volume Up'}
                      title={isVi ? 'Tăng âm lượng' : 'Volume Up'}
                      className="group absolute top-[108px] -left-[14px] flex h-11 w-6 cursor-pointer items-center justify-end pr-[9px]"
                    >
                      <span className="h-10 w-[4px] rounded-l bg-slate-300/80 transition-colors group-hover:bg-white" />
                    </button>
                    <button
                      type="button"
                      onClick={() => triggerSideButton('volDown')}
                      aria-label={isVi ? 'Giảm âm lượng' : 'Volume Down'}
                      title={isVi ? 'Giảm âm lượng' : 'Volume Down'}
                      className="group absolute top-[160px] -left-[14px] flex h-11 w-6 cursor-pointer items-center justify-end pr-[9px]"
                    >
                      <span className="h-10 w-[4px] rounded-l bg-slate-300/80 transition-colors group-hover:bg-white" />
                    </button>
                    <button
                      type="button"
                      onClick={() => triggerSideButton('power')}
                      aria-label={isVi ? 'Nút Nguồn / Khóa màn hình' : 'Power / Lock Button'}
                      title={isVi ? 'Nút Nguồn / Khóa màn hình' : 'Power / Lock'}
                      className="group absolute top-[126px] -right-[14px] flex h-16 w-6 cursor-pointer items-center justify-start pl-[9px]"
                    >
                      <span className="h-14 w-[4px] rounded-r bg-slate-300/80 transition-colors group-hover:bg-white" />
                    </button>
                  </>
                )}

                {/* Interactive Display */}
                <div
                  onPointerDown={handlePointerDown}
                  onPointerUp={handlePointerUp}
                  role="application"
                  aria-label="Interactive iPhone Display"
                  className="relative w-full cursor-crosshair overflow-hidden rounded-[35px] text-white"
                  style={{
                    aspectRatio: landscape ? '19.4 / 9.2' : '9 / 19.2',
                    background: locked
                      ? '#05070c'
                      : 'radial-gradient(120% 90% at 18% 12%, #1d4ed8 0%, #0d1629 52%, #060912 100%)',
                  }}
                >
                  {flash && <div className="pointer-events-none absolute inset-0 z-40 bg-white/85" />}

                  {ripples.map((r) => (
                    <span
                      key={r.id}
                      className="animate-touch-ripple pointer-events-none absolute z-30 h-9 w-9 rounded-full border-2 border-[#4da3ff] bg-[#0077ed]/30"
                      style={{ left: r.x, top: r.y }}
                    />
                  ))}

                  {hudToast && (
                    <div className="pointer-events-none absolute top-11 left-1/2 z-30 -translate-x-1/2 rounded-full border border-white/15 bg-black/80 px-3 py-1 font-mono text-[10px] font-medium text-white backdrop-blur-md">
                      {hudToast}
                    </div>
                  )}

                  {/* Status Bar + Dynamic Island */}
                  <div className="flex items-center justify-between px-5 pt-3 text-[10px] font-semibold">
                    <span className="tabular-nums">13:04</span>
                    <div className="flex h-[20px] items-center gap-1.5 rounded-full bg-black px-2.5 font-mono text-[9px]">
                      <span
                        className="h-1.5 w-1.5 rounded-full"
                        style={{ backgroundColor: hotSwapping ? '#f5b942' : '#34d366' }}
                      />
                      <span className="text-slate-200">{mode.toUpperCase()} · 60</span>
                    </div>
                    <div className="flex items-center gap-1 font-mono text-[9px]">
                      {silent ? (
                        <BellOff className="h-2.5 w-2.5 text-rose-400" />
                      ) : (
                        <Bell className="h-2.5 w-2.5 text-slate-300" />
                      )}
                      <span className="rounded bg-[#34d366] px-1 text-[8px] font-bold text-black">96</span>
                    </div>
                  </div>

                  {/* Dynamic Screen Content */}
                  {locked ? (
                    <div className="flex h-[calc(100%-36px)] flex-col items-center justify-center px-4 text-center">
                      <Lock className="mb-2 h-6 w-6 text-slate-400" />
                      <div className="text-3xl font-light tracking-tight tabular-nums">13:04</div>
                      <div className="mt-1 text-xs font-medium text-slate-300">{dict.device.screenLockedTitle}</div>
                      <div className="mt-2 text-[10px] text-slate-400">{dict.device.screenLockedSub}</div>
                    </div>
                  ) : (
                    <div className={`flex h-[calc(100%-38px)] flex-col justify-between p-4 ${landscape ? 'py-2.5' : ''}`}>
                      {activeScreen === 0 && (
                        <div className={landscape ? 'grid grid-cols-2 items-center gap-3' : 'space-y-4'}>
                          <div className="rounded-2xl border border-white/15 bg-white/10 p-3.5 backdrop-blur-md">
                            <div className="flex items-center justify-between font-mono text-[9px] text-sky-200">
                              <span>{mode === 'airplay' ? 'AIRPLAY' : '60 FPS LIVE'}</span>
                              <span className="text-[#34d366]">{mode.toUpperCase()}</span>
                            </div>
                            <div className="mt-1.5 text-sm font-semibold">{dict.device.appTitle}</div>
                            <div className="text-[10px] text-slate-300">{dict.device.appSubtitle}</div>
                          </div>
                          <div className="grid grid-cols-3 gap-2 text-[9px] text-slate-200">
                            <div className="rounded-xl bg-black/35 p-2">
                              <div className="text-slate-400">{isVi ? 'HÌNH ẢNH' : 'DISPLAY'}</div>
                              <div className="mt-0.5 font-mono font-semibold text-white">60 fps</div>
                            </div>
                            <div className="rounded-xl bg-black/35 p-2">
                              <div className="text-slate-400">{isVi ? 'ĐIỀU KHIỂN' : 'CONTROL'}</div>
                              <div className="mt-0.5 font-semibold text-[#4da3ff]">
                                {mode === 'airplay' ? (isVi ? 'Chỉ xem' : 'View') : isVi ? 'Chuột/Phím' : 'Mouse/Key'}
                              </div>
                            </div>
                            <div className="rounded-xl bg-black/35 p-2">
                              <div className="text-slate-400">{isVi ? 'ÂM THANH' : 'SOUND'}</div>
                              <div className="mt-0.5 font-semibold text-[#34d366]">
                                {muted || !audioEnabled || mode === 'airplay' ? (isVi ? 'Tắt' : 'Off') : `${volume}%`}
                              </div>
                            </div>
                          </div>
                        </div>
                      )}

                      {activeScreen === 1 && (
                        <div className="rounded-2xl border border-white/15 bg-black/45 p-3.5 backdrop-blur-md">
                          <div className="flex items-center justify-between text-[10px] font-semibold text-sky-300">
                            <span>{isVi ? 'ĐIỀU KHIỂN TRỰC TIẾP' : 'DIRECT CONTROL'}</span>
                            <span className="text-[#34d366]">{isVi ? 'SẴN SÀNG' : 'ACTIVE'}</span>
                          </div>
                          <div className="mt-2 text-xs font-semibold text-white">
                            {isVi ? 'Chạm hoặc kéo trực tiếp tại đây' : 'Click or drag anywhere on screen'}
                          </div>
                          <p className="mt-1 text-[10px] leading-relaxed text-slate-300">
                            {isVi
                              ? 'Bạn có thể bấm các nút âm lượng và nút nguồn trên viền máy, hoặc bấm Xoay 90° bên dưới.'
                              : 'Try clicking the side volume or power keys, or press Rotate 90° below.'}
                          </p>
                        </div>
                      )}

                      {activeScreen === 2 && (
                        <div className="rounded-2xl border border-white/15 bg-black/45 p-3.5 backdrop-blur-md">
                          <div className="flex items-center justify-between text-[10px] font-semibold text-emerald-300">
                            <span>{isVi ? 'LOA MÁY TÍNH' : 'PC SPEAKERS'}</span>
                            <span className="font-mono">{muted || !audioEnabled || mode === 'airplay' ? 'OFF' : `${volume}%`}</span>
                          </div>
                          <div className="mt-4 flex h-14 items-end justify-between gap-1 px-1">
                            {[38, 72, 92, 54, 84, 96, 62, 78, 48, 86, 56, 74].map((bar, i) => (
                              <span
                                key={i}
                                className="w-full rounded-full transition-all duration-300"
                                style={{
                                  height:
                                    muted || !audioEnabled || mode === 'airplay'
                                      ? '12%'
                                      : `${Math.max(16, Math.round((bar * volume) / 100))}%`,
                                  backgroundColor:
                                    muted || !audioEnabled || mode === 'airplay'
                                      ? 'rgba(255,255,255,0.2)'
                                      : '#34d366',
                                }}
                              />
                            ))}
                          </div>
                          <div className="mt-3 text-[10px] text-slate-300">
                            {isVi ? 'Hình ảnh và âm thanh khớp nhịp' : 'Picture & sound synced'}
                          </div>
                        </div>
                      )}

                      {/* Screen Switcher Indicator + Home Bar */}
                      <div className="flex flex-col items-center gap-2">
                        <div className="flex items-center gap-1">
                          {[0, 1, 2].map((dot) => (
                            <button
                              key={dot}
                              type="button"
                              aria-label={`Screen ${dot + 1}`}
                              onClick={(e) => {
                                e.stopPropagation();
                                setActiveScreen(dot as 0 | 1 | 2);
                              }}
                              className="flex h-6 w-6 cursor-pointer items-center justify-center"
                            >
                              <span
                                className="h-1.5 rounded-full transition-all"
                                style={{
                                  width: activeScreen === dot ? '14px' : '6px',
                                  backgroundColor:
                                    activeScreen === dot ? '#ffffff' : 'rgba(255,255,255,0.35)',
                                }}
                              />
                            </button>
                          ))}
                        </div>
                        <div className="h-1 w-20 rounded-full bg-white/70" />
                      </div>
                    </div>
                  )}
                </div>
              </div>
            </div>

            {/* Clean Inline Interactive Controls Bar */}
            <div className="border-t pt-4" style={{ borderColor: 'var(--divider)' }}>
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-wrap items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => handleModeChange(mode === 'usb' ? 'wifi' : 'usb')}
                    disabled={hotSwapping}
                    className="btn-press inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium hover:bg-[var(--bg-subtle)] disabled:opacity-50"
                    style={{ borderColor: 'var(--border-strong)', color: 'var(--text)' }}
                  >
                    <RefreshCw className={`h-3.5 w-3.5 ${hotSwapping ? 'animate-spin' : ''}`} />
                    <span>{dict.controls.hotSwapBtn}</span>
                  </button>

                  <button
                    type="button"
                    onClick={handleRotate}
                    className="btn-press inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium hover:bg-[var(--bg-subtle)]"
                    style={{
                      borderColor: landscape ? 'var(--accent-border)' : 'var(--border)',
                      color: landscape ? 'var(--accent-text)' : 'var(--text-secondary)',
                    }}
                  >
                    <RotateCw className="h-3.5 w-3.5" />
                    <span>{dict.controls.rotateBtn}</span>
                  </button>

                  <button
                    type="button"
                    onClick={() => {
                      setActiveScreen(0);
                      setLocked(false);
                      setEventLog(dict.device.homeEvent);
                    }}
                    aria-label={dict.controls.homeBtn}
                    title={dict.controls.homeBtn}
                    className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border hover:bg-[var(--bg-subtle)]"
                    style={{ borderColor: 'var(--border)', color: 'var(--text-secondary)' }}
                  >
                    <Home className="h-4 w-4" />
                  </button>

                  <button
                    type="button"
                    onClick={() => triggerSideButton('power')}
                    aria-label={dict.controls.lockBtn}
                    title={dict.controls.lockBtn}
                    className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border hover:bg-[var(--bg-subtle)]"
                    style={{ borderColor: 'var(--border)', color: 'var(--text-secondary)' }}
                  >
                    <Lock className="h-4 w-4" />
                  </button>

                  <button
                    type="button"
                    onClick={handleScreenshot}
                    aria-label={dict.controls.screenshotBtn}
                    title={dict.controls.screenshotBtn}
                    className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border hover:bg-[var(--bg-subtle)]"
                    style={{ borderColor: 'var(--border)', color: 'var(--text-secondary)' }}
                  >
                    <Camera className="h-4 w-4" />
                  </button>
                </div>

                {/* Inline Audio Slider */}
                <div className="flex items-center gap-2.5">
                  <button
                    type="button"
                    onClick={() => setMuted((m) => !m)}
                    disabled={!audioEnabled || mode === 'airplay'}
                    aria-label={muted ? dict.controls.unmute : dict.controls.mute}
                    className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg hover:bg-[var(--bg-subtle)] disabled:opacity-40"
                    style={{ color: muted || !audioEnabled ? 'var(--text-muted)' : 'var(--accent-text)' }}
                  >
                    {muted || !audioEnabled ? <VolumeX className="h-4 w-4" /> : <Volume2 className="h-4 w-4" />}
                  </button>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={muted || !audioEnabled || mode === 'airplay' ? 0 : volume}
                    disabled={!audioEnabled || mode === 'airplay'}
                    aria-label={dict.controls.volumeLabel}
                    onChange={(e) => {
                      setMuted(false);
                      setVolume(Number(e.target.value));
                    }}
                    className="h-1.5 w-24 cursor-pointer accent-[#0077ed]"
                  />
                  <span className="w-8 text-right font-mono text-xs tabular-nums" style={{ color: 'var(--text-muted)' }}>
                    {muted || !audioEnabled || mode === 'airplay' ? '0%' : `${volume}%`}
                  </span>
                </div>
              </div>

              {/* Plain-Language Action Feedback Line */}
              <div className="mt-3 flex items-center gap-2 text-xs" style={{ color: 'var(--text-muted)' }}>
                <span className="h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: 'var(--accent-text)' }} />
                <span className="truncate">{eventLog}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
