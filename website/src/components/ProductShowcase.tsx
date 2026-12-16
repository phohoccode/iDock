import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { Folder, Images, LayoutGrid, Maximize2, MonitorSmartphone, ShieldCheck, SlidersHorizontal, X } from 'lucide-react';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import { GlassLayer } from '@/components/liquid-glass/glass-layer';
import { GlassTabs } from '@/components/liquid-glass/glass-tabs';
import { showcasePreviewWidth, type ProductShowcaseData } from '@/lib/product-showcase';

type Feature = ProductShowcaseData['features'][number];

const icons = {
  grid: LayoutGrid,
  photos: Images,
  folder: Folder,
  shield: ShieldCheck,
  sliders: SlidersHorizontal,
  monitor: MonitorSmartphone,
};

interface Props {
  data: ProductShowcaseData;
  captureIndex: number;
  onCaptureSelect: (index: number) => void;
  basePath: string;
}

function previewSizes({ width, height }: Feature) {
  const fit = (availableHeight: number) => `${Math.ceil((availableHeight * width) / height)}px`;
  return `(min-width: 1024px) ${fit(616)}, (min-width: 768px) ${fit(488)}, ${fit(376)}`;
}

export default function ProductShowcase({ data, captureIndex, onCaptureSelect, basePath }: Props) {
  const [frames, setFrames] = useState<{ visible: number; outgoing: number | null }>({ visible: captureIndex, outgoing: null });
  const [failedIndex, setFailedIndex] = useState<number | null>(null);
  const [enlargedIndex, setEnlargedIndex] = useState<number | null>(null);
  const desiredIndex = useRef(captureIndex);
  const requestedImage = useRef<HTMLImageElement>(null);
  const tabs = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const active = data.features[captureIndex];
  const visible = data.features[frames.visible];
  const enlarged = data.features[enlargedIndex ?? frames.visible];
  const failed = failedIndex === captureIndex;
  const loading = captureIndex !== frames.visible && !failed;
  const renderedFrames = [...new Set([frames.outgoing, frames.visible, captureIndex])].filter((index) => index !== null);
  const originalPath = (feature: Feature) => `${basePath}screenshots/${feature.image}.png`;

  useEffect(() => {
    desiredIndex.current = captureIndex;
    const image = requestedImage.current;
    if (!image || captureIndex === frames.visible) return;

    let cancelled = false;
    let paint = 0;
    let swap = 0;
    const isCurrent = () => !cancelled && desiredIndex.current === captureIndex;

    const decodeReadyImage = () => {
      if (!image.complete || !image.naturalWidth) return;
      const source = image.currentSrc;

      image.decode().then(() => {
        if (!isCurrent() || image.currentSrc !== source) return;
        window.cancelAnimationFrame(paint);
        window.cancelAnimationFrame(swap);
        // Let the decoded frame paint at its starting opacity before bringing it into view.
        paint = window.requestAnimationFrame(() => {
          swap = window.requestAnimationFrame(() => {
            if (!isCurrent() || image.currentSrc !== source) return;
            const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
            setFailedIndex(null);
            setFrames({ visible: captureIndex, outgoing: reduceMotion ? null : frames.visible });
          });
        });
      }, () => {
        if (isCurrent() && image.currentSrc === source && image.complete) setFailedIndex(captureIndex);
      });
    };

    image.addEventListener('load', decodeReadyImage);
    decodeReadyImage();

    return () => {
      cancelled = true;
      image.removeEventListener('load', decodeReadyImage);
      window.cancelAnimationFrame(paint);
      window.cancelAnimationFrame(swap);
    };
  }, [captureIndex, frames.visible]);

  useEffect(() => {
    if (frames.outgoing === null) return;
    const cleanup = window.setTimeout(() => {
      setFrames((current) => current === frames ? { ...current, outgoing: null } : current);
    }, 350);
    return () => window.clearTimeout(cleanup);
  }, [frames]);

  function select(index: number) {
    desiredIndex.current = index;
    if (index !== captureIndex) setFailedIndex(null);
    onCaptureSelect(index);
  }

  function navigate(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    const count = data.features.length;
    let next: number;
    switch (event.key) {
      case 'ArrowDown':
      case 'ArrowRight':
        next = (index + 1) % count;
        break;
      case 'ArrowUp':
      case 'ArrowLeft':
        next = (index - 1 + count) % count;
        break;
      case 'Home':
        next = 0;
        break;
      case 'End':
        next = count - 1;
        break;
      default:
        return;
    }
    event.preventDefault();
    select(next);
    tabs.current?.querySelectorAll('button')[next]?.focus();
  }

  return (
    <div className="grid min-w-0 grid-cols-1 items-start gap-y-5 lg:grid-cols-12 lg:grid-rows-[auto_1fr] lg:gap-x-12 lg:gap-y-7">
      <div className="lg:col-span-5">
        <h2 className="text-3xl font-semibold leading-[1.12] tracking-tight text-[var(--text)] sm:text-4xl">
          {data.headline}
        </h2>
        <p className="mt-3 max-w-xl text-sm leading-relaxed text-[var(--text-secondary)] sm:text-base">{data.description}</p>
      </div>

      <div className="min-w-0 lg:col-span-5 lg:row-start-2">
        <div className="thin-scrollbar overflow-x-auto overscroll-x-contain pb-1 lg:hidden">
          <GlassTabs<string>
            aria-label={data.listLabel}
            value={String(captureIndex)}
            onValueChange={(next) => select(Number(next))}
            size="md"
            options={data.features.map((feature, index) => {
              const Icon = icons[feature.icon];
              return {
                value: String(index),
                label: feature.title,
                icon: <Icon className="size-4" aria-hidden="true" />,
              };
            })}
          />
        </div>
        <div
          ref={tabs}
          role="tablist"
          aria-label={data.listLabel}
          aria-orientation="vertical"
          className="hidden lg:block lg:divide-y lg:divide-[var(--divider)] lg:border-y lg:border-[var(--divider)]"
        >
          {data.features.map((feature, index) => {
            const selected = index === captureIndex;
            const Icon = icons[feature.icon];

            return (
              <button
                key={feature.id}
                id={`product-feature-${feature.id}`}
                role="tab"
                type="button"
                aria-selected={selected}
                aria-controls="product-screenshot"
                tabIndex={selected ? 0 : -1}
                onClick={() => select(index)}
                onKeyDown={(event) => navigate(event, index)}
                className="group relative flex w-full cursor-pointer items-start gap-3 px-4 py-4 text-left text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-subtle)] hover:text-[var(--text)] focus-visible:z-10 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-[var(--accent-text)] aria-selected:bg-[var(--accent-soft)] aria-selected:text-[var(--text)]"
              >
                <span aria-hidden="true" className="absolute inset-y-0 left-0 w-0.5 rounded-full bg-[var(--accent)] opacity-0 transition-opacity group-aria-selected:opacity-100" />
                <Icon aria-hidden="true" className="mt-0.5 size-5 shrink-0 group-aria-selected:text-[var(--accent-text)]" />
                <span>
                  <span className="block text-sm font-semibold">{feature.title}</span>
                  <span className="mt-1 block text-sm leading-relaxed text-[var(--text-secondary)]">{feature.description}</span>
                </span>
              </button>
            );
          })}
        </div>
        <p className="mt-3 text-sm leading-relaxed text-[var(--text-secondary)] lg:hidden">{active.description}</p>
      </div>

      <figure
        id="product-screenshot"
        role="tabpanel"
        aria-labelledby={`product-feature-${active.id}`}
        aria-busy={loading}
        className="min-w-0 lg:col-span-7 lg:col-start-6 lg:row-span-2 lg:row-start-1 lg:w-full lg:max-w-xl lg:justify-self-center"
      >
        <button
          type="button"
          aria-label={`${data.viewImage} · ${visible.caption}`}
          aria-haspopup="dialog"
          onClick={() => {
            setEnlargedIndex(frames.visible);
            dialog.current?.showModal();
          }}
          className="group relative isolate block h-[clamp(19rem,105vw,26rem)] w-full cursor-zoom-in overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg-subtle)] text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent-text)] md:h-[34rem] lg:h-[42rem]"
        >
          {renderedFrames.map((index) => {
            const frame = data.features[index];
            const shown = index === frames.visible;
            const outgoing = index === frames.outgoing;
            const preview = `${basePath}screenshots/${frame.image}`;

            return (
              <span
                key={frame.id}
                data-frame={shown ? 'visible' : outgoing ? 'outgoing' : 'pending'}
                aria-hidden={!shown}
                className="product-screenshot-frame pointer-events-none absolute inset-0 flex items-center justify-center p-5 md:p-7"
              >
                <img
                  ref={index === captureIndex ? requestedImage : undefined}
                  src={`${preview}.webp`}
                  srcSet={`${preview}-${showcasePreviewWidth}.webp ${showcasePreviewWidth}w, ${preview}.webp ${frame.previewWidth}w`}
                  sizes={previewSizes(frame)}
                  alt={frame.alt}
                  width={frame.width}
                  height={frame.height}
                  loading={index === 0 && shown ? 'lazy' : 'eager'}
                  decoding="async"
                  onError={() => {
                    if (desiredIndex.current === index) setFailedIndex(index);
                  }}
                  className="block h-auto max-h-full w-auto max-w-full object-contain"
                />
              </span>
            );
          })}

          <span
            data-glass-host=""
            aria-hidden="true"
            className="absolute right-3 bottom-3 z-10 grid size-10 place-items-center rounded-xl border border-black/10 bg-[#e8eef7] text-slate-900 shadow-sm transition-colors group-hover:text-[var(--accent-text)] sm:right-4 sm:bottom-4 dark:border-white/15 dark:bg-[#171e2c] dark:text-slate-100"
          >
            <GlassLayer material="tinted" pull={false} />
            <Maximize2 className="size-4" />
          </span>
        </button>

        <figcaption className="mt-3 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-xs leading-relaxed text-[var(--text-muted)]">
          <span>
            <span className="font-medium text-[var(--text)]">{visible.caption}</span>
            {visible.theme !== 'system' && <span> · {data[visible.theme]}</span>}
          </span>
          <span>{data.captureNote}</span>
        </figcaption>
        {failed && <p role="status" className="mt-2 text-xs text-[var(--text-secondary)]">{data.imageUnavailable}</p>}
      </figure>

      <dialog
        id="product-image-dialog"
        ref={dialog}
        aria-labelledby="product-image-title"
        onClose={() => setEnlargedIndex(null)}
        onClick={(event) => {
          if (event.target === event.currentTarget) event.currentTarget.close();
        }}
        className="modal-panel-enter m-auto w-[calc(100%-1.5rem)] max-w-4xl overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text)] shadow-[var(--shadow-window)] backdrop:bg-black/65 backdrop:backdrop-blur-sm"
      >
        <div className="grid max-h-[calc(100dvh-1.5rem)] grid-rows-[auto_minmax(0,1fr)]">
          <header className="flex items-center justify-between gap-3 border-b border-[var(--divider)] px-4 py-3 sm:px-6">
            <div>
              <h3 id="product-image-title" className="text-base font-semibold">{enlarged.caption}</h3>
              {enlargedIndex !== null && (
                <a href={originalPath(enlarged)} target="_blank" rel="noopener" className="text-xs text-[var(--accent-text)] underline underline-offset-4">
                  {data.openOriginal}
                </a>
              )}
            </div>
            <GlassButton
              material="clear"
              size="sm"
              pull={false}
              aria-label={data.closeImage}
              onClick={() => dialog.current?.close()}
              className="h-10 w-10 shrink-0 rounded-xl px-0"
            >
              <X className="size-4" aria-hidden="true" />
            </GlassButton>
          </header>
          {enlargedIndex !== null && (
            <div className="flex min-h-0 items-center justify-center p-3 sm:p-5">
              <img
                src={originalPath(enlarged)}
                alt={enlarged.alt}
                width={enlarged.width}
                height={enlarged.height}
                decoding="async"
                className="block h-[min(76dvh,60rem)] w-full object-contain"
              />
            </div>
          )}
        </div>
      </dialog>
    </div>
  );
}
