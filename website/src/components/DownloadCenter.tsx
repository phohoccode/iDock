import { useState, useEffect } from 'react';
import {
  Download,
  ExternalLink,
  Copy,
  Check,
  ShieldCheck,
  FileText,
  X,
  CheckCircle2,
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
  const [isOffline, setIsOffline] = useState(false);
  const [copiedChecksum, setCopiedChecksum] = useState('');
  const [changelogOpen, setChangelogOpen] = useState(false);

  useEffect(() => {
    setIsWindows(/Windows/i.test(navigator.userAgent));
    const update = () => setIsOffline(!navigator.onLine);
    update();
    window.addEventListener('online', update);
    window.addEventListener('offline', update);
    return () => {
      window.removeEventListener('online', update);
      window.removeEventListener('offline', update);
    };
  }, []);

  useEffect(() => {
    if (!changelogOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setChangelogOpen(false);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [changelogOpen]);

  const copyChecksum = async (command: string) => {
    try {
      await navigator.clipboard.writeText(command);
      setCopiedChecksum(command);
      window.setTimeout(() => setCopiedChecksum(current => current === command ? '' : current), 1600);
    } catch {
      // The command remains selectable when clipboard permission is unavailable.
    }
  };

  const activeTag = release?.tag;
  const releaseUrl = release?.url ?? repository.releasesUrl;
  const publishedDate = release ? new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(release.date)) : '';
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
  const notices = {
    fresh: dict.liveSynced, cached: dict.fallbackNotice, loading: dict.loading,
    'not-found': dict.noRelease, unavailable: dict.unavailable,
  };
  const fileNotice = status === 'loading' ? dict.loading : dict.assetMissing;

  return (
    <section
      id="download"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        {/* Heading + Inline Release Status */}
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
            <a className="mt-2 inline-block text-sm text-[var(--accent-text)] underline underline-offset-4" href="#getting-started">
              {requirementsLink}
            </a>
          </div>

          <div className="flex flex-col items-start gap-1.5 md:items-end">
            <div className="inline-flex items-center gap-2 text-xs font-medium" style={{ color: 'var(--emerald)' }}>
              <CheckCircle2 className="h-4 w-4" />
              <span>
                {activeTag ? <>{dict.latestBadge} <span className="font-mono font-semibold">{activeTag}</span></> : dict.releaseLabel}
              </span>
              {publishedDate && <>
                <span className="opacity-50">·</span>
                <time className="font-mono" style={{ color: 'var(--text-muted)' }} dateTime={release?.date}>{publishedDate}</time>
              </>}
            </div>
            <span className="text-xs" style={{ color: isOffline ? 'var(--amber)' : 'var(--text-muted)' }}>
              {isOffline ? (release ? dict.offlineNotice : dict.offlineEmpty) : notices[status]}
            </span>
          </div>
        </div>

        {/* Subtle OS Detection Note (plain inline text, no extra banner box) */}
        {isWindows !== null && (
          <p className="mt-6 text-xs font-medium" style={{ color: isWindows ? 'var(--accent-text)' : 'var(--text-muted)' }}>
            {isWindows ? dict.detectedOsWindows : dict.detectedOsOther}
          </p>
        )}

        {/* 3 Functional Download Choices (Clean, minimal borders, clear primary action) */}
        <div className="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
          {packages.map((pkg) => {
            const matchedAsset = release?.packages[pkg.id];
            const fileName = matchedAsset?.name ?? fileNotice;
            const fileSize = matchedAsset
              ? new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(matchedAsset.size / 1_000_000) + ' MB'
              : '';

            return (
              <div
                key={pkg.id}
                className="flex flex-col justify-between rounded-2xl border p-6 transition-colors sm:p-7"
                style={{
                  borderColor: pkg.recommended ? 'var(--accent-border)' : 'var(--border)',
                  backgroundColor: pkg.recommended ? 'var(--bg-elevated)' : 'transparent',
                }}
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

                  <div className="mt-4 font-mono text-xs break-all" style={{ color: 'var(--text-muted)' }}>
                    {fileName}
                    {fileSize && <span className="ml-1.5">({fileSize})</span>}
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
                  {matchedAsset ? <Download className="h-4 w-4" /> : <ExternalLink className="h-4 w-4" />}
                  <span>
                    {matchedAsset ? dict.downloadBtn + ' ' + activeTag : dict.githubBtn}
                  </span>
                </a>
              </div>
            );
          })}
        </div>

        {/* Level 2 / 3 Progressive Disclosure: SHA-256 Verification + Changelog */}
        <details
          className="group mt-12 border-t pt-8"
          style={{ borderColor: 'var(--divider)' }}
        >
          <summary
            className="inline-flex cursor-pointer list-none items-center gap-2 text-sm font-semibold select-none hover:opacity-80"
            style={{ color: 'var(--accent-text)' }}
          >
            <span>{dict.advancedToggle}</span>
            <ChevronDown className="h-4 w-4 transition-transform group-open:rotate-180" />
          </summary>

          <div className="mt-8 grid grid-cols-1 gap-10 lg:grid-cols-12 lg:gap-12">
            {/* SHA-256 Verification */}
            <div className="lg:col-span-6">
              <div className="flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
                <ShieldCheck className="h-4 w-4" style={{ color: 'var(--emerald)' }} />
                <span>{dict.checksumTitle}</span>
              </div>
              <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {dict.checksumSub}
              </p>

              {!files.length && <p className="mt-4 text-xs" style={{ color: 'var(--text-muted)' }}>{status === 'loading' ? dict.loading : dict.checksumMissing}</p>}
              {files.map(file => {
                const command = checksumCommand(file.name);
                return (
                  <div key={file.name} className="mt-4">
                    <p className="break-all text-xs" style={{ color: 'var(--text-secondary)' }}>{file.name}</p>
                    <div className="dark-code-surface mt-1.5 flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-[#0b0e14] px-4 py-3">
                      <code className="overflow-x-auto text-[11px] text-sky-300">{command}</code>
                      <button
                        type="button"
                        onClick={() => void copyChecksum(command)}
                        className="btn-press inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-md border border-white/12 bg-white/5 px-2.5 font-mono text-[11px] text-slate-200 hover:bg-white/10"
                      >
                        {copiedChecksum === command ? (
                          <>
                            <Check className="h-3.5 w-3.5 text-[#34d366]" />
                            <span className="text-[#34d366]">{dict.copiedBtn}</span>
                          </>
                        ) : (
                          <>
                            <Copy className="h-3.5 w-3.5" />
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

              <div className="mt-4">
                <a
                  href={repository.releasesUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="link-underline inline-flex items-center gap-1.5 text-xs font-semibold"
                  style={{ color: 'var(--accent-text)' }}
                >
                  <span>{dict.allReleasesBtn}</span>
                  <ExternalLink className="h-3.5 w-3.5" />
                </a>
              </div>
            </div>

            {/* Changelog Summary */}
            <div className="lg:col-span-6 lg:border-l lg:pl-12" style={{ borderColor: 'var(--divider)' }}>
              <div className="flex items-center justify-between gap-3">
                <div className="flex items-center gap-2 text-sm font-semibold" style={{ color: 'var(--text)' }}>
                  <FileText className="h-4 w-4" style={{ color: 'var(--accent-text)' }} />
                  <span>
                    {dict.changelogTitle}{activeTag && <> · <span className="font-mono">{activeTag}</span></>}
                  </span>
                </div>
                {sections.length ? <button
                  type="button"
                  onClick={() => setChangelogOpen(true)}
                  className="link-underline cursor-pointer text-xs font-semibold"
                  style={{ color: 'var(--accent-text)' }}
                >
                  {dict.viewFullChangelog}
                </button> : <a href={releaseUrl} target="_blank" rel="noopener noreferrer"
                  className="link-underline text-xs font-semibold" style={{ color: 'var(--accent-text)' }}>
                  {dict.githubBtn}
                </a>}
              </div>

              <div className="mt-4 space-y-3 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                {!sections.length && <p>{status === 'loading' ? dict.loading : dict.notesEmpty}</p>}
                {sections.map((sec) => (
                  <div key={sec.heading}>
                    <div className="text-xs font-semibold" style={{ color: 'var(--text)' }}>
                      {sec.heading}
                    </div>
                    <ul className="mt-1 space-y-1">
                      {sec.items.slice(0, 3).map((item) => (
                        <li key={item} className="line-clamp-2">
                          • {item}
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
          className="modal-backdrop-enter fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
          role="dialog"
          aria-modal="true"
          aria-labelledby="changelog-modal-title"
          onClick={() => setChangelogOpen(false)}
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
                type="button"
                onClick={() => setChangelogOpen(false)}
                aria-label={dict.closeBtn}
                className="btn-press inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg hover:bg-[var(--bg-subtle)]"
                style={{ color: 'var(--text-secondary)' }}
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="max-h-[68vh] space-y-6 overflow-y-auto p-6">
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
                <div className="mt-3 space-y-3">
                  {sections.map((sec) => (
                    <div key={sec.heading}>
                      <div className="text-xs font-semibold" style={{ color: 'var(--text)' }}>
                        {sec.heading}
                      </div>
                      <ul className="mt-1.5 space-y-1.5 text-xs leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                        {sec.items.map((item) => (
                          <li key={item}>• {item}</li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </div>
              </div>
              <a href={releaseUrl} target="_blank" rel="noopener noreferrer"
                className="link-underline inline-flex items-center gap-1.5 text-xs font-semibold" style={{ color: 'var(--accent-text)' }}>
                {dict.githubBtn}<ExternalLink className="h-3.5 w-3.5" />
              </a>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
