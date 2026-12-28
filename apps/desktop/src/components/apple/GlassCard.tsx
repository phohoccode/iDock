import type { ReactNode } from "react";
import { motion } from "motion/react";
import { SPRING_SNAPPY } from "../../lib/motion";

interface GlassCardProps {
  children: ReactNode;
  className?: string;
  padded?: boolean;
  interactive?: boolean;
  onClick?: () => void;
}

export function GlassCard({
  children,
  className = "",
  padded = true,
  interactive = false,
  onClick,
}: GlassCardProps) {
  const base = `apple-card rounded-[20px] ${padded ? "p-4" : ""} ${
    interactive ? "cursor-pointer transition-colors hover:brightness-[1.03]" : ""
  } ${className}`;

  if (interactive) {
    return (
      <motion.div
        whileTap={{ scale: 0.985 }}
        transition={SPRING_SNAPPY}
        onClick={onClick}
        className={base}
      >
        {children}
      </motion.div>
    );
  }

  return <div className={base}>{children}</div>;
}

export function SectionHeader({
  title,
  right,
}: {
  title: string;
  right?: ReactNode;
}) {
  return (
    <div className="mb-2.5 flex items-center justify-between px-1">
      <h2 className="text-[11px] font-semibold tracking-[0.07em] uppercase text-[var(--text-tertiary)]">
        {title}
      </h2>
      {right}
    </div>
  );
}
