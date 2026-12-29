import {
  AlertTriangle,
  CheckCircle2,
  Loader2,
  RefreshCw,
  Wrench,
  XCircle,
} from "lucide-react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import type { UiStrings } from "../lib/i18n";
import type { DoctorSummary, FixAction } from "../lib/types";

interface DoctorViewProps {
  summary: DoctorSummary | null;
  loading: boolean;
  fixingId: string | null;
  strings: UiStrings;
  onRunDoctor: () => void;
  onApplyFix: (action: FixAction) => void;
}

export function DoctorView({
  summary,
  loading,
  fixingId,
  strings,
  onRunDoctor,
  onApplyFix,
}: DoctorViewProps) {
  return (
    <div className="space-y-3.5">
      <SectionHeader
        title={strings.sectionDoctor}
        right={
          <IosButton variant="secondary" size="xs" onClick={onRunDoctor} disabled={loading}>
            <RefreshCw className={`h-3 w-3 ${loading ? "animate-spin" : ""}`} />
            {strings.btnRunCheck}
          </IosButton>
        }
      />

      {loading && !summary ? (
        <GlassCard className="flex flex-col items-center justify-center py-12 text-center">
          <Loader2 className="mb-3 h-6 w-6 animate-spin text-[var(--accent)]" />
          <p className="text-[13px] font-medium text-[var(--text-secondary)]">
            {strings.checkingEnv}
          </p>
        </GlassCard>
      ) : summary ? (
        <>
          {/* Flat Summary Strip */}
          <div className="grid grid-cols-3 gap-2">
            <GlassCard className="flex flex-col items-center py-3 text-center">
              <span
                className="text-[20px] font-bold tabular-nums"
                style={{ color: "var(--green)" }}
              >
                {summary.passCount}
              </span>
              <span className="mt-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                {strings.doctorPass}
              </span>
            </GlassCard>
            <GlassCard className="flex flex-col items-center py-3 text-center">
              <span
                className="text-[20px] font-bold tabular-nums"
                style={{ color: "var(--amber)" }}
              >
                {summary.warnCount}
              </span>
              <span className="mt-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                {strings.doctorWarn}
              </span>
            </GlassCard>
            <GlassCard className="flex flex-col items-center py-3 text-center">
              <span
                className="text-[20px] font-bold tabular-nums"
                style={{ color: "var(--red)" }}
              >
                {summary.failCount}
              </span>
              <span className="mt-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                {strings.doctorFail}
              </span>
            </GlassCard>
          </div>

          {/* Inset Grouped Checks List */}
          <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
            {summary.report.checks.map((chk) => {
              const Icon =
                chk.status === "pass"
                  ? CheckCircle2
                  : chk.status === "fail"
                    ? XCircle
                    : AlertTriangle;
              const statusColor =
                chk.status === "pass"
                  ? "var(--green)"
                  : chk.status === "fail"
                    ? "var(--red)"
                    : "var(--amber)";
              const statusBg =
                chk.status === "pass"
                  ? "var(--green-soft)"
                  : chk.status === "fail"
                    ? "var(--red-soft)"
                    : "var(--amber-soft)";
              const statusLabel =
                chk.status === "pass"
                  ? strings.doctorPass
                  : chk.status === "fail"
                    ? strings.doctorFail
                    : strings.doctorWarn;
              const isFixing = fixingId === chk.fix_action?.id;

              return (
                <div key={chk.code} className="p-3.5">
                  <div className="flex items-start gap-2.5">
                    <Icon className="mt-0.5 h-4 w-4 shrink-0" style={{ color: statusColor }} />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-[13px] font-semibold text-[var(--text-primary)]">
                          {chk.title}
                        </span>
                        <span
                          className="shrink-0 rounded-md px-1.5 py-0.5 text-[10px] font-semibold"
                          style={{
                            backgroundColor: statusBg,
                            color: statusColor,
                          }}
                        >
                          {statusLabel}
                        </span>
                      </div>
                      <p className="mt-0.5 text-[12px] leading-relaxed text-[var(--text-secondary)]">
                        {chk.summary}
                      </p>
                      {chk.remediation && chk.status !== "pass" && (
                        <p className="mt-1 text-[11.5px] leading-relaxed text-[var(--text-tertiary)]">
                          {chk.remediation}
                        </p>
                      )}
                      {chk.fix_action && chk.status !== "pass" && (
                        <div className="mt-2">
                          <IosButton
                            variant="tinted"
                            size="xs"
                            disabled={fixingId !== null}
                            onClick={() => onApplyFix(chk.fix_action!)}
                          >
                            {isFixing ? (
                              <Loader2 className="h-3 w-3 animate-spin" />
                            ) : (
                              <Wrench className="h-3 w-3" />
                            )}
                            {isFixing ? strings.fixing : strings.btnAutoFix}
                          </IosButton>
                        </div>
                      )}
                    </div>
                  </div>
                </div>
              );
            })}
          </GlassCard>
        </>
      ) : null}
    </div>
  );
}
