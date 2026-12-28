import type { ReactNode } from "react";
import { motion } from "motion/react";
import { SPRING_SNAPPY } from "../../lib/motion";

type ButtonVariant = "primary" | "secondary" | "tinted" | "danger" | "ghost";
type ButtonSize = "xs" | "sm" | "md";

interface IosButtonProps {
  children: ReactNode;
  onClick?: () => void;
  variant?: ButtonVariant;
  size?: ButtonSize;
  disabled?: boolean;
  className?: string;
  title?: string;
  type?: "button" | "submit";
}

export function IosButton({
  children,
  onClick,
  variant = "secondary",
  size = "sm",
  disabled = false,
  className = "",
  title,
  type = "button",
}: IosButtonProps) {
  const sizeClass =
    size === "xs"
      ? "h-7 px-2.5 text-[11.5px] gap-1"
      : size === "md"
        ? "h-9 px-4 text-[13.5px] gap-2"
        : "h-8 px-3.5 text-[12.5px] gap-1.5";

  const styleByVariant: Record<ButtonVariant, React.CSSProperties> = {
    primary: {
      backgroundColor: "var(--accent)",
      color: "#FFFFFF",
      boxShadow: "0 2px 10px rgba(10, 132, 255, 0.28), inset 0 1px 0 rgba(255,255,255,0.22)",
    },
    tinted: {
      backgroundColor: "var(--accent-soft)",
      color: "var(--accent)",
      border: "1px solid var(--accent-border)",
    },
    secondary: {
      backgroundColor: "var(--surface-subtle)",
      color: "var(--text-primary)",
      border: "1px solid var(--card-border)",
    },
    danger: {
      backgroundColor: "var(--red-soft)",
      color: "var(--red)",
      border: "1px solid var(--red-border)",
    },
    ghost: {
      backgroundColor: "transparent",
      color: "var(--text-secondary)",
    },
  };

  return (
    <motion.button
      type={type}
      title={title}
      disabled={disabled}
      whileHover={disabled ? undefined : { filter: "brightness(1.06)" }}
      whileTap={disabled ? undefined : { scale: 0.965 }}
      transition={SPRING_SNAPPY}
      onClick={onClick}
      style={styleByVariant[variant]}
      className={`inline-flex shrink-0 cursor-pointer items-center justify-center rounded-full font-medium whitespace-nowrap transition-[filter,opacity] select-none disabled:cursor-not-allowed disabled:opacity-45 ${sizeClass} ${className}`}
    >
      {children}
    </motion.button>
  );
}
