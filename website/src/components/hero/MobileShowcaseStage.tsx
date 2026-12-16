import React, { type ComponentProps } from 'react';
import { Folder, Keyboard, Music, RotateCw, Smartphone, SlidersHorizontal } from 'lucide-react';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import { GlassTabs } from '@/components/liquid-glass/glass-tabs';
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

        {/* Row 2: Centered Full-Width Liquid Glass Segmented Mode Toggle */}
        <GlassTabs<'phone' | 'hub'>
          aria-label={isVi ? 'Chọn màn hình trải nghiệm' : 'Choose showcase view'}
          value={mobilePane}
          onValueChange={onSetMobilePane}
          size="lg"
          tone="dark"
          highlightClassName="bg-[#0a84ff]"
          className="w-full rounded-2xl border border-white/10 bg-[#121929] p-1 [&_button]:flex-1 [&_button]:rounded-xl [&_button[aria-checked=true]]:text-white"
          options={[
            {
              value: 'phone',
              label: <span className="truncate">{copy.mobileSwitchPhone}</span>,
              icon: <Smartphone className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
            },
            {
              value: 'hub',
              label: <span className="truncate">{copy.mobileSwitchHub}</span>,
              icon: <SlidersHorizontal className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
            },
          ]}
        />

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
              <GlassButton
                key={item.id}
                material={item.active ? 'tinted' : 'clear'}
                size="md"
                pull={false}
                onClick={() => triggerQuickPreset(item.id)}
                icon={<Icon className="h-3.5 w-3.5 shrink-0 text-sky-400" aria-hidden="true" />}
                iconPosition="start"
                className={`h-11 w-full rounded-xl px-3 text-xs ${
                  item.active
                    ? 'border border-[#0a84ff]/70 bg-[#0a84ff]/25 text-white'
                    : 'border-white/12 bg-white/5 text-slate-200'
                }`}
              >
                <span className="truncate">{item.label}</span>
              </GlassButton>
            );
          })}
        </div>
      </div>
    </div>
  );
}
