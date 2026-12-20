import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';

const preview = (vi) => `
<svg width="1200" height="630" viewBox="0 0 1200 630" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1200" y2="630" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#090B10"/>
      <stop offset="60%" stop-color="#0E1422"/>
      <stop offset="100%" stop-color="#090B10"/>
    </linearGradient>
    <radialGradient id="glow1" cx="24%" cy="20%" r="48%">
      <stop offset="0%" stop-color="#0A84FF" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#0A84FF" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glow2" cx="82%" cy="76%" r="45%">
      <stop offset="0%" stop-color="#30D158" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#30D158" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="iconGrad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0A84FF"/>
      <stop offset="100%" stop-color="#0052CC"/>
    </linearGradient>
  </defs>

  <rect width="1200" height="630" fill="url(#bg)"/>
  <rect width="1200" height="630" fill="url(#glow1)"/>
  <rect width="1200" height="630" fill="url(#glow2)"/>
  <rect x="24" y="24" width="1152" height="582" rx="28" fill="none" stroke="rgba(255,255,255,0.09)" stroke-width="2"/>

  <!-- Brand Icon -->
  <rect x="76" y="76" width="56" height="56" rx="14" fill="url(#iconGrad)"/>
  <rect x="93" y="86" width="22" height="36" rx="5.5" fill="none" stroke="#FFFFFF" stroke-width="3"/>
  <line x1="100" y1="92" x2="108" y2="92" stroke="#FFFFFF" stroke-width="2.5" stroke-linecap="round"/>
  <circle cx="104" cy="115" r="2" fill="#30D158"/>

  <text x="150" y="114" fill="#F4F6FA" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="32" font-weight="700">iDock</text>
  <rect x="262" y="88" width="265" height="32" rx="16" fill="rgba(48,209,88,0.14)" stroke="rgba(48,209,88,0.35)"/>
  <circle cx="282" cy="104" r="5" fill="#30D158"/>
  <text x="298" y="110" fill="#30D158" font-family="Segoe UI, Arial, sans-serif" font-size="16" font-weight="600">${vi ? 'Miễn phí · Mã nguồn mở' : 'Free · Open source'}</text>

  <!-- Main Title -->
  <text x="76" y="226" fill="#F4F6FA" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="60" font-weight="700" letter-spacing="-1.5">${vi ? 'Điều khiển iPhone' : 'Control your iPhone'}</text>
  <text x="76" y="296" fill="#9CA6B8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="60" font-weight="700" letter-spacing="-1.5">${vi ? 'ngay trên Windows.' : 'right on Windows.'}</text>

  <!-- Subtitle -->
  <text x="76" y="362" fill="#9CA6B8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="24">${vi ? 'Dùng chuột và bàn phím, nghe qua loa máy tính.' : 'Use your mouse, keyboard and computer speakers.'}</text>
  <text x="76" y="398" fill="#9CA6B8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="24">${vi ? 'Lưu ảnh gốc và chuyển tệp qua cáp hoặc Wi-Fi.' : 'Save original photos and move files over USB or Wi-Fi.'}</text>

  <!-- Metrics Pills -->
  <rect x="76" y="458" width="180" height="84" rx="16" fill="#131823" stroke="rgba(255,255,255,0.1)"/>
  <text x="98" y="496" fill="#F4F6FA" font-family="Segoe UI, Arial, sans-serif" font-size="26" font-weight="700">${vi ? 'Xem' : 'View'}</text>
  <text x="98" y="524" fill="#A8B4C8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="15">${vi ? 'Màn hình iPhone' : 'iPhone screen'}</text>

  <rect x="274" y="458" width="180" height="84" rx="16" fill="#131823" stroke="rgba(255,255,255,0.1)"/>
  <text x="296" y="496" fill="#0A84FF" font-family="Segoe UI, Arial, sans-serif" font-size="26" font-weight="700">${vi ? 'Nghe' : 'Listen'}</text>
  <text x="296" y="524" fill="#A8B4C8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="15">${vi ? 'Loa và tai nghe' : 'PC audio'}</text>

  <rect x="472" y="458" width="180" height="84" rx="16" fill="#131823" stroke="rgba(255,255,255,0.1)"/>
  <text x="494" y="496" fill="#30D158" font-family="Segoe UI, Arial, sans-serif" font-size="26" font-weight="700">${vi ? 'Lưu' : 'Save'}</text>
  <text x="494" y="524" fill="#A8B4C8" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="15">${vi ? 'Ảnh và video' : 'Photos and videos'}</text>

  <!-- Stylized Floating Titanium iPhone Pro Right -->
  <rect x="860" y="96" width="236" height="444" rx="44" fill="#2A2F3A" stroke="rgba(255,255,255,0.28)" stroke-width="3"/>
  <rect x="872" y="108" width="212" height="420" rx="34" fill="#0B1326"/>
  <rect x="936" y="124" width="84" height="22" rx="11" fill="#000000"/>
  <circle cx="1004" cy="135" r="4" fill="#30D158"/>
  <rect x="894" y="176" width="168" height="114" rx="20" fill="rgba(10,132,255,0.18)" stroke="rgba(56,189,248,0.35)"/>
  <text x="912" y="210" fill="#38BDF8" font-family="Segoe UI, Arial, sans-serif" font-size="13">${vi ? 'Đã kết nối' : 'Connected'}</text>
  <text x="912" y="240" fill="#FFFFFF" font-family="Inter, Segoe UI, Arial, sans-serif" font-size="20" font-weight="700">${vi ? 'iPhone' : 'iPhone'}</text>
  <text x="912" y="268" fill="#30D158" font-family="Segoe UI, Arial, sans-serif" font-size="14">${vi ? 'Qua Wi-Fi' : 'Over Wi-Fi'}</text>
  <rect x="894" y="314" width="168" height="72" rx="16" fill="rgba(255,255,255,0.06)" stroke="rgba(255,255,255,0.1)"/>
  <text x="912" y="344" fill="#9CA6B8" font-family="Segoe UI, Arial, sans-serif" font-size="13">${vi ? 'Âm thanh' : 'Audio'}</text>
  <text x="912" y="368" fill="#F4F6FA" font-family="Segoe UI, Arial, sans-serif" font-size="13">${vi ? 'Loa máy tính' : 'PC speakers'}</text>
  <rect x="934" y="508" width="88" height="5" rx="2.5" fill="rgba(255,255,255,0.65)"/>

  <text x="76" y="582" fill="#A8B4C8" font-family="Segoe UI, Arial, sans-serif" font-size="15">github.com/phohoccode/iDock · MIT / Apache-2.0</text>
</svg>
`;

for (const locale of ['en', 'vi']) {
  const file = locale === 'vi' ? 'og-image-vi.png' : 'og-image.png';
  const outPath = path.resolve(process.cwd(), 'public', file);
  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  await sharp(Buffer.from(preview(locale === 'vi'))).png({ compressionLevel: 9 }).toFile(outPath);
  console.log('[generate-og] Generated ' + file);
}
