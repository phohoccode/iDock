import DesktopLaptopStage from './DesktopLaptopStage';
import MobileShowcaseStage from './MobileShowcaseStage';
import { useHeroStage } from './useHeroStage';

interface HeroLaptopStageProps {
  locale: 'en' | 'vi';
  caption: string;
  screenshotsBase?: string;
}

export default function HeroLaptopStage({
  locale,
  caption,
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

      <figure
        id="hero-product-stage"
        className="stage-tilt mx-auto max-w-[980px] scroll-mt-24"
      >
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

        <figcaption className="mt-3 text-center text-xs" style={{ color: 'var(--text-muted)' }}>
          {caption}
        </figcaption>
      </figure>
    </div>
  );
}
