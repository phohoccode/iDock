import React, { type ComponentProps } from 'react';
import { Folder, Keyboard, Music, RotateCw, Smartphone, SlidersHorizontal } from 'lucide-react';
import ControlHubWindow from './ControlHubWindow';
import FloatingPhoneWindow from './FloatingPhoneWindow';
import type { HeroSimCopy, PhoneApp, TransportChannel } from './types';
import type { HeroPresetId } from './useHeroStage';

interface MobileShowcaseStageProps {
  locale: 'en' | 'vi';
  copy: HeroSimCopy;
  connected: boolean;
  channel: TransportChannel;
  landscape: boolean;
  activeApp: PhoneApp;
  musicPlaying: boolean;
  mobilePane: 'hub' | 'phone';
  onSetMobilePane: (pane: 'hub' | 'phone') => void;
  onApplyPreset: (preset: HeroPresetId) => void;
  controlHubProps: ComponentProps<typeof ControlHubWindow>;
  phoneWindowProps: ComponentProps<typeof FloatingPhoneWindow>;
}

/** Mobile-first direct product showcase sharing live Hero state without a cramped laptop chassis. */
export default function MobileShowcaseStage({
  locale,
  copy,
  connected,
  channel,
  landscape,
  activeApp,
  musicPlaying,
  mobilePane,
  onSetMobilePane,
  onApplyPreset,
  controlHubProps,
  phoneWindowProps,
}: MobileShowcaseStageProps) {
  const isVi = locale === 'vi';
  const channelLabel = channel === 'airplay' ? 'AirPlay' : channel === 'usb' ? 'USB' : 'Wi-Fi';

  const quickPresets: Array<{
    id: HeroPresetId;
    label: string;
    active: boolean;
    icon: React.ComponentType<{ className?: string }>;
  }> = [
    {
      id: 'display',
      label: isVi ? 'Xoay 90°' : 'Rotate 90°',
      active: landscape,
      icon: RotateCw,
    },
    {
      id: 'input',
      label: isVi ? 'Gõ chữ' : 'Type text',
      active: activeApp === 'notes',
      icon: Keyboard,
    },
    {
      id: 'audio',
      label: isVi ? 'Nghe nhạc' : 'PC Audio',
      active: activeApp === 'music' && musicPlaying,
      icon: Music,
    },
    {
      id: 'photos',
      label: isVi ? 'Ảnh & Tệp' : 'Photos & Files',
      active: mobilePane === 'hub' && controlHubProps.hubTab === 'files',
      icon: Folder,
    },
  ];

  const triggerQuickPreset = (id: HeroPresetId) => {
    onApplyPreset(id);
    if (id === 'photos' || id === 'files') {
      onSetMobilePane('hub');
    } else {
      onSetMobilePane('phone');
    }
  };

  return (
    <div className="md:hidden">
      <div
        className="relative overflow-hidden rounded-3xl border px-3.5 pt-3.5 pb-4 shadow-xl"
        style={{
          borderColor: 'var(--border-strong)',
          backgroundColor: '#0b101b',
        }}
      >
        {/* Row 1: Crisp Live Telemetry Strip */}
        <div className="flex items-center justify-between gap-2 pb-2.5">
          <span
            className="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 font-mono text-[10px] font-medium"
            style={{
              borderColor: connected ? 'rgba(52, 211, 102, 0.35)' : 'rgba(255, 255, 255, 0.14)',
              backgroundColor: 'rgba(15, 23, 42, 0.85)',
              color: connected ? '#34d366' : '#94a3b8',
            }}
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                connected ? 'animate-pulse-soft bg-emerald-400' : 'bg-slate-500'
              }`}
            />
            <span>
              {connected
                ? `${isVi ? 'Đang nối' : 'Live'} · ${channelLabel}`
                : isVi
                ? 'Chưa nối'
                : 'Offline'}
            </span>
          </span>
          <span className="font-mono text-[10px] text-slate-400">
            iPhone 16 Pro · iDock
          </span>
        </div>

        {/* Row 2: Centered Full-Width Segmented Mode Toggle */}
        <div
          role="tablist"
          aria-label={isVi ? 'Chọn màn hình trải nghiệm' : 'Choose showcase view'}
          className="grid w-full grid-cols-2 gap-1 rounded-2xl border border-white/10 bg-[#121929] p-1"
        >
          <button
            type="button"
            role="tab"
            aria-selected={mobilePane === 'phone'}
            onClick={() => onSetMobilePane('phone')}
            className="flex min-h-[42px] cursor-pointer items-center justify-center gap-1.5 rounded-xl px-3 text-xs font-semibold transition-colors"
            style={{
              backgroundColor: mobilePane === 'phone' ? '#0a84ff' : 'transparent',
              color: mobilePane === 'phone' ? '#ffffff' : '#9aa6bc',
            }}
          >
            <Smartphone className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            <span className="truncate">{copy.mobileSwitchPhone}</span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={mobilePane === 'hub'}
            onClick={() => onSetMobilePane('hub')}
            className="flex min-h-[42px] cursor-pointer items-center justify-center gap-1.5 rounded-xl px-3 text-xs font-semibold transition-colors"
            style={{
              backgroundColor: mobilePane === 'hub' ? '#0a84ff' : 'transparent',
              color: mobilePane === 'hub' ? '#ffffff' : '#9aa6bc',
            }}
          >
            <SlidersHorizontal className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            <span className="truncate">{copy.mobileSwitchHub}</span>
          </button>
        </div>

        {/* Direct Interactive Surface (Full-Size Touch Ready, Crisp Pixel Rendering) */}
        <div
          className={`mt-3 flex items-center justify-center py-1 ${
            mobilePane === 'hub' ? 'min-h-[505px]' : landscape ? 'min-h-[200px]' : 'min-h-[436px]'
          }`}
        >
          {mobilePane === 'phone' ? (
            <div className="flex items-center justify-center">
              <FloatingPhoneWindow {...phoneWindowProps} />
            </div>
          ) : (
            <div className="h-[505px] w-full max-w-[344px]">
              <ControlHubWindow {...controlHubProps} />
            </div>
          )}
        </div>

        {/* One-Thumb Quick Feature Triggers */}
        <div className="mt-3 grid grid-cols-2 gap-2 border-t border-white/10 pt-3">
          {quickPresets.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => triggerQuickPreset(item.id)}
                className="flex min-h-[44px] cursor-pointer items-center justify-center gap-2 rounded-xl border px-3 text-xs font-semibold transition-all active:scale-[0.97]"
                style={{
                  borderColor: item.active ? 'rgba(10, 132, 255, 0.7)' : 'rgba(255, 255, 255, 0.12)',
                  backgroundColor: item.active ? 'rgba(10, 132, 255, 0.2)' : 'rgba(255, 255, 255, 0.04)',
                  color: item.active ? '#ffffff' : '#cbd5e1',
                }}
              >
                <Icon className="h-3.5 w-3.5 shrink-0 text-sky-400" aria-hidden="true" />
                <span className="truncate">{item.label}</span>
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
