import { useState, useEffect, useRef, type CSSProperties } from 'react';
import {
  Download,
  ExternalLink,
  Copy,
  Check,
  ShieldCheck,
  FileText,
  Share2,
  X,
  ChevronDown,
} from 'lucide-react';
import { UiButton } from '@/components/ui';
import type { Dictionary } from '@/i18n/types';
import { checksumCommand, isNewerPrerelease, noteGroups, repository } from '@/lib/release-data';
import { useRelease } from '@/lib/release-client';

interface Props {
  dict: Dictionary['download'];
  locale: 'en' | 'vi';
  requirementsLink: string;
}

export default function DownloadCenter({ dict, locale, requirementsLink }: Props) {
  const { release, prerelease, status } = useRelease();
  const [isWindows, setIsWindows] = useState<boolean | null>(null);
  const [copiedChecksum, setCopiedChecksum] = useState('');
  const [copiedLink, setCopiedLink] = useState(false);
  const [changelogOpen, setChangelogOpen] = useState(false);
  const changelogTriggerRef = useRef<HTMLButtonElement>(null);
  const changelogCloseRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    setIsWindows(/Windows/i.test(navigator.userAgent));
  }, []);

  useEffect(() => {
    if (!changelogOpen) return;
    changelogCloseRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setChangelogOpen(false);
        changelogTriggerRef.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [changelogOpen]);

  const closeChangelog = () => {
    setChangelogOpen(false);
    changelogTriggerRef.current?.focus();
  };

  const copyChecksum = async (command: string) => {
    try {
      await navigator.clipboard.writeText(command);
      setCopiedChecksum(command);
      window.setTimeout(() => setCopiedChecksum(current => current === command ? '' : current), 1600);
    } catch {
      // The command remains selectable when clipboard permission is unavailable.
    }
  };

  const shareOrCopyPageLink = async () => {
    const url = window.location.href.split('#')[0] + '#download';
    try {
      if (typeof navigator.share === 'function') {
        await navigator.share({ title: 'iDock for Windows', url });
        return;
      }
    } catch {
      // Fall back to clipboard copy if share sheet is dismissed.
    }
    try {
      await navigator.clipboard.writeText(url);
      setCopiedLink(true);
      window.setTimeout(() => setCopiedLink(false), 2600);
    } catch {
      // Clipboard unavailable.
    }
  };

  const releaseUrl = release?.url ?? repository.releasesUrl;
  const publishedDate = release
    ? new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(release.date))
    : '';
  const packages = release?.packages.arm64 ? [...dict.packages, dict.arm64Package] : dict.packages;
  const files = packages.flatMap(pkg => {
    const asset = release?.packages[pkg.id];
    return asset ? [asset] : [];
  });
  const notes = release?.notes[locale];
  const sections = noteGroups.flatMap(group => {
    const items = notes?.[group];
    return items?.length ? [{ heading: dict.noteGroups[group], items }] : [];
  });
  const fileNotice = status === 'loading' ? dict.loading : dict.assetMissing;
  const activePrerelease = isNewerPrerelease(prerelease, release) ? prerelease : null;
  const betaAsset =
    activePrerelease?.packages.installer ??
    activePrerelease?.packages.portable ??
    activePrerelease?.packages.exe;
  const betaSize = betaAsset
    ? new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(betaAsset.size / 1_000_000) + ' MB'
    : '';

  return (
    <section
      id="download"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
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
          <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--text-secondary)' }}>
            {dict.subtitle}
          </p>
          <a
            className="mt-2 inline-block text-sm text-[var(--accent-text)] underline underline-offset-4"
            href="#getting-started"
          >
            {requirementsLink}
          </a>
        </div>

        {/* Non-Windows / Mobile Guidance (+ Share/Copy Action) */}
        {isWindows === false && (
          <div className="mt-6 flex flex-wrap items-center gap-3">
            <p className="text-xs font-medium" style={{ color: 'var(--text-secondary)' }}>
              {dict.detectedOsOther}
            </p>
            <UiButton
              size="sm"
              onClick={() => void shareOrCopyPageLink()}
              icon={
                copiedLink ? (
                  <Check className="h-3.5 w-3.5 text-[var(--emerald)]" aria-hidden="true" />
                ) : (
                  <Share2 className="h-3.5 w-3.5 text-[var(--accent-text)]" aria-hidden="true" />
                )
              }
              className="min-h-[38px] rounded-xl px-3 text-xs"
            >
              {copiedLink ? dict.mobileCopiedBtn : dict.mobileShareBtn}
            </UiButton>
          </div>
        )}

        {(status === 'unavailable' || status === 'not-found') && (
          <p role="status" className="mt-4 text-xs" style={{ color: 'var(--amber)' }}>
            {status === 'not-found' ? dict.noRelease : dict.unavailable}
          </p>
        )}

        <div className="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
          {packages.map((pkg, idx) => {
            const matchedAsset = release?.packages[pkg.id];
            const fileSize = matchedAsset
              ? new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(matchedAsset.size / 1_000_000) + ' MB'
              : '';
            const targetHref = matchedAsset?.url ?? releaseUrl;
            const buttonLabel = matchedAsset ? `${dict.downloadBtn} ${release?.tag ?? ''}`.trim() : dict.githubBtn;


            return (
              <div
                key={pkg.id}
                data-reveal-react="slide"
                style={{ '--reveal-delay': `${idx * 45}ms` } as CSSProperties}
                className="flex"
              >
                <div
                  className="flex w-full min-w-0 flex-col justify-between rounded-2xl border bg-[var(--bg-elevated)] p-6 sm:p-7"
                  style={{ borderColor: pkg.recommended ? 'var(--accent-border)' : 'var(--border-strong)' }}
                >
                  <div>
                    <div className="flex items-start justify-between gap-3">
                      <div>
                        <h3 className="text-xl font-semibold tracking-tight" style={{ color: 'var(--text)' }}>
                          {pkg.title}
                        </h3>
                        <p className="mt-1 text-xs" style={{ color: 'var(--text-muted)' }}>
                          {pkg.subtitle}
                        </p>
                      </div>
                      {pkg.recommended && (
                        <span className="inline-flex min-h-6 whitespace-nowrap items-center rounded-full bg-[var(--accent)] px-3 text-[11px] font-semibold text-white">
                          {dict.recommendedTag}
                        </span>
                      )}
                    </div>

                    <div className="mt-4 flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5 font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                      <span>{fileSize || fileNotice}</span>
                    </div>

                    <ul className="mt-5 space-y-2.5">
                      {pkg.bullets.map((b) => (
                        <li
                          key={b}
                          className="flex items-start gap-2.5 text-xs leading-relaxed sm:text-[13px]"
                          style={{ color: 'var(--text-secondary)' }}
                        >
                          <span
                            className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full"
                            style={{ backgroundColor: pkg.recommended ? 'var(--accent-text)' : 'var(--text-muted)' }}
                          />
                          <span>{b}</span>
                        </li>
                      ))}
                    </ul>
                  </div>

                  <div className="mt-8">
                    <a
                      href={targetHref}
                      target="_blank"
                      rel="noopener noreferrer"
                      className={`inline-flex min-h-11 w-full items-center justify-center gap-2 rounded-xl px-3 text-center text-sm font-semibold ${
                        pkg.recommended
                          ? 'bg-[var(--accent)] text-white hover:bg-[var(--accent-hover)]'
                          : 'border border-[var(--border-strong)] bg-[var(--bg-surface)] hover:border-[var(--accent)]'
                      }`}
                    >
                      {matchedAsset ? <Download size={16} aria-hidden="true" /> : <ExternalLink size={16} aria-hidden="true" />}
                      {buttonLabel}
                    </a>
                  </div>
                </div>
              </div>
            );
          })}
        </div>

        {/* Secondary Beta preview callout (shown automatically when a newer GitHub prerelease exists) */}
        {activePrerelease && (
          <div
            className="mt-6 flex flex-col gap-4 rounded-2xl border bg-[var(--bg-elevated)] px-5 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6"
            style={{ borderColor: 'var(--border-strong)' }}
          >
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className="inline-flex min-h-5 items-center rounded-full border px-2.5 text-[11px] font-semibold"
                  style={{
                    color: 'var(--amber)',
                    borderColor: 'color-mix(in srgb, var(--amber) 35%, transparent)',
                    backgroundColor: 'color-mix(in srgb, var(--amber) 10%, transparent)',
                  }}
                >
                  {dict.beta.badge}
                </span>
                <span className="font-mono text-xs font-semibold" style={{ color: 'var(--text)' }}>
                  {activePrerelease.tag}
                </span>
                {betaSize && (
                  <span className="font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                    · {betaSize}
                  </span>
                )}
              </div>
              <h3 className="mt-1.5 text-sm font-semibold" style={{ color: 'var(--text)' }}>
                {dict.beta.title}
              </h3>
              <p className="mt-0.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {dict.beta.description}
              </p>
            </div>

            <div className="flex shrink-0 flex-wrap items-center gap-3">
              <a
                href={betaAsset?.url ?? activePrerelease.url}
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex min-h-10 items-center justify-center gap-1.5 rounded-xl border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-xs font-semibold hover:border-[var(--accent)]"
                style={{ color: 'var(--text)' }}
              >
                {betaAsset ? <Download size={14} aria-hidden="true" /> : <ExternalLink size={14} aria-hidden="true" />}
                <span>{dict.beta.downloadBtn}</span>
              </a>
              <a
                href={activePrerelease.url}
                target="_blank"
                rel="noopener noreferrer"
                className="link-underline inline-flex items-center gap-1 text-xs font-semibold"
                style={{ color: 'var(--accent-text)' }}
              >
                <span>{dict.beta.notesBtn}</span>
                <ExternalLink size={13} aria-hidden="true" />
              </a>
            </div>
          </div>
        )}

        {/* Level 2 / 3 Progressive Disclosure: SHA-256 Verification + What's New */}
        <details
          id="whats-new"
          className="group mt-12 scroll-mt-24 border-t pt-8"
          style={{ borderColor: 'var(--divider)' }}
        >
          <summary
            className="inline-flex cursor-pointer list-none items-center gap-2 rounded-lg text-sm font-semibold select-none hover:opacity-80 [&::-webkit-details-marker]:hidden"
            style={{ color: 'var(--accent-text)' }}
          >
            <span>
              {dict.advancedToggle}
              {release?.tag && <span className="ml-1.5 font-mono text-xs">({release.tag})</span>}
            </span>
            <ChevronDown className="h-4 w-4 transition-transform group-open:rotate-180" aria-hidden="true" />
          </summary>

          <div className="mt-8 grid grid-cols-1 gap-10 lg:grid-cols-12 lg:gap-12">
            {/* SHA-256 Verification */}
            <div className="lg:col-span-6">
              <div className="flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
                <ShieldCheck className="h-4 w-4" style={{ color: 'var(--emerald)' }} aria-hidden="true" />
                <span>{dict.checksumTitle}</span>
              </div>
              <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {dict.checksumSub}
              </p>
              <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-muted)' }}>
                {dict.smartScreenNote}
              </p>

              {!files.length && (
                <p className="mt-4 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {status === 'loading' ? dict.loading : dict.checksumMissing}
                </p>
              )}
              {files.map(file => {
                const command = checksumCommand(file.name);
                return (
                  <div key={file.name} className="mt-4">
                    <p className="break-all text-xs" style={{ color: 'var(--text-secondary)' }}>{file.name}</p>
                    <div className="dark-code-surface mt-1.5 flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-[#0b0e14] px-4 py-3">
                      <code className="overflow-x-auto text-[11px] text-sky-300">{command}</code>
                      <UiButton
                        size="sm"
                        aria-label={copiedChecksum === command ? dict.copiedBtn : dict.copyChecksumBtn}
                        onClick={() => void copyChecksum(command)}
                        icon={
                          copiedChecksum === command ? (
                            <Check className="h-3.5 w-3.5 text-[#34d366]" aria-hidden="true" />
                          ) : (
                            <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                          )
                        }
                        className="h-8 rounded-lg px-2.5 font-mono text-[11px] text-slate-200"
                      >
                        {copiedChecksum === command ? dict.copiedBtn : dict.copyChecksumBtn}
                      </UiButton>
                    </div>
                    <p className="mt-1.5 break-all font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                      {file.sha256 ?? (file.checksumConflict ? dict.checksumConflict : dict.checksumMissing)}
                    </p>
                  </div>
                );
              })}

              <div className="mt-4">
                <a
                  href={repository.releasesUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="link-underline inline-flex items-center gap-1.5 text-xs font-semibold"
                  style={{ color: 'var(--accent-text)' }}
                >
                  <span>{dict.allReleasesBtn}</span>
                  <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
                </a>
              </div>
            </div>

            {/* What's New Summary */}
            <div className="lg:col-span-6 lg:border-l lg:pl-12" style={{ borderColor: 'var(--divider)' }}>
              <div className="flex items-center justify-between gap-3">
                <div className="flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
                  <FileText className="h-4 w-4" style={{ color: 'var(--accent-text)' }} aria-hidden="true" />
                  <span>
                    {dict.changelogTitle}{release?.tag && <> · <span className="font-mono">{release.tag}</span></>}
                  </span>
                </div>
                {sections.length > 0 ? (
                  <button
                    ref={changelogTriggerRef}
                    type="button"
                    onClick={() => setChangelogOpen(true)}
                    className="link-underline cursor-pointer text-xs font-semibold"
                    style={{ color: 'var(--accent-text)' }}
                  >
                    {dict.viewFullChangelog}
                  </button>
                ) : (
                  <a
                    href={releaseUrl}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="link-underline text-xs font-semibold"
                    style={{ color: 'var(--accent-text)' }}
                  >
                    {dict.githubBtn}
                  </a>
                )}
              </div>

              <div className="mt-4 space-y-3 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {!sections.length && <p>{status === 'loading' ? dict.loading : dict.notesEmpty}</p>}
                {sections.map((sec) => (
                  <div key={sec.heading}>
                    <div className="text-xs font-semibold" style={{ color: 'var(--text)' }}>
                      {sec.heading}
                    </div>
                    <ul className="mt-1 space-y-1.5">
                      {sec.items.slice(0, 3).map((item) => (
                        <li key={item} className="flex items-start gap-2">
                          <span className="mt-1.5 h-1 w-1 shrink-0 rounded-full" style={{ backgroundColor: 'var(--text-muted)' }} aria-hidden="true" />
                          <span>{item}</span>
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </details>
      </div>

      {/* Full Changelog Modal */}
      {changelogOpen && release && (
        <div
          className="modal-backdrop-enter fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
          role="dialog"
          aria-modal="true"
          aria-labelledby="changelog-modal-title"
          onClick={closeChangelog}
        >
          <div
            className="modal-panel-enter max-h-[85vh] w-full max-w-2xl overflow-hidden rounded-2xl border shadow-2xl"
            style={{
              borderColor: 'var(--border-strong)',
              backgroundColor: 'var(--bg-elevated)',
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <div
              className="flex items-center justify-between border-b px-6 py-4"
              style={{ borderColor: 'var(--divider)' }}
            >
              <h3 id="changelog-modal-title" className="text-lg font-semibold" style={{ color: 'var(--text)' }}>
                {dict.changelogModalTitle}
              </h3>
              <UiButton
                ref={changelogCloseRef}
                size="sm"
                onClick={closeChangelog}
                aria-label={dict.closeBtn}
                className="h-9 w-9 shrink-0 rounded-xl px-0"
              >
                <X className="h-4 w-4" aria-hidden="true" />
              </UiButton>
            </div>

            <div className="thin-scrollbar max-h-[68vh] space-y-6 overflow-y-auto p-6">
              <div
                className="border-b pb-5 last:border-b-0 last:pb-0"
                style={{ borderColor: 'var(--divider)' }}
              >
                <div className="flex items-center gap-2.5">
                  <span className="font-mono text-sm font-semibold" style={{ color: 'var(--accent-text)' }}>
                    {release.tag}
                  </span>
                  <span className="font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                    {publishedDate}
                  </span>
                </div>
                <div className="mt-4 space-y-4">
                  {sections.map((sec) => (
                    <div key={sec.heading}>
                      <div className="text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--accent-text)' }}>
                        {sec.heading}
                      </div>
                      <ul className="mt-2 space-y-2 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--text-secondary)' }}>
                        {sec.items.map((item) => (
                          <li key={item} className="flex items-start gap-2">
                            <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: 'var(--text-muted)' }} aria-hidden="true" />
                            <span>{item}</span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </div>
              </div>
              <a
                href={releaseUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="link-underline inline-flex items-center gap-1.5 text-xs font-semibold"
                style={{ color: 'var(--accent-text)' }}
              >
                <span>{dict.githubBtn}</span>
                <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
              </a>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
