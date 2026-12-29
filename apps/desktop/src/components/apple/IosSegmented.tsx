import { motion } from "motion/react";
import { SPRING_PILL } from "../../lib/motion";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

interface IosSegmentedProps<T extends string> {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (val: T) => void;
  layoutId: string;
  size?: "sm" | "md";
  className?: string;
}

export function IosSegmented<T extends string>({
  options,
  value,
  onChange,
  layoutId,
  size = "sm",
  className = "",
}: IosSegmentedProps<T>) {
  const pad = size === "sm" ? "px-2.5 py-1 text-[11.5px]" : "px-3 py-1.5 text-[12.5px]";

  return (
    <div
      className={`inline-flex items-center rounded-[10px] p-[2.5px] ${className}`}
      style={{
        backgroundColor: "var(--surface-subtle)",
      }}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`relative z-10 cursor-pointer rounded-[8px] font-semibold transition-colors duration-150 ${pad}`}
            style={{
              color: active ? "var(--text-primary)" : "var(--text-secondary)",
            }}
          >
            {active && (
              <motion.span
                layoutId={layoutId}
                transition={SPRING_PILL}
                className="absolute inset-0 -z-10 rounded-[8px]"
                style={{
                  backgroundColor: "var(--card-bg-elevated)",
                  border: "1px solid var(--card-border)",
                }}
              />
            )}
            <span className="whitespace-nowrap">{opt.label}</span>
          </button>
        );
      })}
    </div>
  );
}
