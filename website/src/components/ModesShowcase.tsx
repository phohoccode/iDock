import { lazy, Suspense, useEffect, useState, type CSSProperties } from 'react';
import { Monitor, Terminal } from 'lucide-react';
import { UiTabs } from '@/components/ui';
import type { Dictionary } from '@/i18n/types';
import type { ProductShowcaseData } from '@/lib/product-showcase';
import { useRelease } from '@/lib/release-client';
import ProductShowcase from './ProductShowcase';

const PowerShellShowcase = lazy(() => import('./PowerShellShowcase'));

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
            data-reveal-react="slide"
            style={{ '--reveal-delay': '75ms' } as CSSProperties}
            className="w-full max-w-[390px] lg:w-auto"
          >
            <UiTabs<ModeTab>
              className="w-full [&_button]:flex-1 max-sm:[&_button]:gap-1.5 max-sm:[&_button]:px-2 max-sm:[&_button]:text-xs"
              aria-label={dict.label}
              value={activeTab}
              onValueChange={setActiveTab}
              size="lg"
              options={[
                { value: 'gui', label: dict.tabs.gui.label, icon: <Monitor className="size-4" aria-hidden="true" /> },
                { value: 'cli', label: dict.tabs.cli.label, icon: <Terminal className="size-4" aria-hidden="true" /> },
              ]}
            />
          </div>
        </div>

        <div
          data-reveal-react="scale"
          style={{ '--reveal-delay': '130ms' } as CSSProperties}
          className="mt-10 border-t border-[var(--divider)] pt-10"
        >
          <div id="app-mode-panel-gui" role="tabpanel" aria-label={dict.tabs.gui.label} hidden={activeTab !== 'gui'}>
            {activeTab === 'gui' && (
              <ProductShowcase
                data={product}
                captureIndex={captureIndex}
                onCaptureSelect={setCaptureIndex}
                basePath={basePath}
              />
            )}
          </div>
          <div id="app-mode-panel-cli" role="tabpanel" aria-label={dict.tabs.cli.label} hidden={activeTab !== 'cli'}>
            {activeTab === 'cli' && (
              <Suspense fallback={null}>
                <PowerShellShowcase
                  dict={dict.tabs.cli}
                  initialCommandIndex={commandIndex}
                  onCommandSelect={setCommandIndex}
                  version={release?.version ?? ''}
                  sourceBuildUrl={sourceBuildUrl}
                />
              </Suspense>
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
