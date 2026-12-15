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
      // The command remains selectable when clipboard permission is unavailable.
    }
  };

  const shareOrCopyPageLink = async () => {
    const url = window.location.href.split('#')[0] + '#download';
    try {
      if (typeof navigator.share === 'function') {
        await navigator.share({
          title: 'iDock for Windows',
          url,
        });
        return;
      }
    } catch {
      // Fall back to clipboard copy if share sheet is dismissed or unavailable.
    }
    try {
      await navigator.clipboard.writeText(url);
      setCopiedLink(true);
      window.setTimeout(() => setCopiedLink(false), 2600);
    } catch {
      // Clipboard API unavailable.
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

  return (
    <section
      id="download"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col justify-between gap-6 lg:flex-row lg:items-end">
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
              className="mt-2.5 inline-block text-sm text-[var(--accent-text)] underline underline-offset-4"
              href="#getting-started"
            >
              {requirementsLink}
            </a>
          </div>

          {/* Live Stable Release Metadata Strip */}
          <div
            className="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs lg:justify-end"
            style={{ color: 'var(--text-muted)' }}
          >
            {release && (
              <span className="inline-flex items-center gap-2 font-mono font-semibold" style={{ color: 'var(--text)' }}>
                <span className="h-2 w-2 rounded-full" style={{ backgroundColor: 'var(--emerald)' }} aria-hidden="true" />
                <span>{dict.versionMetaLabel}: {release.tag}</span>
              </span>
            )}
            {publishedDate && (
              <>
                <span className="opacity-35" aria-hidden="true">·</span>
                <span className="font-mono">{publishedDate}</span>
              </>
            )}
            <span className="opacity-35" aria-hidden="true">·</span>
            <span className="font-mono">{dict.osArchLabel}</span>
          </div>
        </div>

        {/* OS Detection Guidance (with Mobile / Non-Windows Copy & Share Action) */}
        {isWindows !== null && (
          <div className="mt-6 flex flex-wrap items-center gap-3">
            <p
              className="text-xs leading-relaxed font-medium"
              style={{ color: isWindows ? 'var(--accent-text)' : 'var(--text-secondary)' }}
            >
              {isWindows ? dict.detectedOsWindows : dict.detectedOsOther}
            </p>
            {!isWindows && (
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
            )}
          </div>
        )}

        {/* API Fallback Notice when offline or unavailable */}
        {(status === 'unavailable' || status === 'not-found') && (
          <p role="status" className="mt-4 text-xs" style={{ color: 'var(--amber)' }}>
            {status === 'not-found' ? dict.noRelease : dict.unavailable}
          </p>
        )}

        {/* 3 Functional Download Choices (Clean, minimal borders, clear primary action) */}
        <div className="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
          {packages.map((pkg, idx) => {
            const matchedAsset = release?.packages[pkg.id];
            const fileName = matchedAsset?.name ?? fileNotice;
            const fileSize = matchedAsset
              ? new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(matchedAsset.size / 1_000_000) + ' MB'
              : '';

            return (
              <div
                key={pkg.id}
                data-reveal-react="slide"
                className="flex flex-col justify-between rounded-2xl border p-6 transition-colors sm:p-7"
                style={{
                  '--reveal-delay': `${idx * 45}ms`,
                  borderColor: pkg.recommended ? 'var(--accent-border)' : 'var(--border)',
                  backgroundColor: pkg.recommended ? 'var(--bg-elevated)' : 'transparent',
                } as CSSProperties}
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
                      <span
                        className="rounded-full whitespace-nowrap px-2.5 py-0.5 text-[11px] font-semibold text-white"
                        style={{ backgroundColor: 'var(--accent)' }}
                      >
                        {dict.recommendedTag}
                      </span>
                    )}
                  </div>

                  <div className="mt-4 flex flex-wrap items-baseline gap-x-2 gap-y-0.5 font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                    <span className="break-all">{fileName}</span>
                    {fileSize && <span className="whitespace-nowrap">({fileSize})</span>}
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

                <a
                  href={matchedAsset?.url ?? releaseUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn-press mt-8 inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl px-4 text-sm font-semibold"
                  style={{
                    backgroundColor: pkg.recommended ? 'var(--accent)' : 'transparent',
                    color: pkg.recommended ? '#ffffff' : 'var(--text)',
                    border: pkg.recommended ? 'none' : '1px solid var(--border-strong)',
                  }}
                >
                  {matchedAsset ? <Download className="h-4 w-4" aria-hidden="true" /> : <ExternalLink className="h-4 w-4" aria-hidden="true" />}
                  <span>
                    {matchedAsset ? `${dict.downloadBtn} ${release?.tag ?? ''}`.trim() : dict.githubBtn}
                  </span>
                </a>
              </div>
            );
          })}
        </div>

        {/* Section 19: Visible What's New Summary (Synced Live from GitHub Releases) */}
        <div
          id="whats-new"
          className="mt-12 scroll-mt-24 border-t pt-8"
          style={{ borderColor: 'var(--divider)' }}
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
              <FileText className="h-4 w-4" style={{ color: 'var(--accent-text)' }} aria-hidden="true" />
              <span>
                {dict.changelogTitle}
                {release?.tag && <> · <span className="font-mono">{release.tag}</span></>}
                {publishedDate && <span className="ml-2 font-mono text-xs font-normal" style={{ color: 'var(--text-muted)' }}>({publishedDate})</span>}
              </span>
            </div>
            <div className="flex flex-wrap items-center gap-4">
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
              <a
                href={releaseUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="link-underline inline-flex items-center gap-1 text-xs font-semibold"
                style={{ color: 'var(--text-secondary)' }}
              >
                <span>{dict.allReleasesBtn}</span>
                <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
              </a>
            </div>
          </div>

          <div className="mt-5 grid grid-cols-1 gap-6 md:grid-cols-2">
            {!sections.length && (
              <p className="text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {status === 'loading' ? dict.loading : dict.notesEmpty}
              </p>
            )}
            {sections.map((sec) => (
              <div key={sec.heading}>
                <div className="text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--accent-text)' }}>
                  {sec.heading}
                </div>
                <ul className="mt-2 space-y-2 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--text-secondary)' }}>
                  {sec.items.slice(0, 3).map((item) => (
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

        {/* Optional Progressive Disclosure: SHA-256 Verification + Safe SmartScreen Note */}
        <details
          className="group mt-10 border-t pt-6"
          style={{ borderColor: 'var(--divider)' }}
        >
          <summary
            className="inline-flex cursor-pointer list-none items-center gap-2 rounded-lg text-sm font-semibold select-none hover:opacity-80"
            style={{ color: 'var(--accent-text)' }}
          >
            <ShieldCheck className="h-4 w-4" style={{ color: 'var(--emerald)' }} aria-hidden="true" />
            <span>{dict.advancedToggle}</span>
            <ChevronDown className="h-4 w-4 transition-transform group-open:rotate-180" aria-hidden="true" />
          </summary>

          <div className="mt-6 max-w-3xl">
            <h3 className="text-sm font-semibold" style={{ color: 'var(--text)' }}>
              {dict.checksumTitle}
            </h3>
            <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
              {dict.checksumSub}
            </p>
            <p className="mt-2 text-xs leading-relaxed" style={{ color: 'var(--text-muted)' }}>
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
                  <p className="break-all text-xs font-medium" style={{ color: 'var(--text-secondary)' }}>{file.name}</p>
                  <div className="dark-code-surface mt-1.5 flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-[#0b0e14] px-4 py-3">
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
                  <p className="mt-1.5 break-all font-mono text-xs" style={{ color: 'var(--text-muted)' }}>
                    {file.sha256 ?? (file.checksumConflict ? dict.checksumConflict : dict.checksumMissing)}
                  </p>
                </div>
              );
            })}
          </div>
        </details>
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
