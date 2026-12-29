import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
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
  CheckStatus,
  DiagnosticCheck,
  DoctorSummary,
  FixAction,
  MergedDevice,
  ResolvedLanguage,
} from "../lib/types";

type DoctorScope = "all" | "android" | "ios" | "host";
type CheckCategory = "android" | "ios" | "host";

interface DoctorViewProps {
  summary: DoctorSummary | null;
  devices: MergedDevice[];
  loading: boolean;
  fixingId: string | null;
  lang: ResolvedLanguage;
  strings: UiStrings;
  onRunDoctor: () => void;
  onApplyFix: (action: FixAction) => void;
}

interface HumanizedCheck {
  title: string;
  summary: string;
  tip: string | null;
}

function classifyCheck(code: string): CheckCategory {
  if (code.startsWith("E9")) return "android";
  if (
    code.startsWith("E1") ||
    code.startsWith("E2") ||
    code.startsWith("E3") ||
    code.startsWith("E4") ||
    code.startsWith("E5")
  ) {
    return "ios";
  }
  return "host";
}

function humanizeCheck(chk: DiagnosticCheck, lang: ResolvedLanguage): HumanizedCheck {
  const vi = lang === "vi";
  const st: CheckStatus = chk.status;

  switch (chk.code) {
    // --- Android Checks (E901 - E904) ---
    case "E901":
      return {
        title: vi ? "Dịch vụ kết nối Android (ADB)" : "Android Connection Service (ADB)",
        summary: vi
          ? chk.summary
          : st === "pass"
            ? "Android ADB service is running smoothly."
            : st === "skipped"
              ? "Android Platform-Tools (adb.exe) not installed (optional for iPhone-only users)."
              : "Found adb.exe, but the Android ADB background service is not running yet.",
        tip: vi
          ? chk.remediation
          : st === "pass"
            ? null
            : st === "fail"
              ? "Click Auto-Fix below to start the Android ADB service automatically."
              : "Install Android Platform-Tools if you want to mirror & control Android devices.",
      };
    case "E902":
      return {
        title: vi ? "Bộ truyền hình ảnh Android" : "Android Streaming Engine",
        summary: vi
          ? chk.summary
          : st === "pass"
            ? "Verified Android streaming engine (scrcpy-server v3.2) is ready."
            : st === "skipped"
              ? "Android streaming engine not downloaded yet (optional for iPhone-only users)."
              : "Android streaming engine (scrcpy-server v3.2) is missing.",
        tip: vi
          ? chk.remediation
          : st === "pass"
            ? null
            : "Click Auto-Fix to download and verify SHA-256 automatically.",
      };
    case "E903":
      return {
        title: vi ? "Thiết bị Android & Gỡ lỗi USB" : "Android Device & USB Debugging",
        summary: vi
          ? chk.summary
          : st === "pass"
            ? chk.summary.replace(/^Đã sẵn sàng:/, "Ready:")
            : st === "skipped"
              ? "Start Android ADB service first to scan for Android phones."
              : chk.summary.includes("chưa cấp quyền")
                ? "Android phone detected, waiting for USB Debugging authorization."
                : "No Android device detected over USB or Wi-Fi.",
        tip: vi
          ? chk.remediation
          : st === "pass"
            ? null
            : "Unlock your phone, enable USB Debugging in Developer Options, and tap Allow.",
      };
    case "E904":
      return {
        title: vi ? "Âm thanh & Quyền điều khiển Android" : "Android Audio & Control Permissions",
        summary: vi
          ? chk.summary
          : st === "pass"
            ? "Full Android 11+ PC audio and mouse/keyboard control supported."
            : st === "skipped"
              ? "Connect an Android phone to verify audio & control capabilities."
              : "This Android version is older than Android 11 (screen & control work, PC audio requires Android 11+).",
        tip: vi
          ? chk.remediation
          : chk.remediation
            ? "On OPPO / Realme / Xiaomi / Vivo phones, enable 'Disable permission monitoring' or 'USB debugging (Security settings)' in Developer Options for full control & screen-off support."
            : null,
      };

    // --- iPhone Checks (E101 - E501) ---
    case "E101":
      return {
        title: vi ? "Trình điều khiển kết nối iPhone" : "Apple iPhone Driver",
        summary:
          st === "pass"
            ? vi
              ? "Dịch vụ kết nối iPhone của Apple đang hoạt động bình thường."
              : "Apple's iPhone connection service is running normally."
            : st === "fail"
              ? vi
                ? "Chưa chạy dịch vụ kết nối iPhone của Apple trên Windows."
                : "Apple's iPhone connection service is not running on Windows."
              : vi
                ? "Cần cài ứng dụng Apple Devices (Microsoft Store) hoặc iTunes để kết nối iPhone qua cáp."
                : "Install Apple Devices (Microsoft Store) or iTunes to connect iPhones over USB.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Nếu bạn chỉ dùng Android thì có thể bỏ qua mục này."
              : "You can ignore this if you only use Android.",
      };
    case "E102":
      return {
        title: vi ? "Cổng kết nối cáp USB iPhone" : "iPhone USB Service",
        summary:
          st === "pass"
            ? vi
              ? "Máy tính đã sẵn sàng nhận tín hiệu cáp USB từ iPhone."
              : "Your PC is ready to detect iPhones over USB."
            : vi
              ? "Chưa kết nối được với dịch vụ cáp USB của Apple."
              : "Cannot reach Apple's USB connection service.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Mở ứng dụng Apple Devices hoặc khởi động lại dịch vụ Apple rồi kiểm tra lại."
              : "Open Apple Devices or restart Apple's service, then re-run checks.",
      };
    case "E201":
    case "E202":
      return {
        title: vi ? "Nhận diện & ghép đôi iPhone" : "iPhone Discovery & Pairing",
        summary:
          st === "pass"
            ? vi
              ? "Đã nhận diện iPhone và sẵn sàng chiếu màn hình."
              : "iPhone detected and ready for mirroring."
            : st === "skipped"
              ? vi
                ? "Chưa có iPhone nào đang cắm vào máy tính."
                : "No iPhone is currently plugged in."
              : vi
                ? "Chưa phát hiện iPhone qua USB hoặc Wi-Fi."
                : "No iPhone detected over USB or Wi-Fi.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Cắm cáp dữ liệu USB, mở khóa iPhone và bấm Tin cậy máy tính này."
              : "Plug in a USB data cable, unlock your iPhone, and tap Trust This Computer.",
      };
    case "E301":
      return {
        title: vi ? "Chế độ nhà phát triển (iPhone)" : "iPhone Developer Mode",
        summary:
          st === "pass"
            ? vi
              ? "iPhone đã bật Chế độ nhà phát triển — sẵn sàng điều khiển bằng chuột & bàn phím."
              : "Developer Mode is enabled on iPhone — ready for mouse & keyboard control."
            : st === "skipped" || st === "warn"
              ? vi
                ? "Chưa có iPhone kết nối để kiểm tra mục này."
                : "Connect an iPhone first to check Developer Mode."
              : vi
                ? "iPhone chưa bật Chế độ nhà phát triển."
                : "Developer Mode is turned off on your iPhone.",
        tip:
          st === "pass" || st === "skipped"
            ? null
            : vi
              ? "Trên iPhone: Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển → Bật."
              : "On iPhone: Settings → Privacy & Security → Developer Mode → On.",
      };
    case "E401":
      return {
        title: vi ? "Điều khiển iPhone trực tiếp (iOS 17+)" : "Direct iPhone Control (iOS 17+)",
        summary:
          st === "pass"
            ? vi
              ? "Kết nối điều khiển mượt cho iOS 17+ đã sẵn sàng."
              : "Direct high-speed iOS 17+ control is ready."
            : vi
              ? "Sẽ tự động kích hoạt ngay khi bạn kết nối iPhone."
              : "Will activate automatically once an iPhone is connected.",
        tip: null,
      };
    case "E501":
      return {
        title: vi ? "Hỗ trợ iOS cũ hơn 17 (Tùy chọn)" : "Legacy iOS Support (Optional)",
        summary:
          st === "pass"
            ? vi
              ? "Đã sẵn sàng hỗ trợ điều khiển thiết bị iOS đời cũ."
              : "Legacy iOS control runner is ready."
            : vi
              ? "Không bắt buộc trên iPhone iOS 17+ và máy Android."
              : "Not required for iOS 17+ iPhones or Android devices.",
        tip: null,
      };

    // --- Shared PC & Network Checks (E601 - E802) ---
    case "E601":
      return {
        title: vi ? "Tường lửa Windows cho AirPlay & Wi-Fi" : "Windows Firewall (AirPlay & Wi-Fi)",
        summary:
          st === "pass"
            ? vi
              ? "Tường lửa Windows đã cho phép iDock kết nối trong mạng Wi-Fi nội bộ."
              : "Windows Firewall allows iDock on your local Wi-Fi network."
            : vi
              ? "Tường lửa Windows có thể đang chặn điện thoại tìm thấy iDock qua Wi-Fi / AirPlay."
              : "Windows Firewall may block your phone from finding iDock over Wi-Fi / AirPlay.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Bấm Tự động sửa (và bấm Có khi Windows hỏi quyền) để mở cổng trong mạng nội bộ."
              : "Click Auto-Fix (and accept the Windows prompt) to allow local network access.",
      };
    case "E701":
      return {
        title: vi ? "Mạng Wi-Fi nội bộ" : "Local Wi-Fi Network",
        summary:
          st === "pass"
            ? vi
              ? "Máy tính đang kết nối mạng nội bộ ổn định để chiếu không dây."
              : "PC is connected to a local network ready for wireless mirroring."
            : vi
              ? "Chưa thấy kết nối Wi-Fi/LAN nội bộ khả dụng."
              : "No active local Wi-Fi/LAN network found.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Đảm bảo máy tính và điện thoại đang kết nối chung một mạng Wi-Fi."
              : "Make sure your PC and phone are on the same Wi-Fi network.",
      };
    case "E801":
      return {
        title: vi ? "Tăng tốc đồ họa (GPU)" : "GPU Hardware Acceleration",
        summary:
          st === "pass"
            ? vi
              ? "Card đồ họa máy tính hỗ trợ hiển thị màn hình điện thoại mượt mà."
              : "Your PC GPU supports smooth hardware-accelerated rendering."
            : vi
              ? "Đang dùng chế độ hiển thị dự phòng, có thể tốn CPU hơn bình thường."
              : "Using fallback graphics mode, which may increase CPU usage.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Cập nhật driver card đồ họa (Intel / NVIDIA / AMD) để đạt độ mượt cao nhất."
              : "Update your graphics driver (Intel / NVIDIA / AMD) for best smoothness.",
      };
    case "E802":
      return {
        title: vi ? "Bộ giải mã video phần cứng" : "Hardware Video Decoder",
        summary:
          st === "pass"
            ? vi
              ? "Windows hỗ trợ giải mã hình ảnh bằng phần cứng với độ trễ rất thấp."
              : "Windows hardware video decoding is active for ultra-low latency."
            : vi
              ? "Thiếu một phần bộ giải mã video phần cứng của Windows."
              : "Some Windows hardware video codecs are unavailable.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Cài thêm tiện ích HEVC Video Extensions trên Microsoft Store nếu chiếu iPhone bị chậm."
              : "Install HEVC Video Extensions from Microsoft Store if iPhone streaming feels slow.",
      };
    default:
      return {
        title: chk.title,
        summary: chk.summary,
        tip: chk.remediation,
      };
  }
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
