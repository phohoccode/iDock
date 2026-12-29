import { RefreshCw } from 'lucide-react';
import { UiButton, UiSelect, UiSlider, UiSwitch, UiTabs } from '@/components/ui';
import type { HubPalette } from './ControlHubFilesTab';
import type { HeroSimCopy } from './types';

interface ControlHubSettingsTabProps {
  copy: HeroSimCopy;
  pal: HubPalette;
  hubDark: boolean;
  hubTone: 'dark' | 'light';
  language: 'auto' | 'vi' | 'en';
  pcAudioEnabled: boolean;
  pcMuted: boolean;
  effectiveVol: number;
  autoMutePhone: boolean;
  speakerName: string;
  speakers: string[];
  refreshingAudio: boolean;
  pinned: boolean;
  clipboardSync: boolean;
  windowHeightPx: number;
  typingMode: 'vni' | 'telex';
  onLanguageChange: (value: 'auto' | 'vi' | 'en') => void;
  onThemeChange: (dark: boolean) => void;
  onTogglePcAudio: () => void;
  onToggleAutoMutePhone: () => void;
  onToggleMute: () => void;
  onVolumeChange: (val: number) => void;
  onSpeakerChange: (name: string) => void;
  onRefreshAudio: () => void;
  onTogglePin: () => void;
  onToggleClipboardSync: () => void;
  onWindowHeightChange: (px: number) => void;
  onTypingModeChange: (mode: 'vni' | 'telex') => void;
}

