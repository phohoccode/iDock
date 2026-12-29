import { Volume1, Volume2, VolumeX } from "lucide-react";
import { GlassCard, SectionHeader } from "../../components/apple/GlassCard";
import { IosSlider } from "../../components/apple/IosSlider";
import { IosSwitch } from "../../components/apple/IosSwitch";
import type { UiStrings } from "../../lib/i18n";
import type { AudioStatePayload, LiveSession } from "../../lib/types";

interface AudioControlCardProps {
  activeSession: LiveSession;
  audioOutputDevice: string | null;
  autoMutePhoneOnConnect: boolean;
  strings: UiStrings;
  onAudioChange: (audio: AudioStatePayload) => void;
}

export function AudioControlCard({
  activeSession,
  audioOutputDevice,
  autoMutePhoneOnConnect,
  strings,
  onAudioChange,
}: AudioControlCardProps) {
  return (
    <section>
      <SectionHeader title={strings.sectionAudio} />
      <GlassCard className="space-y-3 p-3.5">
        <div className="flex items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-2.5">
            <button
              type="button"
              onClick={() =>
                onAudioChange({
                  enabled: activeSession.audioEnabled,
                  volume: activeSession.audioVolume,
                  muted: !activeSession.audioMuted,
                  deviceName: audioOutputDevice,
                  autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                })
              }
              className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-full transition-colors"
              style={{
                backgroundColor:
                  activeSession.audioEnabled && !activeSession.audioMuted
                    ? "var(--accent-soft)"
                    : "var(--surface-subtle)",
                color:
                  activeSession.audioEnabled && !activeSession.audioMuted
                    ? "var(--accent)"
                    : "var(--text-secondary)",
              }}
            >
              {activeSession.audioMuted || !activeSession.audioEnabled ? (
                <VolumeX className="h-4 w-4" />
              ) : (
                <Volume2 className="h-4 w-4" />
              )}
            </button>
            <span className="truncate text-[13px] font-medium text-[var(--text-primary)]">
              {strings.audioPcOutput}
            </span>
          </div>
          <IosSwitch
            checked={activeSession.audioEnabled}
            onChange={(enabled) =>
              onAudioChange({
                enabled,
                volume: activeSession.audioVolume,
                muted: activeSession.audioMuted,
                deviceName: audioOutputDevice,
                autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
              })
            }
          />
        </div>

        {activeSession.audioEnabled && (
          <div className="flex items-center gap-3">
            <Volume1 className="h-3.5 w-3.5 shrink-0 text-[var(--text-tertiary)]" />
            <IosSlider
              ariaLabel={strings.sectionAudio}
              min={0}
              max={100}
              step={1}
              value={Math.round(activeSession.audioVolume * 100)}
              onChange={(val) => {
                const v = val / 100;
                onAudioChange({
                  enabled: true,
                  volume: v,
                  muted: v === 0,
                  deviceName: audioOutputDevice,
                  autoMuteIphoneOnConnect: autoMutePhoneOnConnect,
                });
              }}
            />
            <span className="w-9 text-right text-[12px] font-semibold tabular-nums text-[var(--text-secondary)]">
              {Math.round(activeSession.audioVolume * 100)}%
            </span>
          </div>
        )}
      </GlassCard>
    </section>
  );
}
