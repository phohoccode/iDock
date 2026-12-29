import { ExternalLink, RefreshCw, RotateCcw } from "lucide-react";
import { motion } from "motion/react";
import { useEffect, useMemo, useState } from "react";
import { GlassCard, SectionHeader } from "../components/apple/GlassCard";
import { IosButton } from "../components/apple/IosButton";
import { IosSegmented } from "../components/apple/IosSegmented";
import { IosSelect } from "../components/apple/IosSelect";
import { IosSlider } from "../components/apple/IosSlider";
import { IosSwitch } from "../components/apple/IosSwitch";
import type { UiStrings } from "../lib/i18n";
import { SPRING_SNAPPY } from "../lib/motion";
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
  onRefreshAudioDevices: () => Promise<void> | void;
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
    <div className="flex items-center justify-between gap-3 px-3.5 py-2.5">
      <span className="min-w-0 text-[12.5px] font-medium leading-snug text-[var(--text-primary)]">
        {label}
      </span>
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
  const [refreshingAudio, setRefreshingAudio] = useState(false);

  const handleRefreshAudio = async () => {
    if (refreshingAudio) return;
    setRefreshingAudio(true);
    try {
      await Promise.all([
        Promise.resolve(onRefreshAudioDevices()),
        new Promise((resolve) => window.setTimeout(resolve, 420)),
      ]);
    } finally {
      setRefreshingAudio(false);
    }
  };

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

  const audioOptions = useMemo(
    () => [
      { value: "", label: strings.audioDefaultDevice },
      ...audioDevices.map((dev) => ({ value: dev, label: dev })),
    ],
    [audioDevices, strings.audioDefaultDevice],
  );

  const profileOptions = useMemo(
    () => [
      { value: "auto" as StreamingProfile, label: strings.profileAuto },
      { value: "low_latency" as StreamingProfile, label: strings.profileLowLatency },
      { value: "balanced" as StreamingProfile, label: strings.profileBalanced },
      { value: "high_quality" as StreamingProfile, label: strings.profileHighQuality },
    ],
    [strings],
  );

  return (
    <div className="space-y-4">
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
                <IosSelect
                  className="w-[180px]"
                  value={config.audio_output_device ?? ""}
                  options={audioOptions}
                  onChange={(val) =>
                    onUpdateConfig({
                      audio_output_device: val ? val : null,
                    })
                  }
                />
                <motion.button
                  type="button"
                  title={strings.tooltipRefreshAudio}
                  disabled={refreshingAudio}
                  whileTap={refreshingAudio ? undefined : { scale: 0.92 }}
                  transition={SPRING_SNAPPY}
                  onClick={() => void handleRefreshAudio()}
                  className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-[10px] bg-[var(--surface-subtle)] text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] disabled:cursor-wait disabled:opacity-70"
                >
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${refreshingAudio ? "animate-spin text-[var(--accent)]" : ""}`}
                  />
                </motion.button>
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
          <div className="px-3.5 py-2.5">
            <div className="mb-1.5 flex items-center justify-between text-[12.5px]">
              <span className="font-medium text-[var(--text-primary)]">
                {strings.defaultHeightLabel}
              </span>
              <span className="text-[12px] font-semibold tabular-nums text-[var(--accent)]">
                {heightDraft} px
              </span>
            </div>
            <IosSlider
              ariaLabel={strings.defaultHeightLabel}
              min={540}
              max={1080}
              step={20}
              value={heightDraft}
              onChange={setHeightDraft}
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
                  { value: "pasteboard", label: strings.vnPasteLabel },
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
              <IosSelect<StreamingProfile>
                className="w-[150px]"
                value={config.streaming_profile}
                options={profileOptions}
                onChange={(streaming_profile) => onUpdateConfig({ streaming_profile })}
              />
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
      <GlassCard className="space-y-3 p-3.5">
        <div>
          <div className="text-[13.5px] font-semibold text-[var(--text-primary)]">
            iDock v{version}
          </div>
          <p className="mt-0.5 text-[12px] leading-relaxed text-[var(--text-secondary)]">
            {strings.aboutDesc}
          </p>
        </div>
        <div className="flex items-center justify-between pt-0.5">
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
