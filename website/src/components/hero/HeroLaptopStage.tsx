import { RotateCcw } from 'lucide-react';
import DesktopLaptopStage from './DesktopLaptopStage';
import MobileShowcaseStage from './MobileShowcaseStage';
import { useHeroStage } from './useHeroStage';

interface HeroLaptopStageProps {
  locale: 'en' | 'vi';
  caption: string;
  simNotice: string;
  simResetBtn: string;
  screenshotsBase?: string;
}

export default function HeroLaptopStage({
  locale,
  caption,
  simNotice,
  simResetBtn,
  screenshotsBase = '/screenshots/',
}: HeroLaptopStageProps) {
  const {
    copy,
    channel,
    connected,
    landscape,
    activeApp,
    musicPlaying,
    mobilePane,
    setMobilePane,
    applyPreset,
    resetDemo,
    hasInteracted,
    controlHubProps,
    phoneWindowProps,
  } = useHeroStage({ locale, screenshotsBase });

  return (
    <div className="relative mt-8 sm:mt-14">
      {/* Subtle Ambient Halo Behind Desktop Laptop Only */}
      <div
        className="pointer-events-none absolute top-1/2 left-1/2 -z-10 hidden h-[360px] w-[min(94%,900px)] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-50 blur-3xl md:block"
        style={{
          background:
            'radial-gradient(circle at 38% 45%, rgba(0, 119, 237, 0.2), transparent 62%), radial-gradient(circle at 72% 55%, rgba(52, 211, 102, 0.14), transparent 60%)',
        }}
        aria-hidden="true"
      />

      <figure className="mx-auto max-w-[980px]">
        <MobileShowcaseStage
          locale={locale}
          copy={copy}
          connected={connected}
          channel={channel}
          landscape={landscape}
          activeApp={activeApp}
          musicPlaying={musicPlaying}
          mobilePane={mobilePane}
          onSetMobilePane={setMobilePane}
          onApplyPreset={applyPreset}
          controlHubProps={controlHubProps}
          phoneWindowProps={phoneWindowProps}
        />

        <DesktopLaptopStage
          connected={connected}
          channel={channel}
          landscape={landscape}
          controlHubProps={controlHubProps}
          phoneWindowProps={phoneWindowProps}
        />

        <figcaption className="mt-3 flex flex-col items-center justify-center gap-2 text-center text-xs sm:flex-row sm:flex-wrap sm:gap-x-4">
          <span style={{ color: 'var(--text-secondary)' }}>{caption}</span>
          <span className="hidden opacity-30 sm:inline" aria-hidden="true">·</span>
          <span style={{ color: 'var(--text-muted)' }}>{simNotice}</span>
          {hasInteracted && (
            <button
              type="button"
              onClick={resetDemo}
              className="btn-press inline-flex cursor-pointer items-center gap-1 rounded-lg border px-2.5 py-1 text-[11px] font-medium transition-colors hover:bg-[var(--bg-subtle)]"
              style={{ borderColor: 'var(--border-strong)', color: 'var(--text-secondary)' }}
            >
              <RotateCcw className="h-3 w-3" aria-hidden="true" />
              <span>{simResetBtn}</span>
            </button>
          )}
        </figcaption>
      </figure>
    </div>
  );
}
