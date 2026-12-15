import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from 'react';
import { Monitor, Terminal } from 'lucide-react';
import type { Dictionary } from '@/i18n/types';
import type { ProductShowcaseData } from '@/lib/product-showcase';
import { useRelease } from '@/lib/release-client';
import PowerShellShowcase from './PowerShellShowcase';
import ProductShowcase from './ProductShowcase';

type ModeTab = 'gui' | 'cli';

interface Props {
  dict: Dictionary['modes'];
  product: ProductShowcaseData;
  basePath: string;
  sourceBuildUrl: string;
}

export default function ModesShowcase({ dict, product, basePath, sourceBuildUrl }: Props) {
  const { release } = useRelease();
  const [activeTab, setActiveTab] = useState<ModeTab>('gui');
  const [captureIndex, setCaptureIndex] = useState(0);
  const [commandIndex, setCommandIndex] = useState(0);
  const tabs = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const win = window as Window & { __idockPendingGalleryIndex?: number };
    const applyIndex = (idx: unknown) => {
      if (typeof idx === 'number' && idx >= 0 && idx < product.features.length) {
        setActiveTab('gui');
        setCaptureIndex(idx);
      }
    };
    if (typeof win.__idockPendingGalleryIndex === 'number') {
      applyIndex(win.__idockPendingGalleryIndex);
      delete win.__idockPendingGalleryIndex;
    }
    const onSelect = (event: Event) => {
      const idx = (event as CustomEvent<{ index?: number }>).detail?.index;
      applyIndex(idx);
      delete win.__idockPendingGalleryIndex;
    };
    window.addEventListener('idock:gallery-select', onSelect);
    return () => window.removeEventListener('idock:gallery-select', onSelect);
  }, [product.features.length]);

  function navigate(event: KeyboardEvent<HTMLButtonElement>) {
    let next: ModeTab;
    switch (event.key) {
      case 'ArrowLeft':
      case 'ArrowRight':
        next = activeTab === 'gui' ? 'cli' : 'gui';
        break;
      case 'Home':
        next = 'gui';
        break;
      case 'End':
        next = 'cli';
        break;
      default:
        return;
    }
    event.preventDefault();
    setActiveTab(next);
    tabs.current?.querySelector<HTMLButtonElement>(`#app-mode-${next}`)?.focus();
  }

  return (
    <section
      id="modes"
      aria-label={dict.label}
      className="scroll-mt-20 border-b border-[var(--divider)] py-16 sm:py-22"
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-8 lg:flex-row lg:items-end">
          <div data-reveal-react="mask" className="max-w-2xl">
            <div className="mb-3 text-xs font-semibold uppercase tracking-[0.14em]" style={{ color: 'var(--accent-text)' }}>
              {dict.eyebrow}
            </div>
            <h2 className="text-3xl font-semibold tracking-tight sm:text-5xl sm:leading-[1.08]" style={{ color: 'var(--text)' }}>
              {dict.title}
            </h2>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--text-secondary)' }}>
              {dict.subtitle}
            </p>
          </div>
          <div
            ref={tabs}
            role="tablist"
            aria-label={dict.label}
            data-reveal-react="slide"
            style={{ '--reveal-delay': '75ms' } as CSSProperties}
            className="relative grid w-full max-w-[375px] grid-cols-2 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] p-1 lg:w-[375px]"
          >
            <span
              aria-hidden="true"
              className="pointer-events-none absolute inset-y-1 left-1 w-[calc((100%-8px)/2)] rounded-lg bg-[var(--accent)] transition-transform duration-300"
              style={{
                transform: activeTab === 'cli' ? 'translateX(100%)' : undefined,
                transitionTimingFunction: 'var(--ease-spring)',
              }}
            />
            {([
              { id: 'gui', label: dict.tabs.gui.label, Icon: Monitor },
              { id: 'cli', label: dict.tabs.cli.label, Icon: Terminal },
            ] as const).map(({ id, label, Icon }) => (
              <button
                key={id}
                id={`app-mode-${id}`}
                type="button"
                role="tab"
                aria-selected={activeTab === id}
                aria-controls={`app-mode-panel-${id}`}
                tabIndex={activeTab === id ? 0 : -1}
                onClick={() => setActiveTab(id)}
                onKeyDown={navigate}
                className="relative z-10 inline-flex min-h-[42px] cursor-pointer items-center justify-center gap-1.5 rounded-lg px-2 text-xs font-semibold text-[var(--text-secondary)] transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent-text)] aria-selected:text-white md:min-h-0 md:h-9"
              >
                <Icon className="size-3.5 shrink-0" aria-hidden="true" />
                <span>{label}</span>
              </button>
            ))}
          </div>
        </div>

        <div
          data-reveal-react="scale"
          style={{ '--reveal-delay': '130ms' } as CSSProperties}
          className="mt-10 border-t border-[var(--divider)] pt-10"
        >
          <div id="app-mode-panel-gui" role="tabpanel" aria-labelledby="app-mode-gui" hidden={activeTab !== 'gui'}>
            {activeTab === 'gui' && (
              <ProductShowcase
                data={product}
                captureIndex={captureIndex}
                onCaptureSelect={setCaptureIndex}
                basePath={basePath}
              />
            )}
          </div>
          <div id="app-mode-panel-cli" role="tabpanel" aria-labelledby="app-mode-cli" hidden={activeTab !== 'cli'}>
            {activeTab === 'cli' && (
              <PowerShellShowcase
                dict={dict.tabs.cli}
                initialCommandIndex={commandIndex}
                onCommandSelect={setCommandIndex}
                version={release?.version ?? ''}
                sourceBuildUrl={sourceBuildUrl}
              />
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
