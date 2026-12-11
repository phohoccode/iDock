import { useRef, type CSSProperties } from 'react';
import { Table2, Keyboard } from 'lucide-react';
import type { Dictionary } from '@/i18n/types';
import type { Compatibility } from '@/lib/compatibility';
import { useSectionReveal } from '@/lib/useSectionReveal';
import CompatibilityDialog from './CompatibilityDialog';

interface Props {
  dict: Dictionary['gettingStarted'];
  compatibility: Compatibility;
}

export default function GettingStarted({ dict, compatibility }: Props) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const { ref: sectionRef, revealClass } = useSectionReveal<HTMLElement>();

  return (
    <section
      ref={sectionRef}
      id="getting-started"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <div data-reveal-react="mask" className={`max-w-2xl ${revealClass}`}>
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

          <button
            type="button"
            aria-haspopup="dialog"
            aria-controls="compatibility-dialog"
            onClick={() => dialogRef.current?.showModal()}
            data-reveal-react="slide"
            className={`btn-press inline-flex min-h-[44px] shrink-0 cursor-pointer items-center gap-2 self-start rounded-xl border px-4 text-xs font-semibold hover:bg-[var(--bg-subtle)] md:min-h-0 md:h-10 md:self-auto ${revealClass}`}
            style={{ '--reveal-delay': '70ms', borderColor: 'var(--border-strong)', color: 'var(--text)' } as CSSProperties}
          >
            <Table2 className="h-4 w-4" style={{ color: 'var(--accent-text)' }} />
            <span>{compatibility.compare}</span>
          </button>
        </div>

        {/* Open Inline Requirements Strip (ZERO requirement cards!) */}
        <div className="mt-12 border-t pt-8" style={{ borderColor: 'var(--divider)' }}>
          <h3
            data-reveal-react="slide"
            className={`mb-8 text-xs font-semibold uppercase tracking-[0.14em] ${revealClass}`}
            style={{ '--reveal-delay': '90ms', color: 'var(--text-muted)' } as CSSProperties}
          >
            {dict.requirementsTitle}
          </h3>
          <div className="grid grid-cols-1 gap-8 sm:grid-cols-2 lg:grid-cols-4">
            {compatibility.requirements.map((req, idx) => (
              <div
                key={req.title}
                data-reveal-react="slide"
                className={`${idx > 0 ? 'lg:border-l lg:pl-6' : ''} ${revealClass}`}
                style={{
                  '--reveal-delay': `${110 + idx * 60}ms`,
                  ...(idx > 0 ? { borderColor: 'var(--divider)' } : {}),
                } as CSSProperties}
              >
                <div className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--accent-text)' }}>
                  {req.badge}
                </div>
                <h4 className="mt-2 text-base font-semibold" style={{ color: 'var(--text)' }}>
                  {req.title}
                </h4>
                <p className="mt-1.5 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--text-secondary)' }}>
                  {req.detail}
                </p>
              </div>
            ))}
          </div>
        </div>

        {/* Open Two-Column Setup Guides (ZERO path cards!) */}
        <div
          className="mt-12 grid grid-cols-1 gap-10 border-t pt-10 lg:grid-cols-2 lg:gap-14"
          style={{ borderColor: 'var(--divider)' }}
        >
          {compatibility.guides.map((pathItem, pIdx) => (
            <div
              key={pathItem.id}
              data-reveal-react="slide"
              className={`${pIdx === 1 ? 'lg:border-l lg:pl-14' : ''} ${revealClass}`}
              style={{
                '--reveal-delay': `${140 + pIdx * 80}ms`,
                ...(pIdx === 1 ? { borderColor: 'var(--divider)' } : {}),
              } as CSSProperties}
            >
              <div
                className="text-xs font-semibold uppercase tracking-[0.12em]"
                style={{ color: pathItem.id === 'coredevice' ? 'var(--accent-text)' : 'var(--emerald)' }}
              >
                {pathItem.badge}
              </div>
              <h3 className="mt-2.5 text-2xl font-semibold tracking-tight" style={{ color: 'var(--text)' }}>
                {pathItem.title}
              </h3>
              <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {pathItem.detail}
              </p>

              <ol className="mt-8 space-y-6">
                {pathItem.steps.map((step, idx) => (
                  <li key={step.title} className="flex gap-4">
                    <span
                      className="font-mono text-sm font-semibold tabular-nums"
                      style={{ color: 'var(--accent-text)' }}
                    >
                      0{idx + 1}
                    </span>
                    <div>
                      <div className="text-sm font-semibold" style={{ color: 'var(--text)' }}>
                        {step.title}
                      </div>
                      <p className="mt-1 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--text-secondary)' }}>
                        {step.detail}
                      </p>
                    </div>
                  </li>
                ))}
              </ol>
            </div>
          ))}
        </div>

        {/* Open Inline Keyboard Shortcuts List (ZERO mini shortcut boxes!) */}
        <div className="mt-12 border-t pt-8" style={{ borderColor: 'var(--divider)' }}>
          <div className="mb-6 flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
            <Keyboard className="h-4 w-4" style={{ color: 'var(--accent-text)' }} />
            <span>{dict.shortcutsTitle}</span>
          </div>
          <div className="grid grid-cols-1 gap-x-10 sm:grid-cols-2 lg:grid-cols-4">
            {dict.shortcuts.map((sc) => (
              <div
                key={sc.keys}
                className="flex items-center justify-between gap-3 border-b py-3"
                style={{ borderColor: 'var(--divider)' }}
              >
                <span className="text-xs" style={{ color: 'var(--text-secondary)' }}>
                  {sc.action}
                </span>
                <kbd
                  className="shrink-0 font-mono text-[11px] font-medium"
                  style={{ color: 'var(--text)' }}
                >
                  {sc.keys}
                </kbd>
              </div>
            ))}
          </div>
        </div>
      </div>

      <CompatibilityDialog compatibility={compatibility} dialogRef={dialogRef} />
    </section>
  );
}
