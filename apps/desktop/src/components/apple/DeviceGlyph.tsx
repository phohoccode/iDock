import type { DevicePlatform } from "../../lib/types";

export function DeviceGlyph({
  platform,
  active = false,
  size = "md",
}: {
  platform: DevicePlatform;
  active?: boolean;
  size?: "sm" | "md";
}) {
  const w = size === "sm" ? 26 : 36;
  const h = size === "sm" ? 42 : 56;

  if (platform === "android") {
    return (
      <div
        className="relative flex shrink-0 items-center justify-center rounded-[10px] p-[2px]"
        style={{
          width: w,
          height: h,
          background: active
            ? "linear-gradient(180deg, #34d399 0%, #059669 100%)"
            : "linear-gradient(180deg, rgba(148,163,184,0.45) 0%, rgba(100,116,139,0.35) 100%)",
          boxShadow: active
            ? "0 0 14px rgba(48, 209, 88, 0.32)"
            : "0 2px 8px rgba(0, 0, 0, 0.16)",
        }}
      >
        <div
          className="relative h-full w-full overflow-hidden rounded-[8px]"
          style={{
            background: active
              ? "linear-gradient(160deg, #0ea5e9 0%, #10b981 55%, #065f46 100%)"
              : "linear-gradient(160deg, #1f2937 0%, #0f172a 100%)",
          }}
        >
          {/* Punch-hole camera */}
          <span className="absolute top-[4px] left-1/2 h-[4px] w-[4px] -translate-x-1/2 rounded-full bg-black/80" />
          {/* Subtle screen reflection */}
          <span
            className="pointer-events-none absolute inset-0"
            style={{
              background:
                "linear-gradient(135deg, rgba(255,255,255,0.22) 0%, transparent 45%)",
            }}
          />
          {/* Gesture bar */}
          <span className="absolute bottom-[4px] left-1/2 h-[2px] w-[10px] -translate-x-1/2 rounded-full bg-white/70" />
        </div>
      </div>
    );
  }

  return (
    <div
      className="relative flex shrink-0 items-center justify-center rounded-[11px] p-[2px]"
      style={{
        width: w,
        height: h,
        background: active
          ? "linear-gradient(180deg, #38bdf8 0%, #0a84ff 55%, #5e5ce6 100%)"
          : "linear-gradient(180deg, rgba(176,184,200,0.6) 0%, rgba(92,98,116,0.45) 100%)",
        boxShadow: active
          ? "0 0 16px rgba(10, 132, 255, 0.35)"
          : "0 2px 8px rgba(0, 0, 0, 0.18)",
      }}
    >
      <div
        className="relative h-full w-full overflow-hidden rounded-[9px]"
        style={{
          background: active
            ? "linear-gradient(165deg, #0a84ff 0%, #4f46e5 55%, #1d1b4b 100%)"
            : "linear-gradient(165deg, #1a233a 0%, #0b1020 100%)",
        }}
      >
        {/* Dynamic Island */}
        <span className="absolute top-[4px] left-1/2 h-[4px] w-[12px] -translate-x-1/2 rounded-full bg-black/90" />
        {/* Specular glass reflection */}
        <span
          className="pointer-events-none absolute inset-0"
          style={{
            background:
              "linear-gradient(135deg, rgba(255,255,255,0.24) 0%, transparent 48%)",
          }}
        />
        {/* Home indicator */}
        <span className="absolute bottom-[4px] left-1/2 h-[2px] w-[12px] -translate-x-1/2 rounded-full bg-white/80" />
      </div>
    </div>
  );
}

export function BatteryPill({ percent }: { percent: number }) {
  const clamped = Math.max(0, Math.min(100, Math.round(percent)));
  const fillColor =
    clamped <= 15 ? "var(--red)" : clamped <= 30 ? "var(--amber)" : "var(--green)";
  // Inner bar sits symmetrically inside the outer shell (x=0.75..20.25, y=1..11):
  // exact 1.75px clearance on top, bottom, left, and right at 100% across all Windows DPI scales.
  const fillWidth = clamped === 0 ? 0 : Math.max(1.8, (16 * clamped) / 100);

  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 text-[11px] leading-none font-medium tabular-nums text-[var(--text-secondary)]">
      <svg
        width="24"
        height="12"
        viewBox="0 0 24 12"
        fill="none"
        aria-hidden="true"
        className="shrink-0 overflow-visible"
      >
        <rect
          x="0.75"
          y="1"
          width="19.5"
          height="10"
          rx="3"
          stroke="var(--text-tertiary)"
          strokeWidth="1.25"
        />
        {fillWidth > 0 && (
          <rect
            x="2.5"
            y="2.75"
            width={fillWidth}
            height="6.5"
            rx="1.4"
            fill={fillColor}
          />
        )}
        <rect
          x="21.25"
          y="4"
          width="1.75"
          height="4"
          rx="0.875"
          fill="var(--text-tertiary)"
        />
      </svg>
      <span>{clamped}%</span>
    </span>
  );
}
