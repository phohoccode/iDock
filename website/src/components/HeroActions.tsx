import { useMemo } from 'react';
import { ArrowDown, Download } from 'lucide-react';
import { GlassActionButton } from '@/components/liquid-glass/glass-action-button';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import { createDownloadSweep } from '@/lib/liquid-sweep';

interface Props {
  locale: 'en' | 'vi';
  primaryCta: string;
  secondaryCta: string;
  tertiaryCta: string;
  repoUrl: string;
}

export default function HeroActions({
  locale,
  primaryCta,
  secondaryCta,
  tertiaryCta,
  repoUrl,
}: Props) {
  const labels = useMemo(
    () =>
      locale === 'vi'
        ? { pending: 'Đang mở tải xuống', success: 'Sẵn sàng tải' }
        : { pending: 'Opening downloads', success: 'Ready to download' },
    [locale],
  );

  const jumpToDownload = () => {
    const target = document.getElementById('download');
    if (target) {
      // Snap cleanly behind the active View Transition wave so the wipe reveals #download with zero jump.
      target.scrollIntoView({ behavior: 'instant', block: 'start' });
    } else {
      window.location.hash = 'download';
    }
  };

  return (
    <div
      className="hero-enter mt-9 flex flex-col items-center justify-center gap-3 sm:flex-row sm:flex-wrap sm:gap-3.5"
      style={{ '--hero-delay': '150ms' } as React.CSSProperties}
    >
      <GlassActionButton
        material="tinted"
        size="lg"
        aria-label={primaryCta}
        className="bg-[var(--accent)] text-white"
        icon={<Download className="h-4 w-4" aria-hidden="true" />}
        pendingLabel={labels.pending}
        successLabel={labels.success}
        resetAfter={1400}
        onAction={() => new Promise((resolve) => window.setTimeout(resolve, 90))}
        sweep={createDownloadSweep(jumpToDownload, 'center')}
      >
        {primaryCta}
      </GlassActionButton>

      <GlassButton
        asChild
        material="clear"
        size="lg"
        icon={<ArrowDown className="h-4 w-4" aria-hidden="true" />}
        iconPosition="end"
        className="w-full sm:w-auto"
      >
        <a href="#hero-product-stage" aria-label={secondaryCta}>
          {secondaryCta}
        </a>
      </GlassButton>

      <a
        href={repoUrl}
        target="_blank"
        rel="noopener noreferrer"
        className="link-underline inline-flex h-12 items-center justify-center gap-1.5 px-3 text-sm font-medium transition-colors hover:text-[var(--text)]"
        style={{ color: 'var(--text-secondary)' }}
      >
        <span>{tertiaryCta}</span>
        <span aria-hidden="true">↗</span>
      </a>
    </div>
  );
}
