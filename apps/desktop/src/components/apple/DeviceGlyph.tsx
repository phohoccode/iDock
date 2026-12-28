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
          <span className="absolute top-[4px] left-1/2 h-[3.5px] w-[3.5px] -translate-x-1/2 rounded-full bg-black/80" />
          {/* Subtle screen reflection */}
          <span
            className="pointer-events-none absolute inset-0"
            style={{
              background:
                "linear-gradient(135deg, rgba(255,255,255,0.22) 0%, transparent 45%)",
            }}
          />
          {/* Gesture bar */}
          <span className="absolute bottom-[3.5px] left-1/2 h-[2px] w-[10px] -translate-x-1/2 rounded-full bg-white/70" />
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
        <span className="absolute top-[4px] left-1/2 h-[3.5px] w-[11px] -translate-x-1/2 rounded-full bg-black/90" />
        {/* Specular glass reflection */}
        <span
          className="pointer-events-none absolute inset-0"
          style={{
            background:
              "linear-gradient(135deg, rgba(255,255,255,0.24) 0%, transparent 48%)",
          }}
        />
        {/* Home indicator */}
        <span className="absolute bottom-[3.5px] left-1/2 h-[2px] w-[12px] -translate-x-1/2 rounded-full bg-white/80" />
      </div>
    </div>
  );
}

export function BatteryPill({ percent }: { percent: number }) {
  const clamped = Math.max(0, Math.min(100, percent));
  const fillColor =
    clamped <= 15 ? "var(--red)" : clamped <= 30 ? "var(--amber)" : "var(--green)";

  return (
    <span className="inline-flex items-center gap-1 text-[11px] font-medium tabular-nums text-[var(--text-secondary)]">
      <span
        className="relative inline-flex h-[11px] w-[20px] items-center rounded-[3.5px] p-[1.5px]"
        style={{ border: "1px solid var(--text-tertiary)" }}
      >
        <span
          className="h-full rounded-[1.5px] transition-all duration-300"
          style={{
            width: `${Math.max(10, clamped)}%`,
            backgroundColor: fillColor,
          }}
        />
        <span
          className="absolute -right-[2.5px] top-1/2 h-[4px] w-[1.5px] -translate-y-1/2 rounded-r-full"
          style={{ backgroundColor: "var(--text-tertiary)" }}
        />
      </span>
      {clamped}%
    </span>
  );
}
