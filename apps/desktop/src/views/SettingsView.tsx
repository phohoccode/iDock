import { ExternalLink, RefreshCw, RotateCcw } from "lucide-react";
import { useEffect, useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSegmented } from "../components/apple/IosSegmented";
import { IosSwitch } from "../components/apple/IosSwitch";
import type { UiStrings } from "../lib/i18n";
import { api } from "../lib/tauri";
import type {
  AppLanguage,
  IdockConfig,
  RightClickAction,
  StreamingProfile,
  UiThemeMode,
  VietnameseInputMode,
} from "../lib/types";

interface SettingsViewProps {
  config: IdockConfig;
  audioDevices: string[];
  version: string;
  strings: UiStrings;
  onUpdateConfig: (patch: Partial<IdockConfig>) => void;
  onRefreshAudioDevices: () => void;
  onResetConfig: () => void;
}

function SettingRow({
  label,
  control,
}: {
  label: string;
  control: React.ReactNode;
}) {
  return (
    <div className="flex items-center justify-between gap-3 px-4 py-3">
      <span className="text-[13px] font-medium text-[var(--text-primary)]">{label}</span>
      <div className="shrink-0">{control}</div>
    </div>
  );
}

export function SettingsView({
  config,
  audioDevices,
  version,
  strings,
  onUpdateConfig,
  onRefreshAudioDevices,
  onResetConfig,
}: SettingsViewProps) {
  const [heightDraft, setHeightDraft] = useState(() => Math.round(config.default_phone_height));

  useEffect(() => {
    setHeightDraft(Math.round(config.default_phone_height));
  }, [config.default_phone_height]);

  useEffect(() => {
    if (heightDraft === Math.round(config.default_phone_height)) return;
    const t = window.setTimeout(() => {
      onUpdateConfig({ default_phone_height: heightDraft });
    }, 240);
    return () => window.clearTimeout(t);
  }, [heightDraft, config.default_phone_height, onUpdateConfig]);
  const androidFpsKey =
    config.android_target_fps === "auto"
      ? "auto"
      : config.android_target_fps >= 105
        ? "120"
        : config.android_target_fps >= 75
          ? "90"
          : "60";

  const androidMaxKey =
    config.android_max_size === null
      ? "native"
      : config.android_max_size <= 1360
        ? "1280"
        : "1600";

  return (
    <div className="space-y-4 pb-2">
      {/* 1. Audio */}
      <section>
        <SectionHeader title={strings.settingsAudioTitle} />
        <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
          <SettingRow
            label={strings.audioPcOutput}
            control={
              <IosSwitch
                checked={config.enable_audio}
                onChange={(enable_audio) => onUpdateConfig({ enable_audio })}
              />
            }
          />
          <SettingRow
            label={strings.audioAutoMutePhone}
            control={
              <IosSwitch
                checked={config.auto_mute_iphone_on_connect}
                onChange={(auto_mute_iphone_on_connect) =>
                  onUpdateConfig({ auto_mute_iphone_on_connect })
                }
              />
            }
          />
          <SettingRow
            label={strings.audioOutputDevice}
            control={
              <div className="flex items-center gap-1.5">
                <select
                  value={config.audio_output_device ?? ""}
                  onChange={(e) =>
                    onUpdateConfig({
                      audio_output_device: e.target.value ? e.target.value : null,
                    })
                  }
                  className="h-8 max-w-[180px] cursor-pointer rounded-full px-3 text-[12px] font-medium outline-none"
                  style={{
                    backgroundColor: "var(--surface-subtle)",
                    color: "var(--text-primary)",
                    border: "1px solid var(--card-border)",
                  }}
                >
                  <option value="">{strings.audioDefaultDevice}</option>
                  {audioDevices.map((dev) => (
                    <option key={dev} value={dev}>
                      {dev}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  title={strings.tooltipRefreshAudio}
                  onClick={onRefreshAudioDevices}
                  className="flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors hover:brightness-110"
                  style={{
                    backgroundColor: "var(--surface-subtle)",
                    border: "1px solid var(--card-border)",
                    color: "var(--text-secondary)",
                  }}
                >
                  <RefreshCw className="h-3 w-3" />
                </button>
              </div>
            }
          />
        </GlassCard>
      </section>

      {/* 2. Appearance & Window */}
      <section>
        <SectionHeader title={strings.settingsAppearanceTitle} />
        <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
          <SettingRow
            label={strings.themeLabel}
            control={
              <IosSegmented<UiThemeMode>
                layoutId="settings-theme-pill"
                value={config.ui_theme}
                onChange={(ui_theme) => onUpdateConfig({ ui_theme })}
                options={[
                  { value: "dark", label: strings.themeDark },
                  { value: "light", label: strings.themeLight },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.langLabel}
            control={
              <IosSegmented<AppLanguage>
                layoutId="settings-lang-pill"
                value={config.language}
                onChange={(language) => onUpdateConfig({ language })}
                options={[
                  { value: "auto", label: strings.langAuto },
                  { value: "vi", label: "Tiếng Việt" },
                  { value: "en", label: "English" },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.alwaysOnTopLabel}
            control={
              <IosSwitch
                checked={config.default_always_on_top}
                onChange={(default_always_on_top) => onUpdateConfig({ default_always_on_top })}
              />
            }
          />
          <SettingRow
            label={strings.clipboardSyncLabel}
            control={
              <IosSwitch
                checked={config.enable_clipboard_sync}
                onChange={(enable_clipboard_sync) => onUpdateConfig({ enable_clipboard_sync })}
              />
            }
          />
          <div className="px-4 py-3">
            <div className="mb-2 flex items-center justify-between text-[13px]">
              <span className="font-medium text-[var(--text-primary)]">
                {strings.defaultHeightLabel}
              </span>
              <span className="text-[12px] font-semibold tabular-nums text-[var(--accent)]">
                {heightDraft} px
              </span>
            </div>
            <input
              type="range"
              min={540}
              max={1080}
              step={20}
              value={heightDraft}
              onChange={(e) => setHeightDraft(Number(e.target.value))}
              className="apple-slider w-full"
              style={{
                background: `linear-gradient(to right, var(--accent) ${
                  ((heightDraft - 540) / (1080 - 540)) * 100
                }%, var(--surface-active) ${((heightDraft - 540) / (1080 - 540)) * 100}%)`,
              }}
            />
          </div>
        </GlassCard>
      </section>

      {/* 3. Typing & Controls */}
      <section>
        <SectionHeader title={strings.settingsControlsTitle} />
        <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
          <SettingRow
            label={strings.vnTypingLabel}
            control={
              <IosSegmented<VietnameseInputMode>
                layoutId="settings-vn-pill"
                value={config.vietnamese_input_mode}
                onChange={(vietnamese_input_mode) => onUpdateConfig({ vietnamese_input_mode })}
                options={[
                  { value: "vni", label: "VNI" },
                  { value: "telex", label: "Telex" },
                  { value: "pasteboard", label: "Paste" },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.rightClickLabel}
            control={
              <IosSegmented<RightClickAction>
                layoutId="settings-rclick-pill"
                value={config.right_click_action}
                onChange={(right_click_action) => onUpdateConfig({ right_click_action })}
                options={[
                  { value: "edge_swipe_back", label: strings.rightClickBack },
                  { value: "home", label: strings.rightClickHome },
                  { value: "none", label: strings.rightClickNone },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.streamingProfileLabel}
            control={
              <select
                value={config.streaming_profile}
                onChange={(e) =>
                  onUpdateConfig({ streaming_profile: e.target.value as StreamingProfile })
                }
                className="h-8 cursor-pointer rounded-full px-3 text-[12px] font-medium outline-none"
                style={{
                  backgroundColor: "var(--surface-subtle)",
                  color: "var(--text-primary)",
                  border: "1px solid var(--card-border)",
                }}
              >
                <option value="auto">{strings.profileAuto}</option>
                <option value="low_latency">{strings.profileLowLatency}</option>
                <option value="balanced">{strings.profileBalanced}</option>
                <option value="high_quality">{strings.profileHighQuality}</option>
                <option value="ultra_smooth">{strings.profileUltraSmooth}</option>
              </select>
            }
          />
        </GlassCard>
      </section>

      {/* 4. Android Tuning */}
      <section>
        <SectionHeader title={strings.settingsAndroidTitle} />
        <GlassCard padded={false} className="divide-y divide-[var(--divider)]">
          <SettingRow
            label={strings.androidFpsLabel}
            control={
              <IosSegmented<"auto" | "60" | "90" | "120">
                layoutId="settings-android-fps-pill"
                value={androidFpsKey}
                onChange={(v) =>
                  onUpdateConfig({
                    android_target_fps: v === "auto" ? "auto" : Number(v),
                  })
                }
                options={[
                  { value: "auto", label: strings.profileAuto },
                  { value: "60", label: "60" },
                  { value: "90", label: "90" },
                  { value: "120", label: "120" },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.androidMaxSizeLabel}
            control={
              <IosSegmented<"native" | "1600" | "1280">
                layoutId="settings-android-max-pill"
                value={androidMaxKey}
                onChange={(v) =>
                  onUpdateConfig({
                    android_max_size: v === "native" ? null : Number(v),
                  })
                }
                options={[
                  { value: "native", label: strings.androidNative },
                  { value: "1600", label: "1600p" },
                  { value: "1280", label: "1280p" },
                ]}
              />
            }
          />
          <SettingRow
            label={strings.androidAudioLabel}
            control={
              <IosSwitch
                checked={config.android_enable_audio}
                onChange={(android_enable_audio) => onUpdateConfig({ android_enable_audio })}
              />
            }
          />
          <SettingRow
            label={strings.androidScreenOffLabel}
            control={
              <IosSwitch
                checked={config.android_turn_screen_off}
                onChange={(android_turn_screen_off) =>
                  onUpdateConfig({ android_turn_screen_off })
                }
              />
            }
          />
          <SettingRow
            label={strings.androidHevcLabel}
            control={
              <IosSwitch
                checked={config.android_prefer_hevc}
                onChange={(android_prefer_hevc) => onUpdateConfig({ android_prefer_hevc })}
              />
            }
          />
        </GlassCard>
      </section>

      {/* 5. About & Reset */}
      <GlassCard className="space-y-3 p-4">
        <div className="flex items-center justify-between">
          <div>
            <div className="text-[14px] font-semibold text-[var(--text-primary)]">
              iDock v{version}
            </div>
            <p className="mt-0.5 text-[12px] text-[var(--text-secondary)]">{strings.aboutDesc}</p>
          </div>
        </div>
        <div className="flex items-center justify-between pt-1">
          <IosButton
            variant="secondary"
            size="xs"
            onClick={() => void api.openExternalUrl("https://github.com/phohoccode/iDock")}
          >
            <ExternalLink className="h-3 w-3" />
            GitHub
          </IosButton>
          <IosButton variant="danger" size="xs" onClick={onResetConfig}>
            <RotateCcw className="h-3 w-3" />
            {strings.btnResetDefaults}
          </IosButton>
        </div>
      </GlassCard>
    </div>
  );
}
