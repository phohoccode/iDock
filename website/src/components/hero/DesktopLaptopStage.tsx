import { type ComponentProps } from 'react';
import ControlHubWindow from './ControlHubWindow';
import FloatingPhoneWindow from './FloatingPhoneWindow';
import type { TransportChannel } from './types';

interface DesktopLaptopStageProps {
  connected: boolean;
  channel: TransportChannel;
  landscape: boolean;
  controlHubProps: ComponentProps<typeof ControlHubWindow>;
  phoneWindowProps: ComponentProps<typeof FloatingPhoneWindow>;
}

/** Desktop presentation: code-drawn Windows 11 Ultrabook running iDock side by side. */
export default function DesktopLaptopStage({
  connected,
  channel,
  landscape,
  controlHubProps,
  phoneWindowProps,
}: DesktopLaptopStageProps) {
  return (
    <div className="hidden md:block">
      {/* Ultrabook Screen Lid */}
      <div className="px-5">
        <div className="laptop-lid relative overflow-hidden rounded-t-[24px] p-[13px] pb-[14px]">
          {/* Top Camera Lens */}
          <div className="mb-2 flex items-center justify-center">
            <span
              className="flex h-2 w-2 items-center justify-center rounded-full bg-slate-800 ring-1 ring-white/10"
              aria-hidden="true"
            >
              <span className="h-1 w-1 rounded-full bg-sky-400/75" />
            </span>
          </div>

          {/* Windows 11 Desktop Display */}
          <div
            className="relative flex aspect-[16/10] w-full flex-col overflow-hidden rounded-[12px] border border-white/10"
            style={{ background: 'radial-gradient(92% 90% at 22% 18%, #1a3566 0%, #0d1629 48%, #070b14 100%)' }}
          >
            {/* Soft Windows Bloom Glow */}
            <div
              className="pointer-events-none absolute inset-0 opacity-75"
              style={{
                background:
                  'radial-gradient(50% 60% at 72% 52%, rgba(14, 165, 233, 0.18) 0%, transparent 70%), radial-gradient(45% 55% at 28% 72%, rgba(52, 211, 102, 0.1) 0%, transparent 72%)',
              }}
              aria-hidden="true"
            />

            {/* Subtle Blurred Background App Window (PC Workspace Context) */}
            <div
              className="pointer-events-none absolute top-[6%] left-[3%] hidden h-[76%] w-[44%] overflow-hidden rounded-xl border border-white/10 bg-slate-900/50 shadow-2xl backdrop-blur-md lg:block"
              aria-hidden="true"
            >
              <div className="flex items-center justify-between border-b border-white/10 bg-white/[0.03] px-3 py-2">
                <div className="flex items-center gap-1.5">
                  <span className="h-2 w-2 rounded-full bg-white/20" />
                  <span className="h-2 w-2 rounded-full bg-white/20" />
                  <span className="h-2 w-16 rounded-full bg-white/15" />
                </div>
                <div className="h-1.5 w-10 rounded-full bg-white/10" />
              </div>
              <div className="space-y-2.5 p-4 opacity-50">
                <div className="h-2.5 w-2/3 rounded bg-sky-300/20" />
                <div className="h-2 w-5/6 rounded bg-white/10" />
                <div className="h-2 w-4/5 rounded bg-white/10" />
                <div className="mt-4 grid grid-cols-2 gap-2">
                  <div className="h-14 rounded-lg border border-white/10 bg-white/[0.03]" />
                  <div className="h-14 rounded-lg border border-white/10 bg-white/[0.03]" />
                </div>
              </div>
            </div>

            {/* Active App Windows Workspace */}
            <div
              className={`relative z-10 flex min-h-0 flex-1 items-center justify-center px-6 py-4 ${
                landscape ? 'gap-3 lg:gap-5' : 'gap-4 lg:gap-8'
              }`}
            >
              <div
                className={`flex h-[94%] shrink-0 items-center justify-center ${
                  landscape ? 'w-[290px] lg:w-[308px]' : 'w-[305px] lg:w-[326px]'
                }`}
              >
                <ControlHubWindow {...controlHubProps} />
              </div>

              {/* Live Mirror Link Axis */}
              <div className="hidden shrink-0 flex-col items-center gap-1.5 lg:flex" aria-hidden="true">
                <span
                  className="h-8 w-px"
                  style={{ background: 'linear-gradient(180deg, transparent, rgba(255,255,255,0.24), transparent)' }}
                />
                <span
                  className="inline-flex items-center gap-1.5 rounded-full border bg-slate-950/80 px-2.5 py-1 font-mono text-[10px] font-medium backdrop-blur-sm"
                  style={{
                    borderColor: connected ? 'rgba(52, 211, 102, 0.35)' : 'rgba(255, 255, 255, 0.14)',
                    color: connected ? '#34d366' : '#94a3b8',
                  }}
                >
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${
                      connected ? 'animate-pulse-soft bg-emerald-400' : 'bg-slate-500'
                    }`}
                  />
                  {connected ? (controlHubProps.locale === 'vi' ? 'Đang nối' : 'Live') : (controlHubProps.locale === 'vi' ? 'Chưa nối' : 'Offline')}
                </span>
                <span className="font-mono text-[9px] text-slate-300/80">
                  {channel === 'airplay' ? 'AirPlay' : channel === 'wifi' ? 'Wi-Fi' : 'USB'}
                </span>
                <span
                  className="h-8 w-px"
                  style={{ background: 'linear-gradient(180deg, transparent, rgba(255,255,255,0.24), transparent)' }}
                />
              </div>

              <div className="flex shrink-0 items-center justify-center">
                <FloatingPhoneWindow {...phoneWindowProps} />
              </div>
            </div>

            {/* Windows 11 Frosted Taskbar */}
            <div
              className="relative z-10 flex h-9 shrink-0 items-center justify-between border-t border-white/10 bg-slate-950/80 px-5 text-[10px] text-slate-300 backdrop-blur-md"
              aria-hidden="true"
            >
              <div className="flex items-center gap-1.5 font-mono text-[9px] text-slate-400">
                <span className={`h-1.5 w-1.5 rounded-full ${connected ? 'bg-emerald-400' : 'bg-slate-500'}`} />
                <span>{connected ? (controlHubProps.locale === 'vi' ? 'iDock đang chạy' : 'iDock Active') : (controlHubProps.locale === 'vi' ? 'iDock đang chờ' : 'iDock Idle')}</span>
              </div>

              <div className="flex items-center gap-3">
                <span className="grid h-4 w-4 grid-cols-2 gap-[1.5px]">
                  <span className="rounded-[1px] bg-sky-400" />
                  <span className="rounded-[1px] bg-sky-400" />
                  <span className="rounded-[1px] bg-sky-500" />
                  <span className="rounded-[1px] bg-sky-500" />
                </span>
                <span className="inline-flex h-5 w-24 items-center rounded-full border border-white/10 bg-white/8 px-2.5 text-[9px] text-slate-400">
                  Search
                </span>
                <span className="relative flex h-6 w-6 items-center justify-center rounded-md bg-sky-500/20 ring-1 ring-sky-400/50">
                  <span className="h-3 w-2 rounded-[2px] border border-sky-300 bg-sky-400/30" />
                  <span className="absolute -bottom-0.5 h-[2px] w-2.5 rounded-full bg-sky-400" />
                </span>
                <span className="h-5 w-5 rounded-md bg-white/10" />
                <span className="h-5 w-5 rounded-md bg-white/10" />
              </div>

              <div className="flex items-center gap-2 font-mono text-[10px] tabular-nums text-slate-300">
                <span>{channel === 'usb' ? 'USB' : channel === 'airplay' ? 'AirPlay' : 'Wi-Fi'}</span>
                <span>13:04</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Ultrabook Aluminum Chassis Base + Thumb Scoop Notch */}
      <div className="laptop-base relative mx-auto -mt-[1px] h-4 w-full rounded-b-[20px]" aria-hidden="true">
        <div className="mx-auto h-1.5 w-24 rounded-b-md bg-black/35" />
      </div>
      <div className="pointer-events-none mx-auto -mt-1 h-6 w-[90%] rounded-full bg-black/35 blur-md" aria-hidden="true" />
    </div>
  );
}
