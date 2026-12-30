import type { CheckStatus, DiagnosticCheck, ResolvedLanguage } from "../../lib/types";

export type CheckCategory = "android" | "ios" | "host";

export interface HumanizedCheck {
  title: string;
  summary: string;
  tip: string | null;
}

export function classifyCheck(code: string): CheckCategory {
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

export function humanizeCheck(chk: DiagnosticCheck, lang: ResolvedLanguage): HumanizedCheck {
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
            ? "Verified Android streaming engine (scrcpy-server v3.3.4) is ready."
            : st === "skipped"
              ? "Android streaming engine not downloaded yet (optional for iPhone-only users)."
              : "Android streaming engine (scrcpy-server v3.3.4) is missing.",
        tip: vi
          ? chk.remediation
          : st === "pass"
            ? null
            : "Click Auto-Fix to download and verify SHA-256 automatically.",
      };
    case "E903": {
      const oemUsbMatch = chk.summary.match(/Phát hiện điện thoại (.+?) (đang cắm USB|qua cáp USB)/);
      const oemBrand = oemUsbMatch?.[1] ?? null;
      const missingDriver = chk.summary.includes("thiếu/lỗi driver");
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
                : oemBrand
                  ? missingDriver
                    ? `${oemBrand} phone detected on USB, but Windows reports a missing or broken ADB driver.`
                    : `${oemBrand} phone detected on USB, but Windows has no active ADB interface yet.`
                  : "No Android device detected over USB or Wi-Fi.",
        tip: vi
          ? chk.remediation
          : st === "pass"
            ? null
            : oemBrand === "Samsung"
              ? "Install Samsung Android USB Driver for Windows (click Auto-Fix to open the official page), switch USB mode to File Transfer (MTP), enable USB Debugging, and replug the cable."
              : oemBrand
                ? `On ${oemBrand} phones, switch USB mode to File Transfer (MTP), enable USB Debugging (plus OEM security/permission toggles), and click Auto-Fix to install the ADB driver.`
                : "Unlock your phone, switch USB mode to File Transfer (MTP), enable USB Debugging, and install your phone brand's USB driver (required on Samsung).",
      };
    }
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
