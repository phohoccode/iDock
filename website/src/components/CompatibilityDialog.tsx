import { useEffect, type RefObject } from 'react';
import { Check, ChevronDown, Info, Minus, X } from 'lucide-react';
import { UiButton } from '@/components/ui';
import type { Compatibility } from '@/lib/compatibility';
import { useRelease } from '@/lib/release-client';

interface Props {
  compatibility: Compatibility;
  dialogRef: RefObject<HTMLDialogElement | null>;
  autoOpen?: boolean;
}

const statusIcons = {
  yes: { Icon: Check, color: 'var(--emerald)' },
  no: { Icon: Minus, color: 'var(--text-muted)' },
  limited: { Icon: Info, color: 'var(--accent-text)' },
};

export default function CompatibilityDialog({ compatibility, dialogRef, autoOpen = false }: Props) {
  const { release } = useRelease();

  useEffect(() => {
    if (autoOpen && dialogRef.current && !dialogRef.current.open) {
      dialogRef.current.showModal();
    }
  }, [autoOpen, dialogRef]);
  return (
    <dialog
      ref={dialogRef}
      id="compatibility-dialog"
      aria-labelledby="compatibility-title"
      aria-describedby="compatibility-description"
      className="modal-panel-enter m-auto w-[calc(100%-1.5rem)] max-w-5xl overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text)] shadow-[var(--shadow-window)] backdrop:bg-black/65 sm:w-[calc(100%-3rem)] sm:rounded-3xl"
      onClick={(event) => {
        if (event.target === event.currentTarget) event.currentTarget.close();
      }}
    >
      <div className="flex max-h-[calc(100dvh-1.5rem)] flex-col sm:max-h-[calc(100dvh-3rem)]">
        <header className="flex shrink-0 items-start justify-between gap-3 border-b border-[var(--divider)] px-4 py-4 sm:px-7 sm:py-5">
          <div>
            <h3 id="compatibility-title" className="text-xl font-semibold tracking-tight sm:text-2xl">
              {compatibility.title}
            </h3>
            <p id="compatibility-description" className="mt-1 text-sm leading-relaxed text-[var(--text-secondary)]">
              {compatibility.subtitle}
            </p>
          </div>
          <UiButton
            size="sm"
            aria-label={compatibility.close}
            onClick={() => dialogRef.current?.close()}
            className="h-10 w-10 shrink-0 rounded-xl px-0"
          >
            <X className="size-4.5" aria-hidden="true" />
          </UiButton>
        </header>

        <div className="thin-scrollbar min-h-0 overflow-y-auto overscroll-contain px-4 py-4 sm:px-7 sm:py-5">
          <a
            className="text-sm font-medium text-[var(--accent-text)] hover:underline"
            href={release?.url ?? compatibility.releaseUrl}
          >
            {compatibility.releaseLabel}{release && ' ' + release.tag}
          </a>
          <p className="mt-2 text-xs text-[var(--text-muted)] md:hidden">{compatibility.scrollHint}</p>

          <div
            role="region"
            aria-label={compatibility.feature}
            tabIndex={0}
            className="thin-scrollbar mt-3 overflow-x-auto overscroll-x-contain rounded-xl border border-[var(--border)] focus-visible:outline-2 focus-visible:outline-[var(--accent-text)]"
          >
            <table className="w-full min-w-[52rem] table-fixed border-separate border-spacing-0 text-left text-sm">
              <thead className="bg-[var(--bg-surface)]">
                <tr>
                  <th scope="col" className="sticky left-0 z-10 w-[8rem] border-b border-r border-[var(--divider)] bg-[var(--bg-surface)] px-3 py-3 align-top font-semibold md:w-[19%] md:px-4">
                    {compatibility.feature}
                  </th>
                  {compatibility.modes.map((mode) => {
                    const isPrimary = mode.id === 'coredevice' || mode.id === 'android';
                    return (
                      <th
                        key={mode.id}
                        scope="col"
                        className={`border-b border-[var(--divider)] px-3 py-3 align-top md:px-4 ${isPrimary ? 'bg-[var(--accent-soft)]' : ''}`}
                      >
                        <span className="block font-semibold">{mode.title}</span>
                        <span className="mt-1 block text-xs font-normal leading-snug text-[var(--text-secondary)]">{mode.detail}</span>
                        {mode.id === 'coredevice' && (
                          <span className="mt-1.5 block text-xs font-semibold leading-snug text-[var(--accent-text)]">
                            {compatibility.recommended}
                          </span>
                        )}
                        {mode.id === 'android' && (
                          <span className="mt-1.5 block text-xs font-semibold leading-snug text-[var(--emerald)]">
                            {compatibility.recommendedAndroid}
                          </span>
                        )}
                      </th>
                    );
                  })}
                </tr>
              </thead>
              <tbody>
                {compatibility.rows.map((row) => (
                  <tr key={row.id} className="group hover:bg-[var(--bg-subtle)]">
                    <th scope="row" className="sticky left-0 z-10 border-b border-r border-[var(--divider)] bg-[var(--bg-elevated)] px-3 py-2.5 font-medium group-last:border-b-0 md:px-4">
                      {row.label}
                    </th>
                    {row.cells.map(({ status, text }, index) => {
                      const icon = status && statusIcons[status];
                      const modeId = compatibility.modes[index].id;
                      const highlighted = modeId === 'coredevice' || modeId === 'android';

                      return (
                        <td key={modeId} className={`border-b border-[var(--divider)] px-3 py-2.5 text-[var(--text-secondary)] group-last:border-b-0 md:px-4 ${highlighted ? 'bg-[var(--accent-soft)]' : ''}`}>
                          <span className="flex items-start gap-2">
                            {icon && <icon.Icon className="mt-0.5 size-4 shrink-0" style={{ color: icon.color }} aria-hidden="true" />}
                            {status && <span className="sr-only">{compatibility.status[status]} </span>}
                            {text && <span className="leading-snug">{text}</span>}
                          </span>
                        </td>
                      );
                    })}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <ul className="mt-3 flex flex-wrap gap-x-4 gap-y-2 text-xs text-[var(--text-secondary)]">
            {(Object.keys(statusIcons) as (keyof typeof statusIcons)[]).map((status) => {
              const { Icon, color } = statusIcons[status];

              return (
                <li key={status} className="flex items-center gap-1.5">
                  <Icon className="size-4 shrink-0" style={{ color }} aria-hidden="true" />
                  {compatibility.status[status]}
                </li>
              );
            })}
          </ul>

          <details className="group mt-5 rounded-xl border border-[var(--border)]">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-3 rounded-xl px-4 py-3 text-sm font-semibold hover:bg-[var(--bg-subtle)] [&::-webkit-details-marker]:hidden">
              {compatibility.detailsTitle}
              <ChevronDown className="size-4 shrink-0 text-[var(--text-muted)] transition-transform group-open:rotate-180" aria-hidden="true" />
            </summary>
            <div className="space-y-4 border-t border-[var(--divider)] px-4 py-4 text-sm">
              {compatibility.details.map((detail) => (
                <section key={detail.title}>
                  <h4 className="font-semibold">{detail.title}</h4>
                  <p className="mt-1 leading-relaxed text-[var(--text-secondary)]">{detail.detail}</p>
                  {detail.links?.map((link) => (
                    <a key={link.href} className="mt-1 inline-block text-[var(--accent-text)] underline underline-offset-4" href={link.href}>
                      {link.label}
                    </a>
                  ))}
                </section>
              ))}
            </div>
          </details>
        </div>
      </div>
    </dialog>
  );
}
