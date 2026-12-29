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
import { useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import type { UiStrings } from "../lib/i18n";
import type { CheckStatus, DiagnosticCheck, DoctorSummary, FixAction, ResolvedLanguage } from "../lib/types";

interface DoctorViewProps {
  summary: DoctorSummary | null;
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

function humanizeCheck(chk: DiagnosticCheck, lang: ResolvedLanguage): HumanizedCheck {
  const vi = lang === "vi";
  const st: CheckStatus = chk.status;

  switch (chk.code) {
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
    case "E901":
      return {
        title: vi ? "Kết nối điện thoại Android" : "Android Connection",
        summary:
          st === "pass"
            ? vi
              ? "Công cụ kết nối Android đã sẵn sàng (hỗ trợ cả USB và Wi-Fi)."
              : "Android mirroring tools are ready for both USB and Wi-Fi."
            : st === "skipped"
              ? vi
                ? "Chưa cài công cụ kết nối Android (tùy chọn nếu bạn chỉ dùng iPhone)."
                : "Android tools not installed (optional if you only use iPhone)."
              : vi
                ? "Cần hoàn tất bộ hỗ trợ Android để chiếu màn hình mượt mà."
                : "Android helper component needs setup for smooth mirroring.",
        tip:
          st === "pass"
            ? null
            : vi
              ? "Bật Gỡ lỗi USB trên Android hoặc bấm Tự động sửa nếu có nút bên dưới."
              : "Enable USB Debugging on Android or click Auto-Fix below.",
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
  loading,
  fixingId,
  lang,
  strings,
  onRunDoctor,
  onApplyFix,
}: DoctorViewProps) {
  const [expandedCode, setExpandedCode] = useState<string | null>(null);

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

          {/* Inset Grouped Plain-Language Checks List */}
          <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
            {summary.report.checks.map((chk) => {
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
                          {chk.details && <div className="mt-0.5 opacity-75">{chk.details}</div>}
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
