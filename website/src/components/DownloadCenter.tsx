import { useState, useEffect, useRef } from 'react';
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
  Package,
} from 'lucide-react';
import type { Dictionary } from '@/i18n/types';
import { checksumCommand, noteGroups, repository } from '@/lib/release-data';
import { useRelease } from '@/lib/release-client';

interface Props {
  dict: Dictionary['download'];
  locale: 'en' | 'vi';
  requirementsLink: string;
}

export default function DownloadCenter({ dict, locale, requirementsLink }: Props) {
  const { release, status } = useRelease();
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
      // Command remains selectable if clipboard API is unavailable.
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
  const allPackages = release?.packages.arm64 ? [...dict.packages, dict.arm64Package] : dict.packages;
  const primaryPkg = allPackages.find((p) => p.recommended) ?? allPackages[0];
  const secondaryPackages = allPackages.filter((p) => p.id !== primaryPkg.id);
  const files = allPackages.flatMap(pkg => {
    const asset = release?.packages[pkg.id];
    return asset ? [asset] : [];
  });
  const notes = release?.notes[locale];
  const sections = noteGroups.flatMap(group => {
    const items = notes?.[group];
    return items?.length ? [{ heading: dict.noteGroups[group], items }] : [];
  });
  const fileNotice = status === 'loading' ? dict.loading : dict.assetMissing;

  const formatSize = (bytes: number) =>
    new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(bytes / 1_000_000) + ' MB';

  const primaryAsset = release?.packages[primaryPkg.id];
  const primarySize = primaryAsset ? formatSize(primaryAsset.size) : '';

  return (
    <section
      id="download"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-4 lg:flex-row lg:items-end">
          <div data-reveal-react="mask" className="max-w-xl">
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

          <a
            className="text-xs font-semibold text-[var(--accent-text)] underline underline-offset-4 lg:mb-1"
            href="#getting-started"
          >
            {requirementsLink}
          </a>
        </div>

        {/* Non-Windows / Mobile Guidance + 1-Tap Share/Copy */}
        {isWindows === false && (
          <div className="mt-6 flex flex-wrap items-center gap-3">
            <p className="text-xs leading-relaxed font-medium" style={{ color: 'var(--text-secondary)' }}>
              {dict.detectedOsOther}
            </p>
            <button
              type="button"
              onClick={() => void shareOrCopyPageLink()}
              className="btn-press inline-flex min-h-[38px] cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold hover:bg-[var(--bg-subtle)]"
              style={{ borderColor: 'var(--border-strong)', color: 'var(--text)' }}
            >
              {copiedLink ? (
                <>
                  <Check className="h-3.5 w-3.5" style={{ color: 'var(--emerald)' }} aria-hidden="true" />
                  <span style={{ color: 'var(--emerald)' }}>{dict.mobileCopiedBtn}</span>
                </>
              ) : (
                <>
                  <Share2 className="h-3.5 w-3.5" style={{ color: 'var(--accent-text)' }} aria-hidden="true" />
                  <span>{dict.mobileShareBtn}</span>
                </>
              )}
            </button>
          </div>
        )}

        {(status === 'unavailable' || status === 'not-found') && (
          <p role="status" className="mt-4 text-xs" style={{ color: 'var(--amber)' }}>
            {status === 'not-found' ? dict.noRelease : dict.unavailable}
          </p>
        )}

        {/* Level 1: Single Focused Primary Recommended Download Card */}
        <div
          className="mt-8 flex flex-col justify-between gap-6 rounded-2xl border p-6 sm:p-8 lg:flex-row lg:items-center"
          style={{
            borderColor: 'var(--accent-border)',
            backgroundColor: 'var(--bg-elevated)',
          }}
        >
          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-2.5">
              <span
                className="rounded-full px-2.5 py-0.5 text-[11px] font-semibold text-white"
                style={{ backgroundColor: 'var(--accent)' }}
              >
                {dict.recommendedTag}
              </span>
              {release && (
                <span className="inline-flex items-center gap-1.5 font-mono text-xs font-semibold" style={{ color: 'var(--text)' }}>
                  <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--emerald)' }} aria-hidden="true" />
                  {dict.versionMetaLabel} {release.tag}
                </span>
              )}
              {publishedDate && (
                <span className="font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                  · {publishedDate}
                </span>
              )}
              <span className="font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                · {dict.osArchLabel}
              </span>
            </div>

            <h3 className="mt-3 text-xl font-semibold tracking-tight sm:text-2xl" style={{ color: 'var(--text)' }}>
              {primaryPkg.title}
            </h3>
            <p className="mt-1 text-xs leading-relaxed sm:text-sm" style={{ color: 'var(--text-secondary)' }}>
              {primaryPkg.subtitle}
            </p>

            <div className="mt-3 flex flex-wrap items-baseline gap-x-2 gap-y-0.5 font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
              <span className="break-all">{primaryAsset?.name ?? fileNotice}</span>
              {primarySize && <span className="whitespace-nowrap">({primarySize})</span>}
            </div>
          </div>

          <div className="flex shrink-0 flex-col gap-2.5 sm:flex-row lg:flex-col lg:items-end">
            <a
              href={primaryAsset?.url ?? releaseUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="btn-press inline-flex h-12 items-center justify-center gap-2 rounded-xl px-7 text-sm font-semibold text-white"
              style={{ backgroundColor: 'var(--accent)' }}
            >
              {primaryAsset ? <Download className="h-4 w-4" aria-hidden="true" /> : <ExternalLink className="h-4 w-4" aria-hidden="true" />}
              <span>{primaryAsset ? `${dict.downloadBtn} ${release?.tag ?? ''}`.trim() : dict.githubBtn}</span>
            </a>
            <a
              href={releaseUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="link-underline inline-flex items-center justify-center gap-1 text-xs font-medium"
              style={{ color: 'var(--text-muted)' }}
            >
              <span>{dict.allReleasesBtn}</span>
              <ExternalLink className="h-3 w-3" aria-hidden="true" />
            </a>
          </div>
        </div>

        {/* Level 2 Progressive Disclosures: Secondary Formats + What's New & SHA-256 */}
        <div className="mt-6 divide-y border-t border-b" style={{ borderColor: 'var(--divider)' }}>
          {/* Alternate Download Formats (Portable ZIP, Single EXE, ARM64 if present) */}
          <details className="group py-4">
            <summary
              className="flex cursor-pointer list-none items-center justify-between gap-3 rounded-lg text-sm font-semibold select-none hover:opacity-80 [&::-webkit-details-marker]:hidden"
              style={{ color: 'var(--text)' }}
            >
              <span className="inline-flex items-center gap-2">
                <Package className="h-4 w-4" style={{ color: 'var(--accent-text)' }} aria-hidden="true" />
                <span>{dict.otherFormatsToggle}</span>
              </span>
              <ChevronDown className="h-4 w-4 shrink-0 transition-transform group-open:rotate-180" style={{ color: 'var(--text-muted)' }} aria-hidden="true" />
            </summary>

            <div className="mt-4 divide-y border-t" style={{ borderColor: 'var(--divider)' }}>
              {secondaryPackages.map((pkg) => {
                const matchedAsset = release?.packages[pkg.id];
                const size = matchedAsset ? formatSize(matchedAsset.size) : '';
                return (
                  <div
                    key={pkg.id}
                    className="flex flex-col justify-between gap-3 py-4 sm:flex-row sm:items-center"
                    style={{ borderColor: 'var(--divider)' }}
                  >
                    <div className="min-w-0">
                      <div className="text-sm font-semibold" style={{ color: 'var(--text)' }}>
                        {pkg.title}
                      </div>
                      <p className="mt-0.5 text-xs" style={{ color: 'var(--text-secondary)' }}>
                        {pkg.subtitle}
                      </p>
                      <div className="mt-1 flex flex-wrap items-baseline gap-x-2 font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>
                        <span className="break-all">{matchedAsset?.name ?? fileNotice}</span>
                        {size && <span className="whitespace-nowrap">({size})</span>}
                      </div>
                    </div>

                    <a
                      href={matchedAsset?.url ?? releaseUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="btn-press inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-xl border px-4 text-xs font-semibold hover:bg-[var(--bg-subtle)]"
                      style={{ borderColor: 'var(--border-strong)', color: 'var(--text)' }}
                    >
                      {matchedAsset ? <Download className="h-3.5 w-3.5" aria-hidden="true" /> : <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />}
                      <span>{matchedAsset ? dict.downloadBtn : dict.githubBtn}</span>
                    </a>
                  </div>
                );
              })}
            </div>
          </details>

          {/* What's New & SHA-256 Verification */}
          <details id="whats-new" className="group scroll-mt-24 py-4">
            <summary
              className="flex cursor-pointer list-none items-center justify-between gap-3 rounded-lg text-sm font-semibold select-none hover:opacity-80 [&::-webkit-details-marker]:hidden"
              style={{ color: 'var(--text)' }}
            >
              <span className="inline-flex items-center gap-2">
                <ShieldCheck className="h-4 w-4" style={{ color: 'var(--emerald)' }} aria-hidden="true" />
                <span>
                  {dict.advancedToggle}
                  {release?.tag && <span className="ml-1.5 font-mono text-xs" style={{ color: 'var(--accent-text)' }}>({release.tag})</span>}
                </span>
              </span>
              <ChevronDown className="h-4 w-4 shrink-0 transition-transform group-open:rotate-180" style={{ color: 'var(--text-muted)' }} aria-hidden="true" />
            </summary>

            <div className="mt-5 grid grid-cols-1 gap-8 border-t pt-5 lg:grid-cols-12" style={{ borderColor: 'var(--divider)' }}>
              {/* What's New Column */}
              <div className="lg:col-span-6">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="inline-flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--accent-text)' }}>
                    <FileText className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>{dict.changelogTitle} {release?.tag ?? ''}</span>
                  </div>
                  {sections.length > 0 && (
                    <button
                      ref={changelogTriggerRef}
                      type="button"
                      onClick={() => setChangelogOpen(true)}
                      className="link-underline cursor-pointer text-xs font-semibold"
                      style={{ color: 'var(--accent-text)' }}
                    >
                      {dict.viewFullChangelog}
                    </button>
                  )}
                </div>

                <div className="mt-3 space-y-3 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                  {!sections.length && <p>{status === 'loading' ? dict.loading : dict.notesEmpty}</p>}
                  {sections.map((sec) => (
                    <div key={sec.heading}>
                      <div className="font-semibold" style={{ color: 'var(--text)' }}>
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

              {/* SHA-256 Verification Column */}
              <div className="lg:col-span-6 lg:border-l lg:pl-8" style={{ borderColor: 'var(--divider)' }}>
                <div className="text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--text)' }}>
                  {dict.checksumTitle}
                </div>
                <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                  {dict.checksumSub}
                </p>
                <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-muted)' }}>
                  {dict.smartScreenNote}
                </p>

                {!files.length && (
                  <p className="mt-3 text-xs" style={{ color: 'var(--text-muted)' }}>
                    {status === 'loading' ? dict.loading : dict.checksumMissing}
                  </p>
                )}
                {files.map(file => {
                  const command = checksumCommand(file.name);
                  return (
                    <div key={file.name} className="mt-3.5">
                      <p className="break-all text-xs font-medium" style={{ color: 'var(--text-secondary)' }}>{file.name}</p>
                      <div className="dark-code-surface mt-1 flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-[#0b0e14] px-3.5 py-2.5">
                        <code className="overflow-x-auto text-[11px] text-sky-300">{command}</code>
                        <button
                          type="button"
                          onClick={() => void copyChecksum(command)}
                          className="btn-press inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-md border border-white/12 bg-white/5 px-2.5 font-mono text-[11px] text-slate-200 hover:bg-white/10"
                        >
                          {copiedChecksum === command ? (
                            <>
                              <Check className="h-3.5 w-3.5 text-[#34d366]" aria-hidden="true" />
                              <span className="text-[#34d366]">{dict.copiedBtn}</span>
                            </>
                          ) : (
                            <>
                              <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                              <span>{dict.copyChecksumBtn}</span>
                            </>
                          )}
                        </button>
                      </div>
                      <p className="mt-1 break-all font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>
                        {file.sha256 ?? (file.checksumConflict ? dict.checksumConflict : dict.checksumMissing)}
                      </p>
                    </div>
                  );
                })}
              </div>
            </div>
          </details>
        </div>
      </div>

      {/* Full Changelog Modal */}
      {changelogOpen && release && (
        <div
          className="modal-backdrop-enter fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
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
              <button
                ref={changelogCloseRef}
                type="button"
                onClick={closeChangelog}
                aria-label={dict.closeBtn}
                className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg hover:bg-[var(--bg-subtle)]"
                style={{ color: 'var(--text-secondary)' }}
              >
                <X className="h-4 w-4" aria-hidden="true" />
              </button>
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
