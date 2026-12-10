# 14 · Doctor và thông báo lỗi

Dùng `DiagnosticReport`, `CheckLayer` và `FixAction` hiện có làm projection cho snapshot từ [capability design](05-capability-detection-architecture.md). Cần tách host, từng mode và device. PASS/WARN/FAIL/SKIP giữ tương thích với CLI cũ, thêm state/feature scope và evidence projection. Các code E101…E802 trở thành nhóm ổn định, thêm reason code nhỏ theo stage, ví dụ E802 + CODEC_ABSENT. [F05](22-risk-register.md#f05) · [F12](22-risk-register.md#f12) · [F16](22-risk-register.md#f16).

| Kỹ thuật | Thông báo mẫu | Action thực hiện |
|---|---|---|
| Enumerate HEVC thành công, không có decoder dùng được | “Máy tính chưa có bộ giải mã HEVC phù hợp để hiển thị màn hình iPhone.” | Xem hướng dẫn Microsoft, Kiểm tra lại, Chế độ tương thích nếu WDA đủ điều kiện |
| Enumerate lỗi, timeout hoặc registry chưa rõ | “Chưa xác định được trạng thái bộ giải mã. Bạn có thể thử kiểm tra lại.” | Recheck bounded, View technical details. Không phán thiếu HEVC Extension |
| Activate/config/decode failed with candidate | “Windows tìm thấy bộ giải mã, nhưng iDock chưa mở được luồng hình.” | Recheck, dùng mode khác, xem stage/HRESULT; trace fixture expected and actual |
| USB missing / Trust / Dev Mode / DDI riêng | Hướng dẫn theo điểm đầu tiên cản việc kết nối | Cắm cable data, unlock/Trust, bật Developer Mode, DDI theo tính năng |
| Stream stalled / GPU fail | “Luồng hình đang gián đoạn” hoặc “Không mở được giao diện đồ họa trên máy này.” | Retry/cancel/switch same device, launch headless doctor, Info Win32 startup |
| Setup quyền admin hoặc restart | “Bước này cần quyền quản trị” theo action, hoặc yêu cầu khởi động lại khi verified | Confirm exact preview and scope, return to recheck, không mở app elevated |

## Report schema và privacy

```text
ReportV2 {
  schema_version, app {version, build_sha, target}, generated_at,
  platform {family, edition, build, process_arch, native_arch},
  renderer {backend, vendor_id, device_class, driver_version?, surface_state},
  decoder {codec, implementation_id, acceleration: verified | software | unknown},
  capabilities[], failed_prerequisites[], device {ephemeral_alias, connection, state},
  stream {mode, state, resolution?, elapsed_bucket, frame_counters},
  recent_events [{code, category, stage, elapsed_ms, public_args}],
  actions [{id, scope, requires_admin, restart_state}], redacted: true
}
```

- Allowlist projection từ typed facts trước format. UUID device alias trong report không ổn định cross-report. Không có Apple ID/account, tên device/host, serial/UDID, pairing records/keys, token/URL query, private IP IPv4/IPv6, paths cá nhân, text typed/clipboard, raw plist/HTTP/ETW dump. Summary và remediation cũng dùng sanitized args. Technical view hiển thị code/HRESULT đã map và context tối thiểu. Không sử dụng regex làm ranh giới duy nhất.
- `doctor --json` mặc định redacted. Giữ `--no-redact` cũ trong migration với điều kiện explicit local-only và scope hẹp cho metadata không bí mật, giúp automation chuyển schema. Pairing record/private keys không có export mode. `devices` và `inspect` CLI raw phải có documentation và luồng share-safe riêng hoặc version migration. Chỉ export khi user bấm lưu/copy; no automatic upload. Log retention theo count/age/size ở LocalAppData, không đưa plaintext clipboard hoặc endpoint credentials vào debug.
- User-facing stable action IDs không serialize executable path từ untrusted report. Fix implementation typed, exact preview, post check actionable. WDA existing bundle report tách Signed status Unknown nếu không chứng minh, HTTP status và frame readiness. Firewall verify actual listener scope and no automatic firewall globally. Test negative cases and JSON golden [T10](20-implementation-task-specs.md#t10).
