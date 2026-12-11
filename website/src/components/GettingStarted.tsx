import { useState, useEffect } from 'react';
import { X, Table2, Keyboard } from 'lucide-react';
import type { Dictionary } from '@/i18n/types';

interface Props {
  dict: Dictionary['gettingStarted'];
}

export default function GettingStarted({ dict }: Props) {
  const [compatOpen, setCompatOpen] = useState(false);

  useEffect(() => {
    if (!compatOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setCompatOpen(false);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [compatOpen]);

  return (
    <section
      id="getting-started"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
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

          <button
            type="button"
            onClick={() => setCompatOpen(true)}
            className="btn-press inline-flex h-10 shrink-0 cursor-pointer items-center gap-2 self-start rounded-xl border px-4 text-xs font-semibold hover:bg-[var(--bg-subtle)] md:self-auto"
            style={{ borderColor: 'var(--border-strong)', color: 'var(--text)' }}
          >
            <Table2 className="h-4 w-4" style={{ color: 'var(--accent-text)' }} />
            <span>{dict.compatBtn}</span>
          </button>
        </div>

        {/* Open Inline Requirements Strip (ZERO requirement cards!) */}
        <div className="mt-12 border-t pt-8" style={{ borderColor: 'var(--divider)' }}>
          <h3
            className="mb-8 text-xs font-semibold uppercase tracking-[0.14em]"
            style={{ color: 'var(--text-muted)' }}
          >
            {dict.requirementsTitle}
          </h3>
          <div className="grid grid-cols-1 gap-8 sm:grid-cols-2 lg:grid-cols-4">
            {dict.requirements.map((req, idx) => (
              <div
                key={req.title}
                className={idx > 0 ? 'lg:border-l lg:pl-6' : ''}
                style={idx > 0 ? { borderColor: 'var(--divider)' } : undefined}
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
          {dict.paths.map((pathItem, pIdx) => (
            <div
              key={pathItem.id}
              className={pIdx === 1 ? 'lg:border-l lg:pl-14' : ''}
              style={pIdx === 1 ? { borderColor: 'var(--divider)' } : undefined}
            >
              <div
                className="text-xs font-semibold uppercase tracking-[0.12em]"
                style={{ color: pathItem.id === 'zerowda' ? 'var(--accent-text)' : 'var(--emerald)' }}
              >
                {pathItem.badge}
              </div>
              <h3 className="mt-2.5 text-2xl font-semibold tracking-tight" style={{ color: 'var(--text)' }}>
                {pathItem.title}
              </h3>
              <p className="mt-2 text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {pathItem.subtitle}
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

      {/* Compatibility Matrix Modal (Functional Dialog with Smooth Entrance) */}
      {compatOpen && (
        <div
          className="modal-backdrop-enter fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
          role="dialog"
          aria-modal="true"
          aria-labelledby="compat-modal-title"
          onClick={() => setCompatOpen(false)}
        >
          <div
            className="modal-panel-enter max-h-[86vh] w-full max-w-4xl overflow-hidden rounded-2xl border shadow-2xl"
            style={{
              borderColor: 'var(--border-strong)',
              backgroundColor: 'var(--bg-elevated)',
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <div
              className="flex items-start justify-between gap-4 border-b px-6 py-4"
              style={{ borderColor: 'var(--divider)' }}
            >
              <div>
                <h3 id="compat-modal-title" className="text-lg font-semibold" style={{ color: 'var(--text)' }}>
                  {dict.compatModalTitle}
                </h3>
                <p className="mt-0.5 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {dict.compatModalSub}
                </p>
              </div>
              <button
                type="button"
                onClick={() => setCompatOpen(false)}
                aria-label={dict.compatClose}
                className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg hover:bg-[var(--bg-subtle)]"
                style={{ color: 'var(--text-secondary)' }}
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="max-h-[66vh] overflow-auto p-6">
              <table className="w-full min-w-[680px] border-collapse text-left text-xs">
                <thead>
                  <tr
                    className="border-b text-[11px] font-semibold uppercase tracking-wider"
                    style={{ borderColor: 'var(--border-strong)', color: 'var(--text-muted)' }}
                  >
                    {dict.compatColumns.map((col) => (
                      <th key={col} className="px-3.5 py-3 font-semibold">
                        {col}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody className="divide-y" style={{ borderColor: 'var(--divider)' }}>
                  {dict.compatRows.map((row) => (
                    <tr key={row[0]} style={{ borderColor: 'var(--divider)' }}>
                      <td className="px-3.5 py-3.5 font-semibold" style={{ color: 'var(--text)' }}>
                        {row[0]}
                      </td>
                      <td className="px-3.5 py-3.5 font-mono text-[11px]" style={{ color: 'var(--accent-text)' }}>
                        {row[1]}
                      </td>
                      <td className="px-3.5 py-3.5" style={{ color: 'var(--text-secondary)' }}>
                        {row[2]}
                      </td>
                      <td className="px-3.5 py-3.5" style={{ color: 'var(--text-secondary)' }}>
                        {row[3]}
                      </td>
                      <td className="px-3.5 py-3.5" style={{ color: 'var(--text-secondary)' }}>
                        {row[4]}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>

              <p className="mt-6 text-xs leading-relaxed" style={{ color: 'var(--text-muted)' }}>
                {dict.compatFootnote}
              </p>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
