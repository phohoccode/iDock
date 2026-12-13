import { useState } from 'react';
import { BellOff, Check, Globe, Lock, ShieldCheck, Volume2, Wifi } from 'lucide-react';

export function SafariApp({ locale, landscape }: { locale: 'en' | 'vi'; landscape: boolean }) {
  const isVi = locale === 'vi';
  const [site, setSite] = useState<'idock' | 'github' | 'docs'>('idock');

  const urls = {
    idock: 'idock.phohoccode.dev',
    github: 'github.com/phohoccode/iDock',
    docs: 'idock.dev/compatibility',
  };

  return (
    <div className="flex h-full w-full flex-col justify-between bg-[#0f172a] pt-8 pb-5 text-white">
      {/* Page Viewport */}
      <div className="thin-scrollbar surface-scroll-dark min-h-0 flex-1 overflow-y-auto px-3 py-2">
        <div className="flex items-center gap-1.5 border-b border-white/10 pb-2">
          <Globe className="h-3.5 w-3.5 text-sky-400" />
          <span className="text-[10.5px] font-semibold">
            {site === 'idock'
              ? 'iDock v0.5.0'
              : site === 'github'
              ? 'phohoccode/iDock'
              : isVi
              ? 'Hướng dẫn tương thích'
              : 'Compatibility Guide'}
          </span>
        </div>

        <div className={`mt-2 space-y-2 ${landscape ? 'grid grid-cols-2 gap-2 space-y-0' : ''}`}>
          <div className="rounded-xl border border-sky-400/25 bg-sky-500/10 p-2.5">
            <div className="text-[9.5px] font-semibold text-sky-300">
              {site === 'idock'
                ? isVi
                  ? 'Điều khiển iPhone trên Windows'
                  : 'Control iPhone on Windows'
                : site === 'github'
                ? isVi
                  ? 'Mã nguồn mở miễn phí · MIT / Apache-2.0'
                  : 'Free Open Source · MIT / Apache-2.0'
                : isVi
                ? 'Kết nối USB & Wi-Fi + AirPlay'
                : 'USB & Wi-Fi + AirPlay'}
            </div>
            <p className="mt-1 text-[8.5px] leading-relaxed text-slate-300">
              {site === 'idock'
                ? isVi
                  ? 'Màn hình siêu nét, nghe loa máy tính, gõ tiếng Việt và chuyển nhanh USB / Wi-Fi.'
                  : 'Crisp screen mirroring, PC speaker audio, Vietnamese typing & quick USB/Wi-Fi switch.'
                : site === 'github'
                ? isVi
                  ? 'Chạy 100% trên máy bạn · Nhẹ máy · Không gửi dữ liệu ra ngoài.'
                  : '100% private on your PC · Lightweight · Zero cloud.'
                : isVi
                ? 'Dùng cho iOS 17 trở lên, không cần bẻ khóa hay cài app phức tạp.'
                : 'Works on iOS 17+, no jailbreak or extra phone apps needed.'}
            </p>
          </div>

          <div className="flex flex-wrap gap-1.5">
            {(['idock', 'github', 'docs'] as const).map((tab) => (
              <button
                key={tab}
                type="button"
                onClick={() => setSite(tab)}
                className="cursor-pointer rounded-lg border px-2 py-1 text-[8.5px] font-medium transition-colors"
                style={{
                  borderColor: site === tab ? '#38bdf8' : 'rgba(255,255,255,0.12)',
                  backgroundColor: site === tab ? 'rgba(56,189,248,0.18)' : 'rgba(255,255,255,0.04)',
                  color: site === tab ? '#e0f2fe' : '#cbd5e1',
                }}
              >
                {tab === 'idock' ? 'Home' : tab === 'github' ? 'GitHub' : 'Docs'}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* iOS Bottom Safari URL Bar */}
      <div className="shrink-0 px-2.5 pt-1">
        <div className="flex h-7 items-center justify-center gap-1.5 rounded-xl border border-white/15 bg-black/55 px-2.5 text-[9px] text-slate-200 backdrop-blur-md">
          <Lock className="h-2.5 w-2.5 text-emerald-400" />
          <span className="truncate font-mono">{urls[site]}</span>
        </div>
      </div>
    </div>
  );
}

export function IosSettingsApp({
  locale,
  channel,
  silent,
  autoMutePhone,
  pcAudioEnabled,
  onToggleSilent,
}: {
  locale: 'en' | 'vi';
  channel: 'wifi' | 'usb' | 'airplay';
  silent: boolean;
  autoMutePhone: boolean;
  pcAudioEnabled: boolean;
  onToggleSilent: () => void;
}) {
  const isVi = locale === 'vi';

  return (
    <div className="flex h-full w-full flex-col bg-[#000000] pt-8 pb-5 px-2.5 text-white">
      <div className="shrink-0 px-1 pb-1.5 text-xs font-bold">{isVi ? 'Cài đặt' : 'Settings'}</div>

      <div className="thin-scrollbar surface-scroll-dark min-h-0 flex-1 space-y-2 overflow-y-auto">
        {/* Network / CoreDevice Group */}
        <div className="divide-y divide-white/10 rounded-xl bg-[#1c1c1e] px-2.5">
          <div className="flex items-center justify-between py-2 text-[9.5px]">
            <span className="flex items-center gap-2">
              <span className="flex h-4.5 w-4.5 items-center justify-center rounded bg-sky-500">
                <Wifi className="h-2.5 w-2.5 text-white" />
              </span>
              <span>Wi-Fi</span>
            </span>
            <span className="text-zinc-400">{channel === 'usb' ? (isVi ? 'Cáp USB' : 'USB Cable') : 'Wi-Fi'}</span>
          </div>
          <div className="flex items-center justify-between py-2 text-[9.5px]">
            <span className="flex items-center gap-2">
              <span className="flex h-4.5 w-4.5 items-center justify-center rounded bg-indigo-500">
                <ShieldCheck className="h-2.5 w-2.5 text-white" />
              </span>
              <span>{isVi ? 'Chế độ nhà phát triển' : 'Developer Mode'}</span>
            </span>
            <span className="inline-flex items-center gap-0.5 text-emerald-400">
              <Check className="h-2.5 w-2.5" />
              {isVi ? 'Đã bật' : 'On'}
            </span>
          </div>
        </div>

        {/* Sound & Auto-Silence Sync Group */}
        <div className="divide-y divide-white/10 rounded-xl bg-[#1c1c1e] px-2.5">
          <div className="flex items-center justify-between py-2 text-[9.5px]">
            <span className="flex items-center gap-2">
              <span className="flex h-4.5 w-4.5 items-center justify-center rounded bg-rose-500">
                <BellOff className="h-2.5 w-2.5 text-white" />
              </span>
              <span>{isVi ? 'Chế độ Im lặng' : 'Silent Mode'}</span>
            </span>
            <button
              type="button"
              onClick={onToggleSilent}
              className="relative h-4 w-7 cursor-pointer rounded-full transition-colors"
              style={{ backgroundColor: silent ? '#30d158' : '#3a3a3c' }}
            >
              <span
                className="absolute top-0.5 h-3 w-3 rounded-full bg-white transition-all"
                style={{ left: silent ? '14px' : '2px' }}
              />
            </button>
          </div>
          <div className="flex items-center justify-between py-2 text-[9.5px]">
            <span className="flex items-center gap-2">
              <span className="flex h-4.5 w-4.5 items-center justify-center rounded bg-emerald-500">
                <Volume2 className="h-2.5 w-2.5 text-white" />
              </span>
              <span>{isVi ? 'Loa máy iPhone' : 'Phone Speaker'}</span>
            </span>
            <span className="text-[8.5px] text-zinc-400">
              {pcAudioEnabled && autoMutePhone ? (isVi ? 'Đã hạ (0%)' : 'Auto-muted') : isVi ? 'Đang bật' : 'Active'}
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
