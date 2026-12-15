import { useRef, useState, type CSSProperties } from 'react';
import {
  ChevronDown,
  Keyboard,
  Laptop,
  ShieldCheck,
  Smartphone,
  Table2,
  Volume2,
} from 'lucide-react';
import type { Dictionary } from '@/i18n/types';
import type { Compatibility } from '@/lib/compatibility';
import CompatibilityDialog from './CompatibilityDialog';

interface Props {
  dict: Dictionary['gettingStarted'];
  compatibility: Compatibility;
}

const reqIcons = [Laptop, Smartphone, ShieldCheck, Volume2];

export default function GettingStarted({ dict, compatibility }: Props) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [selectedGuideId, setSelectedGuideId] = useState<'coredevice' | 'airplay'>('coredevice');

  const orderedGuides = [
    compatibility.guides.find((g) => g.id === 'coredevice'),
    compatibility.guides.find((g) => g.id === 'airplay'),
  ].filter((g): g is Compatibility['guides'][number] => Boolean(g));

  const activeGuide = orderedGuides.find((g) => g.id === selectedGuideId) ?? orderedGuides[0];

  return (
    <section
      id="getting-started"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <div data-reveal-react="mask" className="max-w-2xl">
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
            <p className="mt-3 text-sm leading-relaxed sm:text-base" style={{ color: 'var(--text-secondary)' }}>
              {dict.subtitle}
            </p>
          </div>

          <button
            type="button"
            aria-haspopup="dialog"
            aria-controls="compatibility-dialog"
            onClick={() => dialogRef.current?.showModal()}
            data-reveal-react="slide"
            className="btn-press inline-flex min-h-[44px] shrink-0 cursor-pointer items-center gap-2 self-start rounded-xl border px-4 text-xs font-semibold hover:bg-[var(--bg-subtle)] md:min-h-0 md:h-10 md:self-auto"
            style={{ '--reveal-delay': '45ms', borderColor: 'var(--border-strong)', color: 'var(--text)' } as CSSProperties}
          >
            <Table2 className="h-4 w-4" style={{ color: 'var(--accent-text)' }} aria-hidden="true" />
            <span>{compatibility.compare}</span>
          </button>
        </div>

        {/* Compact Visual Requirements Strip (4 Scannable Columns with Icons) */}
        <div className="mt-10 border-t pt-8" style={{ borderColor: 'var(--divider)' }}>
          <h3
            className="mb-6 text-xs font-semibold uppercase tracking-[0.14em]"
            style={{ color: 'var(--text-muted)' }}
          >
            {dict.requirementsTitle}
          </h3>
          <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-4">
            {compatibility.requirements.map((req, idx) => {
              const Icon = reqIcons[idx % reqIcons.length];
              return (
                <div
                  key={req.title}
                  className={idx > 0 ? 'lg:border-l lg:pl-6' : ''}
                  style={idx > 0 ? { borderColor: 'var(--divider)' } : undefined}
                >
                  <div className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--accent-text)' }}>
                    <Icon className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                    <span>{req.badge}</span>
                  </div>
                  <h4 className="mt-2 text-sm font-semibold sm:text-base" style={{ color: 'var(--text)' }}>
                    {req.title}
                  </h4>
                  <p className="mt-1 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                    {req.detail}
                  </p>
                </div>
              );
            })}
          </div>
        </div>

        {/* Interactive Tabbed 3-Step Setup (Choose Your Path — Cuts Cognitive Load in Half) */}
        <div className="mt-10 border-t pt-8" style={{ borderColor: 'var(--divider)' }}>
          <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
            <div
              role="tablist"
              aria-label={dict.setupTabsLabel}
              className="inline-grid w-full grid-cols-2 rounded-xl border p-1 sm:w-auto"
              style={{ borderColor: 'var(--border)', backgroundColor: 'var(--bg-subtle)' }}
            >
              {orderedGuides.map((guide) => {
                const active = guide.id === activeGuide.id;
                return (
                  <button
                    key={guide.id}
                    type="button"
                    role="tab"
                    id={`setup-tab-${guide.id}`}
                    aria-selected={active}
                    aria-controls={`setup-panel-${guide.id}`}
                    onClick={() => setSelectedGuideId(guide.id)}
                    className="min-h-[40px] cursor-pointer rounded-lg px-3.5 text-xs font-semibold transition-colors sm:min-h-0 sm:h-9"
                    style={{
                      backgroundColor: active ? 'var(--accent)' : 'transparent',
                      color: active ? '#ffffff' : 'var(--text-secondary)',
                    }}
                  >
                    {guide.badge}
                  </button>
                );
              })}
            </div>
          </div>

          <div
            id={`setup-panel-${activeGuide.id}`}
            role="tabpanel"
            aria-labelledby={`setup-tab-${activeGuide.id}`}
            className="mt-7"
          >
            <ol className="grid grid-cols-1 gap-6 md:grid-cols-3 md:gap-8">
              {activeGuide.steps.map((step, idx) => (
                <li
                  key={step.title}
                  className={idx > 0 ? 'border-t pt-5 md:border-t-0 md:border-l md:pt-0 md:pl-8' : ''}
                  style={idx > 0 ? { borderColor: 'var(--divider)' } : undefined}
                >
                  <div className="flex items-center gap-2.5">
                    <span
                      className="inline-flex h-6 w-6 items-center justify-center rounded-full font-mono text-[11px] font-semibold"
                      style={{
                        backgroundColor: 'var(--accent-soft)',
                        color: 'var(--accent-text)',
                      }}
                    >
                      0{idx + 1}
                    </span>
                    <span className="text-sm font-semibold" style={{ color: 'var(--text)' }}>
                      {step.title}
                    </span>
                  </div>
                  <p className="mt-2.5 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--text-secondary)' }}>
                    {step.detail}
                  </p>
                </li>
              ))}
            </ol>
          </div>
        </div>

        {/* Level 2 Progressive Disclosure: Handy Keyboard Shortcuts */}
        <details className="group mt-10 border-t pt-6" style={{ borderColor: 'var(--divider)' }}>
          <summary
            className="inline-flex cursor-pointer list-none items-center gap-2 rounded-lg text-xs font-semibold select-none hover:opacity-80 sm:text-sm [&::-webkit-details-marker]:hidden"
            style={{ color: 'var(--accent-text)' }}
          >
            <Keyboard className="h-4 w-4" aria-hidden="true" />
            <span>{dict.shortcutsToggle}</span>
            <ChevronDown className="h-4 w-4 transition-transform group-open:rotate-180" aria-hidden="true" />
          </summary>

          <div className="mt-6 grid grid-cols-1 gap-x-10 sm:grid-cols-2 lg:grid-cols-3">
            {dict.shortcuts.map((sc) => (
              <div
                key={sc.keys}
                className="flex items-center justify-between gap-3 border-b py-2.5"
                style={{ borderColor: 'var(--divider)' }}
              >
                <span className="text-xs" style={{ color: 'var(--text-secondary)' }}>
                  {sc.action}
                </span>
                <kbd className="shrink-0 font-mono text-[11px] font-medium" style={{ color: 'var(--text)' }}>
                  {sc.keys}
                </kbd>
              </div>
            ))}
          </div>
        </details>
      </div>

      <CompatibilityDialog compatibility={compatibility} dialogRef={dialogRef} />
    </section>
  );
}
