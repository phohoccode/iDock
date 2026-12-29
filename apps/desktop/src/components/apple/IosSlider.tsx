import { useCallback, useRef, useState } from "react";

interface IosSliderProps {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (next: number) => void;
  disabled?: boolean;
  ariaLabel?: string;
  className?: string;
}

export function IosSlider({
  value,
  min,
  max,
  step = 1,
  onChange,
  disabled = false,
  ariaLabel,
  className = "",
}: IosSliderProps) {
  const trackRef = useRef<HTMLDivElement | null>(null);
  const [dragging, setDragging] = useState(false);

  const clamped = Math.min(max, Math.max(min, value));
  const pct = max > min ? ((clamped - min) / (max - min)) * 100 : 0;

  const updateFromClientX = useCallback(
    (clientX: number) => {
      if (!trackRef.current || disabled) return;
      const rect = trackRef.current.getBoundingClientRect();
      if (rect.width <= 0) return;
      const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
      const raw = min + ratio * (max - min);
      const snapped = Math.round(raw / step) * step;
      const finalVal = Math.min(max, Math.max(min, Number(snapped.toFixed(4))));
      if (finalVal !== value) {
        onChange(finalVal);
      }
    },
    [disabled, max, min, onChange, step, value],
  );

  return (
    <div
      ref={trackRef}
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label={ariaLabel}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={clamped}
      onPointerDown={(e) => {
        if (disabled) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        setDragging(true);
        updateFromClientX(e.clientX);
      }}
      onPointerMove={(e) => {
        if (!dragging || disabled) return;
        updateFromClientX(e.clientX);
      }}
      onPointerUp={(e) => {
        if (dragging) {
          e.currentTarget.releasePointerCapture(e.pointerId);
          setDragging(false);
        }
      }}
      onPointerCancel={() => setDragging(false)}
      onKeyDown={(e) => {
        if (disabled) return;
        if (e.key === "ArrowRight" || e.key === "ArrowUp") {
          e.preventDefault();
          onChange(Math.min(max, clamped + step));
        } else if (e.key === "ArrowLeft" || e.key === "ArrowDown") {
          e.preventDefault();
          onChange(Math.max(min, clamped - step));
        }
      }}
      className={`relative flex h-6 flex-1 cursor-pointer items-center select-none touch-none focus:outline-none ${
        disabled ? "cursor-not-allowed opacity-45" : ""
      } ${className}`}
    >
      {/* Flat Track */}
      <div
        className="relative h-[5px] w-full overflow-hidden rounded-full"
        style={{ backgroundColor: "var(--surface-active)" }}
      >
        <div
          className="h-full rounded-full"
          style={{
            width: `${pct}%`,
            backgroundColor: "var(--accent)",
          }}
        />
      </div>

      {/* Crisp Apple Thumb */}
      <span
        className="pointer-events-none absolute top-1/2 h-[18px] w-[18px] -translate-x-1/2 -translate-y-1/2 rounded-full bg-white transition-transform duration-100"
        style={{
          left: `${pct}%`,
          border: "1px solid rgba(0, 0, 0, 0.14)",
          boxShadow: "0 1px 3px rgba(0, 0, 0, 0.22)",
          transform: `translate(-50%, -50%) scale(${dragging ? 1.12 : 1})`,
        }}
      />
    </div>
  );
}
