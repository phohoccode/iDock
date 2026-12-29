import { AppWindow, Cast, Loader2, Square } from "lucide-react";
import { GlassCard } from "../../components/apple/GlassCard";
import { IosButton } from "../../components/apple/IosButton";
import type { UiStrings } from "../../lib/i18n";
import type { LiveSession } from "../../lib/types";

interface AirPlayCardProps {
  airplaySession: LiveSession | null;
  isAirplayConnecting: boolean;
  isSwitching: boolean;
  anyConnecting: boolean;
  hasAnyActiveSession: boolean;
  strings: UiStrings;
  onStartAirPlay: () => void;
  onFocusSession: (sessionId: number) => void;
  onStopSession: (sessionId: number) => void;
}

export function AirPlayCard({
  airplaySession,
  isAirplayConnecting,
  isSwitching,
  anyConnecting,
  hasAnyActiveSession,
  strings,
  onStartAirPlay,
  onFocusSession,
  onStopSession,
}: AirPlayCardProps) {
  return (
    <GlassCard className="flex items-center justify-between gap-3 p-3.5">
      <div className="flex min-w-0 items-center gap-3">
        <div
          className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[12px]"
          style={{
            backgroundColor: airplaySession ? "var(--green-soft)" : "var(--surface-subtle)",
            color: airplaySession ? "var(--green)" : "var(--text-secondary)",
          }}
        >
          <Cast className="h-[18px] w-[18px]" />
        </div>
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span className="truncate text-[13px] font-semibold text-[var(--text-primary)]">
              {strings.airplayTitle}
            </span>
            {airplaySession && (
              <span
                className="inline-flex shrink-0 items-center gap-1 rounded-md px-1.5 py-0.5 text-[10px] font-semibold"
                style={{
                  backgroundColor: "var(--green-soft)",
                  color: "var(--green)",
                }}
              >
                <span className="h-1.5 w-1.5 rounded-full bg-[var(--green)]" />
                {strings.airplayRunning}
              </span>
            )}
          </div>
          <div className="mt-0.5 text-[11.5px] leading-snug text-[var(--text-secondary)]">
            {strings.airplayDesc}
          </div>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-1.5">
        {airplaySession ? (
          <>
            <IosButton
              variant="tinted"
              size="xs"
              disabled={anyConnecting}
              title={strings.tooltipShowWindow}
              onClick={() => onFocusSession(airplaySession.sessionId)}
            >
              <AppWindow className="h-3.5 w-3.5" />
              {strings.btnShowWindow}
            </IosButton>
            <IosButton
              variant="danger"
              size="xs"
              disabled={anyConnecting}
              onClick={() => onStopSession(airplaySession.sessionId)}
            >
              <Square className="h-2.5 w-2.5 fill-current" />
              {strings.btnDisconnect}
            </IosButton>
          </>
        ) : (
          <IosButton variant="secondary" size="xs" disabled={anyConnecting} onClick={onStartAirPlay}>
            {isAirplayConnecting && <Loader2 className="h-3 w-3 animate-spin" />}
            {isAirplayConnecting
              ? isSwitching
                ? strings.btnSwitching
                : strings.btnConnecting
              : hasAnyActiveSession
                ? strings.airplaySwitchBtn
                : strings.airplayBtn}
          </IosButton>
        )}
      </div>
    </GlassCard>
  );
}
