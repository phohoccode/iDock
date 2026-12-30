import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  HelpCircle,
  Loader2,
  MinusCircle,
  RefreshCw,
  Wrench,
  XCircle,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSegmented } from "../components/apple/IosSegmented";
import type { UiStrings } from "../lib/i18n";
import type {
  DiagnosticCheck,
  DoctorSummary,
  FixAction,
  MergedDevice,
  ResolvedLanguage,
} from "../lib/types";
import { classifyCheck, humanizeCheck } from "./doctor/humanizeCheck";

type DoctorScope = "all" | "android" | "ios" | "host";

interface DoctorViewProps {
  summary: DoctorSummary | null;
  devices: MergedDevice[];
  loading: boolean;
  fixingId: string | null;
  lang: ResolvedLanguage;
  strings: UiStrings;
  onRunDoctor: () => void;
  onApplyFix: (action: FixAction) => void;
  onOpenUsbGuide: () => void;
}

export function DoctorView({
  summary,
  devices,
  loading,
  fixingId,
  lang,
  strings,
  onRunDoctor,
  onApplyFix,
  onOpenUsbGuide,
}: DoctorViewProps) {
  const [scope, setScope] = useState<DoctorScope>("all");
  const userPickedScopeRef = useRef(false);
  const [expandedCode, setExpandedCode] = useState<string | null>(null);

  // Auto-select smart default scope based on connected devices (unless user explicitly switched)
  useEffect(() => {
    if (userPickedScopeRef.current) return;
    const hasAndroid = devices.some((d) => d.platform === "android");
    const hasIos = devices.some((d) => d.platform === "ios");
    if (hasAndroid && !hasIos) {
      setScope("android");
    } else if (hasIos && !hasAndroid) {
      setScope("ios");
    } else {
      setScope("all");
    }
  }, [devices]);

  const sections = useMemo(() => {
    const allChecks = summary?.report.checks ?? [];
    const androidChecks = allChecks.filter((c) => classifyCheck(c.code) === "android");
    const iosChecks = allChecks.filter((c) => classifyCheck(c.code) === "ios");
    const hostChecks = allChecks.filter((c) => classifyCheck(c.code) === "host");

    const list: { key: string; title: string; checks: DiagnosticCheck[] }[] = [];
    if (scope === "android") {
      if (androidChecks.length > 0) {
        list.push({ key: "android", title: strings.doctorGroupAndroid, checks: androidChecks });
      }
      if (hostChecks.length > 0) {
        list.push({ key: "host", title: strings.doctorGroupHost, checks: hostChecks });
      }
    } else if (scope === "ios") {
      if (iosChecks.length > 0) {
        list.push({ key: "ios", title: strings.doctorGroupIos, checks: iosChecks });
      }
      if (hostChecks.length > 0) {
        list.push({ key: "host", title: strings.doctorGroupHost, checks: hostChecks });
      }
    } else if (scope === "host") {
      if (hostChecks.length > 0) {
        list.push({ key: "host", title: strings.doctorGroupHost, checks: hostChecks });
      }
    } else {
      // "all": place Android first when an Android device is attached without iPhone
      const hasAndroid = devices.some((d) => d.platform === "android");
      if (hasAndroid) {
        if (androidChecks.length > 0) {
          list.push({ key: "android", title: strings.doctorGroupAndroid, checks: androidChecks });
        }
        if (hostChecks.length > 0) {
          list.push({ key: "host", title: strings.doctorGroupHost, checks: hostChecks });
        }
        if (iosChecks.length > 0) {
          list.push({ key: "ios", title: strings.doctorGroupIos, checks: iosChecks });
        }
      } else {
        if (iosChecks.length > 0) {
          list.push({ key: "ios", title: strings.doctorGroupIos, checks: iosChecks });
        }
        if (androidChecks.length > 0) {
          list.push({ key: "android", title: strings.doctorGroupAndroid, checks: androidChecks });
        }
        if (hostChecks.length > 0) {
          list.push({ key: "host", title: strings.doctorGroupHost, checks: hostChecks });
        }
      }
    }
    return list;
  }, [
    summary,
    scope,
    devices,
    strings.doctorGroupAndroid,
    strings.doctorGroupHost,
    strings.doctorGroupIos,
  ]);

  const visibleChecks = useMemo(() => sections.flatMap((s) => s.checks), [sections]);
  const passCount = visibleChecks.filter((c) => c.status === "pass").length;
  const warnCount = visibleChecks.filter((c) => c.status === "warn").length;
  const failCount = visibleChecks.filter((c) => c.status === "fail").length;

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

      {/* Smart Platform Filter */}
      <div className="flex justify-center">
        <IosSegmented<DoctorScope>
          layoutId="doctor-scope-pill"
          value={scope}
          onChange={(next) => {
            userPickedScopeRef.current = true;
            setScope(next);
          }}
          options={[
            { value: "all", label: strings.doctorFilterAll },
            { value: "android", label: strings.doctorFilterAndroid },
            { value: "ios", label: strings.doctorFilterIos },
            { value: "host", label: strings.doctorFilterHost },
          ]}
        />
      </div>

      {loading && !summary ? (
        <GlassCard className="flex flex-col items-center justify-center py-12 text-center">
          <Loader2 className="mb-3 h-6 w-6 animate-spin text-[var(--accent)]" />
          <p className="text-[13px] font-medium text-[var(--text-secondary)]">
            {strings.checkingEnv}
          </p>
        </GlassCard>
      ) : summary ? (
        <>
          {/* Flat Summary Strip (scoped to active filter) */}
          <div className="grid grid-cols-3 gap-2">
            <GlassCard className="flex flex-col items-center py-3 text-center">
              <span
                className="text-[20px] font-bold tabular-nums"
                style={{ color: "var(--green)" }}
              >
                {passCount}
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
                {warnCount}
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
                {failCount}
              </span>
              <span className="mt-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                {strings.doctorFail}
              </span>
            </GlassCard>
          </div>

          {/* Grouped Inset Plain-Language Checks */}
          <div className="space-y-4">
            {sections.map((sec) => (
              <section key={sec.key}>
                <SectionHeader title={sec.title} />
                <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
                  {sec.checks.map((chk) => {
                    const human = humanizeCheck(chk, lang);
                    const isSkipped = chk.status === "skipped";
                    const Icon =
                      chk.status === "pass"
                        ? CheckCircle2
                        : chk.status === "fail"
                          ? XCircle
                          : isSkipped
                            ? MinusCircle
                            : AlertTriangle;
                    const statusColor =
                      chk.status === "pass"
                        ? "var(--green)"
                        : chk.status === "fail"
                          ? "var(--red)"
                          : isSkipped
                            ? "var(--text-tertiary)"
                            : "var(--amber)";
                    const statusBg =
                      chk.status === "pass"
                        ? "var(--green-soft)"
                        : chk.status === "fail"
                          ? "var(--red-soft)"
                          : isSkipped
                            ? "var(--surface-subtle)"
                            : "var(--amber-soft)";
                    const statusLabel =
                      chk.status === "pass"
                        ? strings.doctorPass
                        : chk.status === "fail"
                          ? strings.doctorFail
                          : isSkipped
                            ? strings.doctorSkipped
                            : strings.doctorWarn;
                    const isFixing = fixingId === chk.fix_action?.id;
                    const isOpen = expandedCode === chk.code;

                    return (
                      <div key={chk.code} className="p-3.5">
                        <div className="flex items-start gap-2.5">
                          <Icon className="mt-0.5 h-4 w-4 shrink-0" style={{ color: statusColor }} />
                          <div className="min-w-0 flex-1">
                            <div className="flex items-center justify-between gap-2">
                              <span className="text-[13px] font-semibold text-[var(--text-primary)]">
                                {human.title}
                              </span>
                              <span
                                className="shrink-0 rounded-md px-1.5 py-0.5 text-[10px] font-semibold whitespace-nowrap"
                                style={{
                                  backgroundColor: statusBg,
                                  color: statusColor,
                                }}
                              >
                                {statusLabel}
                              </span>
                            </div>
                            <p className="mt-0.5 text-[12px] leading-relaxed text-[var(--text-secondary)]">
                              {human.summary}
                            </p>
                            {human.tip && (
                              <p className="mt-1 text-[11.5px] leading-relaxed text-[var(--text-tertiary)]">
                                {human.tip}
                              </p>
                            )}

                            <div className="mt-2 flex flex-wrap items-center gap-2">
                              {chk.fix_action && chk.status !== "pass" && (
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
                              )}

                              {chk.code === "E903" && chk.status !== "pass" && (
                                <IosButton variant="secondary" size="xs" onClick={onOpenUsbGuide}>
                                  <HelpCircle className="h-3 w-3" />
                                  {strings.btnAndroidBrandGuide}
                                </IosButton>
                              )}

                              <button
                                type="button"
                                onClick={() => setExpandedCode(isOpen ? null : chk.code)}
                                className="inline-flex cursor-pointer items-center gap-1 text-[11px] font-medium text-[var(--text-tertiary)] transition-colors hover:text-[var(--text-secondary)]"
                              >
                                <span>{strings.doctorTechDetails}</span>
                                <ChevronDown
                                  className={`h-3 w-3 transition-transform duration-150 ${
                                    isOpen ? "rotate-180" : ""
                                  }`}
                                />
                              </button>
                            </div>

                            {isOpen && (
                              <div
                                className="mt-2 rounded-[10px] px-2.5 py-2 font-mono text-[11px] leading-relaxed break-words text-[var(--text-secondary)]"
                                style={{ backgroundColor: "var(--surface-subtle)" }}
                              >
                                <div>
                                  [{chk.code}] {chk.title}
                                </div>
                                <div className="mt-0.5 opacity-85">{chk.summary}</div>
                                {chk.details && (
                                  <div className="mt-0.5 opacity-75">{chk.details}</div>
                                )}
                              </div>
                            )}
                          </div>
                        </div>
                      </div>
                    );
                  })}
                </GlassCard>
              </section>
            ))}
          </div>
        </>
      ) : null}
    </div>
  );
}