export default function ControlHubSettingsTab({
  copy,
  pal,
  hubDark,
  hubTone,
  language,
  pcAudioEnabled,
  pcMuted,
  effectiveVol,
  autoMutePhone,
  speakerName,
  speakers,
  refreshingAudio,
  pinned,
  clipboardSync,
  windowHeightPx,
  typingMode,
  onLanguageChange,
  onThemeChange,
  onTogglePcAudio,
  onToggleAutoMutePhone,
  onToggleMute,
  onVolumeChange,
  onSpeakerChange,
  onRefreshAudio,
  onTogglePin,
  onToggleClipboardSync,
  onWindowHeightChange,
  onTypingModeChange,
}: ControlHubSettingsTabProps) {
  return (
    <div className="space-y-2">
      {/* Audio Section */}
      <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
        {copy.settings.audioSection}
      </div>
      <div
        className="space-y-2 rounded-[14px] p-2.5"
        style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
      >
        <div className="flex items-center justify-between gap-2">
          <span className="text-[10.5px] font-medium">{copy.settings.pcAudio}</span>
          <UiSwitch
            size="xs"
            tone={hubTone}
            checked={pcAudioEnabled}
            onCheckedChange={() => onTogglePcAudio()}
            aria-label={copy.settings.pcAudio}
          />
        </div>
        <div className="h-px" style={{ backgroundColor: pal.hairline }} />
        <div>
          <div className="flex items-center justify-between gap-2">
            <span className="text-[10.5px] font-medium">{copy.settings.autoMute}</span>
            <UiSwitch
              size="xs"
              tone={hubTone}
              checked={autoMutePhone}
              onCheckedChange={() => onToggleAutoMutePhone()}
              aria-label={copy.settings.autoMute}
            />
          </div>
          <p className="mt-1 text-[9px] leading-snug" style={{ color: pal.textTer }}>
            {copy.settings.autoMuteHint}
          </p>
        </div>
        <div className="h-px" style={{ backgroundColor: pal.hairline }} />
        <div>
          <div className="flex items-center justify-between gap-2 text-[10px]">
            <span className="font-medium">{copy.settings.volumeLabel}</span>
            <div className="flex items-center gap-1.5">
              <span className="font-mono font-semibold tabular-nums" style={{ color: pal.accent }}>
                {effectiveVol}%
              </span>
              <UiButton
                key={`mute-set-${hubTone}`}
                variant="solid"
                size="sm"
                onClick={onToggleMute}
                className="!h-6 rounded-full !px-2 !text-[9px] font-medium"
                style={{ backgroundColor: pal.tile, color: pal.textSec }}
              >
                {pcMuted ? copy.muted : copy.mute}
              </UiButton>
            </div>
          </div>
          <UiSlider
            size="xs"
            tone={hubTone}
            min={0}
            max={100}
            value={effectiveVol}
            onValueChange={onVolumeChange}
            aria-label={copy.settings.volumeLabel}
            className="mt-1.5"
          />
        </div>
        <div className="h-px" style={{ backgroundColor: pal.hairline }} />
        <div className="flex items-end gap-1.5">
          <div className="min-w-0 flex-1">
            <UiSelect
              label={copy.settings.speakerLabel}
              value={speakerName}
              onValueChange={onSpeakerChange}
              options={speakers}
              tone={hubTone}
            />
          </div>
          <UiButton
            key={`refresh-audio-${hubTone}`}
            variant="solid"
            size="sm"
            onClick={onRefreshAudio}
            title={copy.refreshAudioLabel}
            aria-label={copy.refreshAudioLabel}
            className="h-7 w-7 shrink-0 rounded-lg border px-0 [&_svg]:size-3"
            style={{ backgroundColor: pal.tile, borderColor: pal.cardBorder, color: refreshingAudio ? pal.accent : pal.textSec }}
          >
            <RefreshCw className={`h-3 w-3 ${refreshingAudio ? 'animate-spin' : ''}`} />
          </UiButton>
        </div>
      </div>

      {/* Appearance & Window Section */}
      <div className="px-0.5 text-[9.5px] font-semibold uppercase tracking-wider" style={{ color: pal.textTer }}>
        {copy.settings.windowSection}
      </div>
      <div
        className="space-y-2 rounded-[14px] p-2.5"
        style={{ backgroundColor: pal.card, border: `1px solid ${pal.cardBorder}` }}
      >
        <div>
          <div className="mb-1 text-[10px] font-medium">{copy.settings.language}</div>
          <UiTabs<'auto' | 'vi' | 'en'>
            aria-label={copy.settings.language}
            value={language}
            onValueChange={onLanguageChange}
            size="sm"
            tone={hubTone}
            highlightClassName={hubDark ? 'bg-[#343b50]' : 'bg-[#0068d9]'}
            className="w-full rounded-lg p-0.5 [&_button]:h-7 [&_button]:flex-1 [&_button]:rounded-md [&_button]:px-1 [&_button]:text-[10px] [&_button[aria-checked=true]]:text-white"
            options={[
              { value: 'auto', label: copy.settings.autoLanguage },
              { value: 'vi', label: 'Tiếng Việt' },
              { value: 'en', label: 'English' },
            ]}
          />
        </div>
        <div>
          <div className="mb-1 text-[10px] font-medium">{copy.settings.themeLabel}</div>
          <UiTabs<'dark' | 'light'>
            aria-label={copy.settings.themeLabel}
            value={hubDark ? 'dark' : 'light'}
            onValueChange={(next) => onThemeChange(next === 'dark')}
            size="sm"
            tone={hubTone}
            highlightClassName={hubDark ? 'bg-[#252b3b]' : 'bg-[#007aff]'}
            className="w-full rounded-lg p-0.5 [&_button]:h-6 [&_button]:flex-1 [&_button]:rounded-md [&_button]:text-[9.5px] [&_button[aria-checked=true]]:text-white"
            options={[
              { value: 'dark', label: copy.settings.darkMode },
              { value: 'light', label: copy.settings.lightMode },
            ]}
          />
        </div>

        <div className="h-px" style={{ backgroundColor: pal.hairline }} />

        <div className="flex items-center justify-between gap-2">
          <span className="text-[10.5px] font-medium">{copy.settings.pinTop}</span>
          <UiSwitch
            size="xs"
            tone={hubTone}
            checked={pinned}
            onCheckedChange={() => onTogglePin()}
            aria-label={copy.settings.pinTop}
          />
        </div>

        <div className="h-px" style={{ backgroundColor: pal.hairline }} />

        <div className="flex items-center justify-between gap-2">
          <span className="text-[10.5px] font-medium">{copy.settings.clipboardSync}</span>
          <UiSwitch
            size="xs"
            tone={hubTone}
            checked={clipboardSync}
            onCheckedChange={() => onToggleClipboardSync()}
            aria-label={copy.settings.clipboardSync}
          />
        </div>

        <div className="h-px" style={{ backgroundColor: pal.hairline }} />

        <div>
          <div className="flex items-center justify-between text-[10px]">
            <span className="font-medium">{copy.settings.windowSize}</span>
            <span className="font-mono font-semibold tabular-nums" style={{ color: pal.accent }}>
              {windowHeightPx} px
            </span>
          </div>
          <UiSlider
            size="xs"
            tone={hubTone}
            min={640}
            max={1020}
            step={20}
            value={windowHeightPx}
            onValueChange={onWindowHeightChange}
            aria-label={copy.settings.windowSize}
            className="mt-1.5"
          />
        </div>

        <div className="h-px" style={{ backgroundColor: pal.hairline }} />

        <div className="flex items-center justify-between gap-2">
          <span className="text-[10.5px] font-medium">{copy.settings.typingMode}</span>
          <UiTabs<'vni' | 'telex'>
            aria-label={copy.settings.typingMode}
            value={typingMode}
            onValueChange={onTypingModeChange}
            size="sm"
            tone={hubTone}
            highlightClassName="bg-[#007aff]"
            className="rounded-lg p-0.5 [&_button]:h-5 [&_button]:rounded-md [&_button]:px-2 [&_button]:text-[9px] [&_button]:uppercase [&_button[aria-checked=true]]:text-white"
            options={[
              { value: 'vni', label: 'VNI' },
              { value: 'telex', label: 'Telex' },
            ]}
          />
        </div>
      </div>
    </div>
  );
}
