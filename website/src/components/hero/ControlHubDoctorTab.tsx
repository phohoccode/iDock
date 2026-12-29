import { RefreshCw } from 'lucide-react';
import { UiButton, UiTabs } from '@/components/ui';
import type { HubPalette } from './ControlHubFilesTab';
import type { DoctorCheckItem, DoctorFilter, HeroSimCopy } from './types';

interface ControlHubDoctorTabProps {
  copy: HeroSimCopy;
  pal: HubPalette;
  hubDark: boolean;
  hubTone: 'dark' | 'light';
  doctorRunning: boolean;
  doctorFilter: DoctorFilter;
  checks: DoctorCheckItem[];
  onSetDoctorFilter: (filter: DoctorFilter) => void;
  onRescanDoctor: () => void;
  onFixDoctor: (id: string) => void;
}

export default function ControlHubDoctorTab({
  copy,
  pal,
  hubDark,
  hubTone,
  doctorRunning,
  doctorFilter,
  checks,
  onSetDoctorFilter,
  onRescanDoctor,
  onFixDoctor,
}: ControlHubDoctorTabProps) {
  const visibleChecks =
    doctorFilter === 'all' ? checks : checks.filter((c) => c.platform === doctorFilter);
  const warnCount = checks.filter((c) => c.status === 'warn').length;

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between px-0.5">
        <span className="text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
          {copy.doctorTitle}
        </span>
        <UiButton
          key={`doc-rescan-${hubTone}`}
          size="sm"
          onClick={onRescanDoctor}
          disabled={doctorRunning}
          icon={<RefreshCw className={`h-2.5 w-2.5 ${doctorRunning ? 'animate-spin' : ''}`} />}
          className="h-6 rounded-full border px-2.5 text-[9.5px] font-semibold"
          style={{ backgroundColor: pal.card, borderColor: pal.cardBorder, color: pal.text }}
        >
          {copy.rescan}
        </UiButton>
      </div>

      {/* Top Summary Card */}
      <div
        className="flex items-center gap-2 rounded-[12px] px-2.5 py-2"
        style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
      >
        <span
          className="shrink-0 rounded-full px-2 py-0.5 text-[8.5px] font-semibold"
          style={{
            backgroundColor: warnCount > 0 ? `${pal.amber}22` : `${pal.green}22`,
            color: warnCount > 0 ? pal.amber : pal.green,
            border: `1px solid ${warnCount > 0 ? `${pal.amber}55` : `${pal.green}55`}`,
          }}
        >
          {warnCount > 0 ? `${copy.badgeWarn} (${warnCount})` : copy.badgeOk}
        </span>
        <span className="text-[9.5px] leading-snug" style={{ color: pal.textSec }}>
          {warnCount > 0 ? copy.doctorSummaryWarn : copy.doctorSummaryOk}
        </span>
      </div>

      {/* Platform Filter Pills */}
      <UiTabs<DoctorFilter>
        aria-label={copy.doctorTitle}
        value={doctorFilter}
        onValueChange={onSetDoctorFilter}
        size="sm"
        tone={hubTone}
        highlightClassName={hubDark ? 'bg-[#252b3b]' : 'bg-[#007aff]'}
        className="w-full rounded-lg p-0.5 [&_button]:h-6 [&_button]:flex-1 [&_button]:rounded-md [&_button]:px-1 [&_button]:text-[9px] [&_button[aria-checked=true]]:text-white"
        options={[
          { value: 'all', label: copy.doctorFilters.all },
          { value: 'ios', label: copy.doctorFilters.ios },
          { value: 'android', label: copy.doctorFilters.android },
          { value: 'host', label: copy.doctorFilters.host },
        ]}
      />

      {/* Grouped Diagnostics List */}
      <div
        className="space-y-2 rounded-[14px] p-2.5"
        style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
      >
        {visibleChecks.map((c, idx) => (
          <div key={c.id}>
            <div className="flex items-center justify-between gap-2">
              <div className="flex min-w-0 items-center gap-1.5">
                <span
                  className="shrink-0 rounded-full px-1.5 py-0.5 text-[8.5px] font-semibold"
                  style={{
                    backgroundColor: c.status === 'pass' ? `${pal.green}22` : `${pal.amber}22`,
                    color: c.status === 'pass' ? pal.green : pal.amber,
                    border: `1px solid ${c.status === 'pass' ? `${pal.green}44` : `${pal.amber}44`}`,
                  }}
                >
                  {c.status === 'pass' ? copy.badgeOk : copy.badgeWarn}
                </span>
                <span className="truncate text-[10.5px] font-semibold">{c.title}</span>
              </div>
              {c.status === 'warn' && c.fixable && (
                <UiButton
                  key={`fix-${c.id}-${hubTone}`}
                  variant="solid"
                  size="sm"
                  onClick={() => onFixDoctor(c.id)}
                  className="h-5 shrink-0 rounded-full px-2.5 text-[9px] font-semibold text-white"
                  style={{ backgroundColor: pal.accent }}
                >
                  {copy.fixNow}
                </UiButton>
              )}
            </div>
            <p className="mt-1 text-[9.5px] leading-snug" style={{ color: pal.textSec }}>
              {c.summary}
            </p>
            {c.hint && c.status === 'warn' && (
              <p className="mt-0.5 text-[8.5px] leading-snug" style={{ color: pal.textTer }}>
                {c.hint}
              </p>
            )}
            {idx + 1 < visibleChecks.length && (
              <div className="mt-2 h-px" style={{ backgroundColor: pal.hairline }} />
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
