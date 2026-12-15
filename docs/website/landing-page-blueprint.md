# Product Landing Page Blueprint — Design System & Plain-Language Content Guide

> Tài liệu chuẩn hóa phong cách thiết kế (**Premium Minimalism × Editorial Cardless × Modern Motion**) và quy chuẩn viết nội dung dễ hiểu (**Less Text. More Meaning. Show, Don't Tell**) trích xuất từ hệ thống website iDock, dùng để nhân bản nhanh cho các sản phẩm số khác (Desktop/Mobile App, SaaS/Web App, AI Tool, Developer Tool).

---

## Mục lục
1. [Triết lý Thiết kế & Trải nghiệm](#1-triết-lý-thiết-kế--trải-nghiệm)
2. [Hệ thống Thiết kế (Design System — Độc lập Framework)](#2-hệ-thống-thiết-kế-design-system--độc-lập-framework)
3. [Kiến trúc Trang Linh hoạt theo Hành trình Khách hàng](#3-kiến-trúc-trang-linh-hoạt-theo-hành-trình-khách-hàng)
4. [Quy chuẩn Nội dung Dễ hiểu (Bắt buộc áp dụng)](#4-quy-chuẩn-nội-dung-dễ-hiểu-bắt-buộc-áp-dụng)
5. [Chuẩn Song ngữ VI / EN](#5-chuẩn-song-ngữ-vi--en)
6. [Prompt Mẫu Sẵn dùng để Tạo Website Sản phẩm Mới](#6-prompt-mẫu-sẵn-dùng-để-tạo-website-sản-phẩm-mới)
7. [Checklist Nghiệm thu Trước khi Phát hành (Quality Gate)](#7-checklist-nghiệm-thu-trước-khi-phát-hành-quality-gate)

---

## 1. Triết lý Thiết kế & Trải nghiệm

### 1.1. Định vị thị giác
**Premium Minimalism × Editorial Layout × Cardless Design × Modern Motion**

- **Tối giản có chủ đích (Cardless Editorial):** Không nhồi mọi mục vào hộp bo góc đổ bóng kiểu template SaaS đại trà. Thay vào đó, sử dụng **khoảng trắng rộng rãi**, **lưới mở** (`max-w-6xl`), **đường kẻ phân cách mảnh 1px** (`--divider`) và **tỷ lệ chữ phân cấp rõ rệt**.
- **Hiển thị sản phẩm thay cho lời quảng cáo (*Show, Don't Tell*):** Cho khách hàng *nhìn thấy và bấm thử* giao diện thật hoặc ảnh chụp thật trước khi bắt họ phải đọc mô tả dài.
- **Tối ưu đọc lướt 5 giây:** Khách hàng lướt qua trang chỉ cần đọc tiêu đề + 1 câu ngắn mỗi khu vực là hiểu ngay sản phẩm giải quyết vấn đề gì và giúp ích gì cho họ.

### 1.2. Khi nào được dùng khung hộp (Boxed Surface) vs Lưới mở (Open Hairline Grid)

| Nên dùng Lưới mở + Kẻ mảnh `1px` (Cardless) | Chỉ dùng Khung hộp (Bordered Surface) cho thành phần chức năng |
| :--- | :--- |
| Danh sách tính năng chính (3 cột × 2 hàng) | Cửa sổ trình diễn sản phẩm / Demo tương tác / Khung thiết bị |
| Tình huống sử dụng hằng ngày (danh sách 2 cột theo hàng) | Các gói Tải về / Gói Giá (Pricing) cần phân biệt lựa chọn |
| Số liệu hiệu suất & cam kết tin cậy (4 cột / 3 cột mở) | Hộp thoại Modal (`<dialog>`) & Thanh chuyển tab đang chọn (`segmented control`) |
| Hỏi đáp nhanh FAQ (Accordion thu gọn mặc định) | Terminal / Khối lệnh mô phỏng |

---

## 2. Hệ thống Thiết kế (Design System — Độc lập Framework)

Có thể dùng trực tiếp với **Astro, Next.js, React, Vue, Vite hoặc HTML/CSS thuần** (có kèm quy ước Tailwind CSS để tham khảo).

### 2.1. Phông chữ (Typography Pairing)

Sử dụng cặp font **Space Grotesk** (nội dung & tiêu đề) + **Fira Code** (số liệu, phiên bản, phím tắt, lệnh), hỗ trợ đầy đủ dấu tiếng Việt:

- **Font chính (`--font-sans`):** `Space Grotesk Variable` (`400`, `500`, `600`, `700`) — hiện đại, hình học sắc nét, dễ đọc ở kích thước nhỏ lẫn tiêu đề lớn.
- **Font đơn cách (`--font-mono`):** `Fira Code Variable` — dùng cho số liệu KPI (`tabular-nums`), nhãn phiên bản, phím tắt, dung lượng tệp và terminal.

**Cách cài đặt tự host (khuyên dùng cho hiệu suất & bảo mật):**
```bash
npm install @fontsource-variable/space-grotesk @fontsource-variable/fira-code
```
```css
@import "@fontsource-variable/space-grotesk";
@import "@fontsource-variable/fira-code";
```
*(Hoặc nhúng từ Google Fonts nếu dự án dùng HTML thuần: `Space Grotesk:wght@400;500;600;700` & `Fira Code:wght@400;500;600`.)*

```css
:root {
  --font-sans: "Space Grotesk Variable", "Space Grotesk", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  --font-mono: "Fira Code Variable", "Fira Code", "Cascadia Code", Consolas, ui-monospace, monospace;
}
```

### 2.2. Bảng màu & CSS Variables (Dark mặc định + Light chuẩn AA)

> **Quy tắc màu sắc khi áp dụng cho sản phẩm mới:**
> - **Giữ nguyên** hệ nền, bề mặt, chữ và đường kẻ (`--bg`, `--bg-elevated`, `--divider`, `--text*`) để bảo toàn chất tối giản, dịu mắt và độ tương phản chuẩn WCAG AA (≥ 4.5:1).
> - **Có thể thay đổi** nhóm `--accent*` (3 biến màu nhấn thương hiệu) nếu sản phẩm mới có màu nhận diện riêng, nhưng phải giữ độ tương phản chữ `--accent-text` trên nền tối và nền sáng đạt chuẩn AA.

```css
/* ======================== DARK THEME (Mặc định) ======================== */
:root {
  /* Nền & Bề mặt (Giữ cố định) */
  --bg: #080a0f;
  --bg-elevated: #0e121a;
  --bg-surface: #121722;
  --bg-subtle: rgba(255, 255, 255, 0.045);
  --bg-glass: rgba(8, 10, 15, 0.82);

  /* Đường kẻ mảnh & Viền (Giữ cố định) */
  --divider: rgba(255, 255, 255, 0.075);
  --border: rgba(255, 255, 255, 0.08);
  --border-strong: rgba(255, 255, 255, 0.16);

  /* Chữ phân cấp rõ (Giữ cố định — AA >= 4.5:1) */
  --text: #f5f7fb;
  --text-secondary: #adb7cb;
  --text-muted: #94a0b5;

  /* Màu nhấn thương hiệu (CÓ THỂ ĐỔI theo sản phẩm mới) */
  --accent: #006cd9;          /* Nền nút CTA chính */
  --accent-text: #4da3ff;     /* Chữ liên kết, nhãn eyebrow trên nền tối */
  --accent-hover: #0077ed;
  --accent-soft: rgba(10, 132, 255, 0.13);
  --accent-border: rgba(77, 163, 255, 0.36);

  /* Màu trạng thái ngữ nghĩa */
  --emerald: #34d366;
  --emerald-soft: rgba(52, 211, 102, 0.13);
  --emerald-border: rgba(52, 211, 102, 0.32);
  --amber: #f5b942;
  --amber-soft: rgba(245, 185, 66, 0.14);

  /* Đổ bóng tinh tế cho khung thiết bị / cửa sổ */
  --shadow-device: 0 38px 86px -26px rgba(0, 0, 0, 0.82), 0 0 0 1px rgba(255, 255, 255, 0.09);
  --shadow-window: 0 28px 64px -26px rgba(0, 0, 0, 0.72), 0 0 0 1px rgba(255, 255, 255, 0.08);

  color-scheme: dark;
}

/* ======================== LIGHT THEME ======================== */
[data-theme="light"] {
  /* Nền & Bề mặt (Giữ cố định) */
  --bg: #fafbfd;
  --bg-elevated: #ffffff;
  --bg-surface: #f2f5fa;
  --bg-subtle: rgba(15, 23, 42, 0.04);
  --bg-glass: rgba(250, 251, 253, 0.86);

  /* Đường kẻ mảnh & Viền (Giữ cố định) */
  --divider: rgba(15, 23, 42, 0.08);
  --border: rgba(15, 23, 42, 0.09);
  --border-strong: rgba(15, 23, 42, 0.17);

  /* Chữ phân cấp rõ (Giữ cố định) */
  --text: #0b0f17;
  --text-secondary: #435063;
  --text-muted: #525f73;

  /* Màu nhấn thương hiệu (Đổi đồng bộ với Dark theme nếu tùy biến) */
  --accent: #0066cc;
  --accent-text: #005bb8;
  --accent-hover: #0052a3;
  --accent-soft: rgba(0, 102, 204, 0.09);
  --accent-border: rgba(0, 102, 204, 0.3);

  /* Màu trạng thái ngữ nghĩa */
  --emerald: #15803d;
  --emerald-soft: rgba(21, 128, 61, 0.1);
  --emerald-border: rgba(21, 128, 61, 0.28);
  --amber: #c27803;
  --amber-soft: rgba(217, 119, 6, 0.12);

  --shadow-device: 0 32px 72px -24px rgba(15, 23, 42, 0.2), 0 0 0 1px rgba(15, 23, 42, 0.08);
  --shadow-window: 0 24px 56px -24px rgba(15, 23, 42, 0.16), 0 0 0 1px rgba(15, 23, 42, 0.08);

  color-scheme: light;
}
```

> **Lưu ý kỹ thuật quan trọng về đường kẻ (Tailwind v4 / CSS):**
> Luôn gán tường minh màu cho `divide-y` hoặc đường viền bằng `var(--divider)` (ví dụ `divide-[var(--divider)]` hoặc `border-color: var(--divider)`). Tránh để trình duyệt lấy `currentColor` gây đường kẻ đen/trắng gắt.

### 2.3. Thang kích thước chữ & Phân cấp (Typography Scale)

| Vai trò | Tailwind Classes chuẩn | Thông số CSS tương đương | Quy tắc dùng |
| :--- | :--- | :--- | :--- |
| **Hero H1** | `text-4xl font-semibold tracking-[-0.04em] sm:text-6xl lg:text-[72px] lg:leading-[1.03]` | `36px → 72px`, weight `600`, letter-spacing `-0.04em` | Duy nhất 1 thẻ `<h1>` mỗi trang; chia 2 dòng tương phản (`--text` và `--text-secondary`). |
| **Section Eyebrow** | `mb-3 text-xs font-semibold uppercase tracking-[0.14em]` | `12px`, weight `600`, uppercase, spacing `0.14em`, màu `var(--accent-text)` | Nhãn ngắn 2–4 từ định vị chủ đề section. |
| **Section H2** | `text-3xl font-semibold tracking-tight sm:text-5xl sm:leading-[1.08]` | `30px → 48px`, weight `600`, line-height `1.08` | 1 thông điệp lợi ích chính cho mỗi section. |
| **Sub-Heading H3** | `text-lg font-semibold tracking-tight sm:text-xl` | `18px → 20px`, weight `600` | Tiêu đề từng tính năng / từng tình huống sử dụng. |
| **Body Lead** | `text-base leading-relaxed sm:text-lg` | `16px → 18px`, line-height `1.625`, màu `var(--text-secondary)` | Mô tả dưới Hero H1 hoặc mô tả section. |
| **Body Copy** | `text-sm leading-relaxed` | `14px`, line-height `1.625`, màu `var(--text-secondary)` | Mô tả trong lưới tính năng, tình huống, FAQ. |
| **Caption / Scope Note** | `text-xs leading-relaxed` | `12px`, màu `var(--text-muted)` | Điều kiện sử dụng, giới hạn, chú thích kiểm thử. |
| **Big KPI Number** | `font-mono text-3xl font-semibold tracking-tight tabular-nums xl:text-[42px]` | `30px → 42px`, font mono, `tabular-nums` | Con số lớn rõ ràng + đơn vị chữ nhỏ màu `var(--accent-text)`. |

### 2.4. Khoảng cách, Nút bấm, Chuyển động & Khả năng truy cập

- **Nhịp điệu chiều dọc Section:** `py-16 sm:py-22` (`64px → 88px`), rộng tối đa `max-w-6xl mx-auto px-4 sm:px-6 lg:px-8`.
- **Ánh sáng nền Hero (`.hero-ambient`):** Tạo chiều sâu nhẹ không viền hộp:
  ```css
  .hero-ambient {
    background: radial-gradient(58% 42% at 50% 0%, color-mix(in srgb, var(--accent) 10%, transparent) 0%, transparent 100%);
  }
  ```
- **Kích thước nút bấm đồng nhất:**
  - Thanh điều hướng & nút phụ nhỏ: `h-9` (`36px` desktop), vùng chạm mobile tối thiểu `44px`.
  - Nút hành động trong card/modal: `h-10` hoặc `h-11` (`40–44px`).
  - Nút CTA chính ở Hero & Cuối trang: `h-12` (`48px`, `rounded-xl`, `px-7`).
- **Tương tác nút (`.btn-press`):** Nhấc nhẹ `-1px` khi hover, co `0.98` khi nhấn, thời gian `140ms`.
- **Chuyển động (Motion Tokens — Chỉ dùng GPU `transform` & `opacity`):**
  - `--motion-micro: 140ms`, `--motion-fast: 220ms`, `--motion-standard: 340ms`, `--motion-showcase: 560ms` với easing `cubic-bezier(0.16, 1, 0.3, 1)`.
  - Bắt buộc có `@media (prefers-reduced-motion: reduce)` tắt chuyển động và hiển thị ngay.
  - **Quy tắc chống ẩn nội dung:** Nếu dùng scroll-reveal (`opacity: 0` → `1`), mọi section nhảy bằng anchor `#id` hoặc đang ở gần viewport phải hiện ngay tức thì; phần Hero đầu trang chỉ dùng CSS keyframes để không làm chậm LCP.
- **Khả năng truy cập (Accessibility):**
  - Đổi theme Dark/Light ngay trước khi render (`data-theme` lưu `localStorage`, chống nháy trắng/đen FOUC).
  - Bắt buộc có Skip-to-content link đầu trang, `:focus-visible` rõ (`outline: 2px solid var(--accent-text); outline-offset: 2px`), và `scroll-mt-20` cho mọi section có `#id` để tránh bị thanh Navbar dính (`h-16`) che mất tiêu đề.

---

## 3. Kiến trúc Trang Linh hoạt theo Hành trình Khách hàng

Thay vì liệt kê tính năng rời rạc, sắp xếp trang theo đúng tâm lý ra quyết định của khách hàng (có thể bật/tắt hoặc điều chỉnh slot tùy loại sản phẩm):

| Thứ tự | Khu vực | Câu hỏi khách hàng cần được trả lời | Bố cục thiết kế chuẩn |
| :---: | :--- | :--- | :--- |
| **01** | **Navbar** | Đây là đâu? Các mục chính nằm ở đâu? | Thanh sticky mờ kính (`h-16`, `--bg-glass`), Logo bên trái, tối đa 4–5 link ở giữa, bên phải chỉ có nút đổi Ngôn ngữ + Sáng/Tối + 1 nút CTA chính. |
| **02** | **Hero + Trình diễn Sản phẩm** | Đây là sản phẩm gì? Cho ai? Trông nó hoạt động ra sao? | Căn giữa: 1 dòng Eyebrow trạng thái nhỏ + H1 2 dòng + 1 câu mô tả lợi ích + CTA chính (`h-12`) & CTA xem demo. Ngay bên dưới là khung trình diễn sản phẩm tương tác thật hoặc ảnh/video sản phẩm nổi bật (`max-w-[980px]`). |
| **03** | **Khả năng chính (Capabilities)** | Sản phẩm giúp tôi làm được những gì? | Tiêu đề bên trái + mô tả ngắn bên phải; bên dưới là **lưới 3 cột × 2 hàng kẻ mảnh `1px`** (6 ô đều nhau: Icon nhỏ, Số `01–06`, Tiêu đề 2–5 từ, 1–2 câu lợi ích, chân ô ghi điều kiện + link thử/xem ảnh). |
| **04** | **Xem sản phẩm thật (Product Gallery / Demo)** | Giao diện thực tế trông thế nào? | Gallery ảnh/video thực tế có nút chuyển tab rõ ràng + chú thích ngắn lợi ích mỗi màn hình; có thể mở ảnh phóng lớn (Lightbox) hoặc tab xem chế độ phụ (ví dụ CLI cho dev). |
| **05** | **Ứng dụng hằng ngày (Use Cases)** | Sản phẩm giúp gì cho công việc/cuộc sống của tôi? | **Danh sách 2 cột theo từng hàng ngang** ngăn cách bởi kẻ mảnh `divide-y` (trái: Icon + Nhãn ngữ cảnh + Tình huống thực tế; phải: Lợi ích cụ thể + lưu ý giới hạn nếu có). |
| **06** | **Hiệu suất, Tin cậy & Quyền riêng tư** | Có nhẹ/nhanh/an toàn và minh bạch không? | **Lưới 4 cột số liệu lớn** (có kèm chú thích 1 dòng về điều kiện thử nghiệm + link báo cáo gốc) + **Lưới 3 cột Quyền riêng tư & Minh bạch** bên dưới + `<details>` thu gọn cho người muốn xem sâu hơn. |
| **07** | **Bắt đầu & Tương thích** | Máy/tài khoản của tôi có dùng được không? Bắt đầu thế nào? | **3 bước đơn giản** (Đọc trong 10 giây) + danh sách ngắn yêu cầu hệ thống tối thiểu (ẩn bảng chi tiết đầy đủ vào nút mở Modal/Bảng đối chiếu). |
| **08** | **Hỏi đáp nhanh (FAQ)** | Có mất phí không? Rủi ro hay giới hạn là gì? | Bố cục 2 cột (trái: Tiêu đề + link tài liệu đầy đủ; phải: Accordion `<details>` đóng mặc định chỉ hiện câu hỏi, bấm mới mở câu trả lời 1–3 câu). |
| **09** | **Khu vực Chuyển đổi Chính** *(Linh hoạt)* | Tải ở đâu / Đăng ký thế nào / Giá ra sao? | **Lựa chọn 1 trong 3 tùy sản phẩm:**<br>• *Phần mềm cài đặt:* 3 card chọn gói (Cài chuẩn / Portable / 1 tệp), mã xác minh & Release Notes thu gọn.<br>• *SaaS / Web App:* Khối Đăng ký dùng thử miễn phí hoặc Bảng giá tối đa 3 cột thẳng hàng.<br>• *AI / Dev Tool:* Nút Bắt đầu ngay / Cài đặt nhanh + ví dụ sử dụng. |
| **10** | **Final CTA & Footer** | Tóm lại tôi nên bấm đâu? | 1 lời mời hành động gọn gàng + Footer 2 tầng đường kẻ mảnh chỉ giữ liên kết thực sự cần thiết (Tài liệu, Mã nguồn, Giấy phép, Chính sách riêng tư). |

---

## 4. Quy chuẩn Nội dung Dễ hiểu (Bắt buộc áp dụng)

> **Nguyên tắc vàng:**
> Không biến landing page thành tài liệu kỹ thuật hoặc hướng dẫn sử dụng.  
> **Giảm mật độ chữ, giữ nguyên giá trị sản phẩm.** Khách hàng phổ thông không cần biết kiến thức kỹ thuật vẫn phải hiểu sản phẩm giúp gì cho họ.

### 4.1. Công thức viết Benefit-First (Lợi ích đi trước)
Mỗi khối nội dung phải viết theo đúng thứ tự:
1. **Khách hàng làm được gì** (động từ cụ thể, quen thuộc).
2. **Lợi ích đời thực nhận được** (nhanh hơn, gọn hơn, tập trung hơn, không mất công chuyển qua lại...).
3. **Điều kiện hoặc giới hạn quan trọng** (nêu trung thực, ngắn gọn ở chân mục hoặc chú thích — không giấu).
4. **Chi tiết kỹ thuật chuyên sâu** (chuyển vào `<details>`, Modal hoặc trang Tài liệu — không đưa lên lớp đọc lướt).

### 4.2. Ngân sách Độ dài Tham khảo (Linh hoạt tự nhiên cho VI / EN)

| Thành phần | Độ dài mục tiêu | Quy tắc bắt buộc |
| :--- | :---: | :--- |
| **Hero Headline (H1)** | **4–10 từ** | Nêu thẳng sản phẩm làm gì + chạy ở đâu. Không dùng khẩu hiệu chung chung. |
| **Hero Description** | **15–30 từ** | 1 câu rõ ràng tóm tắt giá trị cốt lõi. Không nhồi danh sách thông số kỹ thuật. |
| **Section Heading (H2)** | **3–8 từ** | Mỗi section chỉ truyền tải **1 thông điệp chính**. |
| **Section Description** | **10–25 từ** | Làm rõ phạm vi section, không lặp lại nguyên văn H2. |
| **Feature Title (H3)** | **2–6 từ** | Cụm hành động rõ nghĩa (ví dụ: *"Chuyển ảnh và video"*, *"Nghe âm thanh trên máy tính"*). |
| **Feature Description** | **10–22 từ** | 1–2 câu ngắn, độ dài giữa 6 ô tương đối đồng đều nhau. |
| **Use Case Title & Benefit** | **12–22 từ** | Nêu tình huống đời thực + kết quả, không biến thành hướng dẫn bấm phím. |
| **FAQ Answer** | **1–3 câu** | Trả lời thẳng vào trọng tâm; câu trả lời chi tiết dẫn link sang tài liệu. |
| **Nút CTA** | **2–5 từ** | Động từ rõ ràng (*"Tải về miễn phí"*, *"Dùng thử ngay"*, *"Xem ảnh thật"*). |

### 4.3. Phân tầng Thông tin 3 Cấp độ (Progressive Disclosure)
- **Cấp độ 1 — Đọc lướt (Scan):** Tiêu đề lớn + 1 câu lợi ích + ảnh/demo sản phẩm + CTA chính. Người xem chỉ mất 5 giây để hiểu sản phẩm.
- **Cấp độ 2 — Khám phá (Explore):** Chuyển tab tương tác, ảnh chụp thật, câu trả lời FAQ khi bấm mở, chú thích điều kiện ngắn.
- **Cấp độ 3 — Tìm hiểu sâu (Deep Dive):** Bảng thông số kiểm thử chi tiết trong `<details>`, mã kiểm tra toàn vẹn (SHA-256), hướng dẫn CLI, tài liệu kiến trúc trên GitHub/Docs.

### 4.4. Quy tắc Loại bỏ Thuật ngữ & Minh bạch Thông tin (Anti-Jargon & Honesty)

**A. Dịch thuật ngữ kỹ thuật sang ngôn ngữ phổ thông:**
Khi viết cho khu vực giới thiệu sản phẩm chính (Hero, Tính năng, Tình huống sử dụng, Hiệu suất & Quyền riêng tư), hãy thay thuật ngữ bằng lợi ích dễ hiểu:

| ❌ Tránh viết trên lớp đọc lướt | ✅ Cách diễn đạt phổ thông nên dùng |
| :--- | :--- |
| Tên giao thức/bộ giải mã (`RTP`, `DXVA`, `NV12`, `WASAPI`, `WebRTC`, `AES-256`...) | Kết nối trực tiếp / Tận dụng đồ họa sẵn có / Phát qua loa máy tính / Bảo mật dữ liệu riêng tư |
| Định dạng/thông số chi tiết (`.HEIC, .JPG, .MOV`, `144 Hz`, `P95 latency`, `CPU nền`, `rò rỉ RAM`, `soak test`) | Ảnh và video chất lượng nguyên bản / Hình ảnh mượt mà / Tiết kiệm bộ nhớ / Kiểm thử ổn định |
| Tên phím tắt dày đặc (`Ctrl+Shift+F`, `Ctrl+Shift+S`, `Ctrl+C/V`) | Thao tác nhanh, sao chép nội dung hai chiều, xem thông số khi cần |
| Tên cơ chế nội bộ (`Telemetry`, `SBOM`, tên giấy phép chi tiết trong đoạn marketing) | Không thu thập dữ liệu sử dụng / Công khai trên GitHub để mọi người kiểm tra |
| Thuật ngữ chuyên ngành (`Hot-Swap`, `Zero-WDA`, `Infinite GOP`, `Lưới 4 cột`) | Tự chuyển kết nối khi cắm hoặc rút cáp / Không cần cài thêm ứng dụng phụ |

*(Lưu ý: Không xóa bỏ các thông số xác minh như mã kiểm tra file, phiên bản hệ điều hành, báo cáo đo hay giấy phép khỏi **khu vực tải về / xác minh bản phát hành** và **tài liệu kỹ thuật**.)*

**B. Điều cấm khi viết nội dung:**
1. **Không dùng từ quảng cáo sáo rỗng vô căn cứ:** *"đột phá"*, *"cách mạng"*, *"hoàn hảo"*, *"tốt nhất thị trường"*, *"vượt trội"*.
2. **Không tuyên bố tuyệt đối sai sự thật:** Không hứa *"chạy mượt trên mọi máy"*, *"không bao giờ lỗi"*, *"độ trễ bằng 0"*, *"bảo mật 100% tuyệt đối"*. Mọi con số đo kiểm phải đi kèm **chú thích điều kiện thực tế** (cấu hình máy đo, thời lượng, và lưu ý rằng trải nghiệm thực tế phụ thuộc thiết bị người dùng).
3. **Không ẩn điều kiện bắt buộc:** Nếu tính năng yêu cầu hệ điều hành tối thiểu, thiết bị hỗ trợ, mạng nội bộ, hoặc có nội dung bị giới hạn bản quyền — phải ghi rõ bằng câu ngắn ngay trong ngữ cảnh liên quan.
4. **Không lặp nội dung giữa các section:** Hero để định vị sản phẩm; Khả năng chính để liệt kê công dụng; Tình huống sử dụng để kể bối cảnh thực tế — không copy-paste cùng một đoạn văn sang nhiều khu vực.
5. **Không "rút gọn chữ" bằng cách làm xấu UI:** Không thu nhỏ cỡ chữ, không ép line-height, không rải hàng loạt tag/badge màu sắc thay cho câu văn rõ nghĩa.

---

## 5. Chuẩn Song ngữ VI / EN

Nếu website hỗ trợ song ngữ (như cấu trúc `/` cho EN và `/vi/` cho VI):
- **Tách từ điển tập trung (`i18n/vi.ts`, `i18n/en.ts` + chung `types.ts`):** Toàn bộ giao diện dùng chung 1 bộ khung component, chỉ thay dữ liệu theo ngôn ngữ.
- **Viết tự nhiên theo từng ngôn ngữ:** Không dịch máy từng chữ (*word-by-word*). Câu tiếng Việt giữ văn phong gần gũi, rõ chủ-vị; câu tiếng Anh dùng động từ mạnh, ngắn gọn (*View, Control, Share, Enjoy*).
- **Đồng bộ giá trị & điều kiện:** Cả 2 bản phải chứa đầy đủ điều kiện sử dụng, giới hạn kỹ thuật, số liệu đối chứng và liên kết như nhau.
- **Không hardcode dữ liệu phát hành:** Phiên bản (`vX.Y.Z`), dung lượng file, ngày phát hành phải lấy tự động từ API/Release hoặc tệp cấu hình phát hành dùng chung.

---

## 6. Prompt Mẫu Sẵn dùng để Tạo Website Sản phẩm Mới

Khi muốn AI dựng website giới thiệu sản phẩm mới theo đúng phong cách và chuẩn nội dung của tài liệu này, hãy đính kèm file Markdown này và điền thông tin vào mẫu dưới đây:

```markdown
Hãy xây dựng website landing page giới thiệu sản phẩm [TÊN SẢN PHẨM] dựa trên toàn bộ Design System, bố cục Cardless Editorial và Quy chuẩn Nội dung Dễ hiểu trong file `landing-page-blueprint.md`.

### 1. Thông tin sản phẩm mới
- **Tên sản phẩm:** [Tên + mô tả 1 dòng nó là gì]
- **Đối tượng sử dụng:** [Ví dụ: Nhân viên văn phòng, Designer, Nhà phát triển, Người dùng Windows/Mac/Mobile...]
- **Loại sản phẩm & Tech Stack mong muốn:** [Ví dụ: SaaS Web App / Desktop App — Next.js + Tailwind / Astro + React / HTML+CSS]
- **Ngôn ngữ:** [Song ngữ Việt / Anh, hoặc chỉ Tiếng Việt]
- **Màu nhấn thương hiệu (tùy chọn):** [Giữ nguyên xanh dương #006cd9 / #4da3ff của blueprint, HOẶC thay bằng mã màu thương hiệu mới đảm bảo tương phản AA]

### 2. Các giá trị & tính năng cốt lõi (tối đa 4–6 mục)
1. [Tính năng 1 — lợi ích cho người dùng]
2. [Tính năng 2 — lợi ích cho người dùng]
3. [Tính năng 3 — lợi ích cho người dùng]
4. [Tính năng 4 — lợi ích cho người dùng]
5. [Tính năng 5 (nếu có)]
6. [Tính năng 6 (nếu có)]

### 3. Trình diễn sản phẩm & Hành động chuyển đổi chính (CTA)
- **Hero Visual:** [Mô tả ảnh chụp thật / interactive demo / video / mockup đặt dưới Hero]
- **Hành động chính (Primary CTA):** [Ví dụ: "Dùng thử miễn phí" / "Tải xuống cho Windows" / "Đặt lịch demo"]
- **Khu vực chuyển đổi cuối trang (Section 09):** [3 gói tải về / Bảng giá 3 gói / Form dùng thử]

### 4. Điều kiện, Số liệu thật & Giới hạn trung thực (Bắt buộc giữ lại)
- **Yêu cầu hệ thống / điều kiện dùng:** [Ví dụ: Windows 10+, kết nối Wi-Fi, tài khoản...]
- **Số liệu kiểm chứng (nếu có + điều kiện đo):** [Nếu chưa đo thì KHÔNG bịa số liệu; thay bằng cam kết quy trình/tính minh bạch]
- **Giới hạn hiện tại cần báo trước:** [Ví dụ: Chưa hỗ trợ nền tảng X, nội dung bản quyền...]

### 5. Yêu cầu bắt buộc khi viết & code
- Tuân thủ 100% bảng màu nền/chữ/viền `--bg`, `--text`, `--divider`, cặp font `Space Grotesk Variable` + `Fira Code Variable`, đường kẻ mảnh `1px` và phong cách không-card (Cardless Editorial).
- Tự động loại bỏ toàn bộ thuật ngữ kỹ thuật khó hiểu ở các section đọc lướt (Hero, Tính năng, Tình huống sử dụng, Cam kết tin cậy); viết theo ngôn ngữ phổ thông, độ dài ngắn gọn và cân đối giữa các ô.
- Tuyệt đối không dùng văn quảng cáo sáo rỗng hay cam kết tuyệt đối vô căn cứ.
- Đảm bảo Dark mode mặc định + Light mode, focus-visible rõ ràng, responsive từ 320px–1920px không tràn ngang.
```

---

## 7. Checklist Nghiệm thu Trước khi Phát hành (Quality Gate)

Trước khi chốt website mới, kiểm tra đủ 4 nhóm sau:

1. **Bài kiểm tra 5 giây (Người dùng phổ thông):**
   - [ ] Nhìn lướt Hero trong 5 giây có hiểu ngay sản phẩm là gì, chạy trên đâu và giải quyết việc gì không?
   - [ ] Toàn bộ mục Tính năng, Tình huống dùng và Quyền riêng tư có loại bỏ sạch thuật ngữ chuyên ngành gây rối mắt chưa?
   - [ ] Không có đoạn văn nào dài quá 2–3 dòng ở lớp đọc lướt?

2. **Tính trung thực & Đầy đủ thông tin:**
   - [ ] Không có con số hay cam kết tuyệt đối bịa đặt hoặc thiếu ngữ cảnh đo?
   - [ ] Các điều kiện bắt buộc và giới hạn quan trọng vẫn hiển thị rõ, không bị giấu mất?
   - [ ] Các section không lặp lại nguyên văn nội dung của nhau?

3. **Thẩm mỹ Cardless Editorial & Font:**
   - [ ] Giữ đúng font `Space Grotesk` + `Fira Code` (hiển thị dấu tiếng Việt không bị lỗi glyph fallback)?
   - [ ] Đường kẻ `1px` dùng đúng `var(--divider)` mềm mại cả trên nền Dark và Light (không bị đường kẻ đen/trắng gắt)?
   - [ ] Không thêm card bo góc thừa thãi, không rải badge trang trí lộn xộn?

4. **Kỹ thuật, Responsive & Accessibility:**
   - [ ] Đạt tương phản chữ AA trên cả Dark & Light mode.
   - [ ] Mobile `320px–375px` và Desktop `1280px–1920px`: **0 lỗi tràn ngang**, nút chạm tối thiểu `44px` trên mobile.
   - [ ] Nhảy đến mọi `#section` không bị kẹt ở trạng thái ẩn (`opacity: 0`) hay bị thanh Navbar che mất tiêu đề.
   - [ ] `0` lỗi console / hydration mismatch khi tải trang.
