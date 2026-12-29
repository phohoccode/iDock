import { motion } from "motion/react";
import { SPRING_SNAPPY } from "../../lib/motion";

interface IosSwitchProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  disabled?: boolean;
  ariaLabel?: string;
}

export function IosSwitch({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
}: IosSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      disabled={disabled}
      onClick={() => !disabled && onChange(!checked)}
      className={`relative inline-flex h-[26px] w-[44px] shrink-0 cursor-pointer items-center rounded-full p-[2.5px] transition-colors duration-200 focus:outline-none ${
        disabled ? "opacity-45 cursor-not-allowed" : ""
      }`}
      style={{
        backgroundColor: checked ? "var(--green)" : "var(--surface-active)",
      }}
    >
      <motion.span
        layout
        transition={SPRING_SNAPPY}
        className="block h-[21px] w-[21px] rounded-full bg-white shadow-[0_2px_5px_rgba(0,0,0,0.24)]"
        style={{
          marginLeft: checked ? "auto" : "0px",
        }}
      />
    </button>
  );
}
