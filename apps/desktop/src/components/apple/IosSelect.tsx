import { Check, ChevronsUpDown } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { EASE_APPLE } from "../../lib/motion";

export interface SelectOption<T extends string> {
  value: T;
  label: string;
}

interface IosSelectProps<T extends string> {
  options: SelectOption<T>[];
  value: T;
  onChange: (val: T) => void;
  disabled?: boolean;
  className?: string;
  placeholder?: string;
  align?: "left" | "right";
}

interface MenuPos {
  top?: number;
  bottom?: number;
  left: number;
  minWidth: number;
  maxWidth: number;
  openUp: boolean;
}

export function IosSelect<T extends string>({
  options,
  value,
  onChange,
  disabled = false,
  className = "",
  placeholder = "",
  align = "right",
}: IosSelectProps<T>) {
  const [open, setOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  const [pos, setPos] = useState<MenuPos | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);

  const selected = options.find((o) => o.value === value);

  // Sync highlighted option when opening
  useEffect(() => {
    if (!open) return;
    const idx = options.findIndex((o) => o.value === value);
    setActiveIndex(idx >= 0 ? idx : 0);
  }, [open, options, value]);

  // Compute portal popover position with automatic flip-up near window bottom
  useLayoutEffect(() => {
    if (!open || !triggerRef.current) return;
    const rect = triggerRef.current.getBoundingClientRect();
    const estimatedH = Math.min(240, options.length * 34 + 12);
    const spaceBelow = window.innerHeight - rect.bottom - 12;
    const openUp = spaceBelow < estimatedH && rect.top > estimatedH;
    const menuWidth = Math.max(rect.width, 168);
    const maxW = Math.min(280, window.innerWidth - 24);
    const desiredLeft =
      align === "right" ? rect.right - Math.min(menuWidth, maxW) : rect.left;
    const clampedLeft = Math.max(
      12,
      Math.min(desiredLeft, window.innerWidth - Math.min(menuWidth, maxW) - 12),
    );

    setPos({
      top: openUp ? undefined : rect.bottom + 6,
      bottom: openUp ? window.innerHeight - rect.top + 6 : undefined,
      left: clampedLeft,
      minWidth: Math.min(menuWidth, maxW),
      maxWidth: maxW,
      openUp,
    });
  }, [open, options.length, align]);

  // Close on outside click, escape, or scroll
  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (triggerRef.current?.contains(target) || menuRef.current?.contains(target)) return;
      setOpen(false);
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        setOpen(false);
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setActiveIndex((i) => (i + 1) % Math.max(1, options.length));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setActiveIndex((i) => (i - 1 + Math.max(1, options.length)) % Math.max(1, options.length));
      } else if (e.key === "Enter") {
        e.preventDefault();
        const opt = options[activeIndex];
        if (opt) {
          onChange(opt.value);
          setOpen(false);
        }
      }
    };
    const onScroll = (e: Event) => {
      if (menuRef.current && e.target instanceof Node && menuRef.current.contains(e.target)) {
        return;
      }
      setOpen(false);
    };

    window.addEventListener("mousedown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("scroll", onScroll, true);
    return () => {
      window.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("scroll", onScroll, true);
    };
  }, [open, options, activeIndex, onChange]);

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        disabled={disabled}
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => !disabled && setOpen((v) => !v)}
        className={`inline-flex h-8 cursor-pointer items-center justify-between gap-2 rounded-[10px] px-2.5 text-[12.5px] font-medium transition-colors select-none disabled:cursor-not-allowed disabled:opacity-45 ${className}`}
        style={{
          backgroundColor: open ? "var(--surface-hover)" : "var(--surface-subtle)",
          color: "var(--text-primary)",
          border: `1px solid ${open ? "var(--accent-border)" : "var(--card-border)"}`,
        }}
      >
        <span className="min-w-0 flex-1 truncate text-left">
          {selected?.label ?? placeholder}
        </span>
        <ChevronsUpDown
          className="h-3.5 w-3.5 shrink-0 text-[var(--text-tertiary)]"
          strokeWidth={2}
        />
      </button>

      {typeof document !== "undefined" &&
        createPortal(
          <AnimatePresence>
            {open && pos && (
              <motion.div
                ref={menuRef}
                role="listbox"
                initial={{ opacity: 0, scale: 0.96, y: pos.openUp ? 4 : -4 }}
                animate={{ opacity: 1, scale: 1, y: 0 }}
                exit={{ opacity: 0, scale: 0.96, y: pos.openUp ? 4 : -4 }}
                transition={EASE_APPLE}
                style={{
                  position: "fixed",
                  top: pos.top,
                  bottom: pos.bottom,
                  left: pos.left,
                  minWidth: pos.minWidth,
                  maxWidth: pos.maxWidth,
                  zIndex: 9999,
                }}
                className="apple-popover apple-scroll max-h-[240px] rounded-[14px] p-1"
              >
                {options.map((opt, idx) => {
                  const isSelected = opt.value === value;
                  const isHighlighted = idx === activeIndex;
                  return (
                    <button
                      key={opt.value}
                      type="button"
                      role="option"
                      aria-selected={isSelected}
                      onMouseEnter={() => setActiveIndex(idx)}
                      onClick={() => {
                        onChange(opt.value);
                        setOpen(false);
                      }}
                      className="flex w-full cursor-pointer items-center gap-2 rounded-[9px] px-2.5 py-1.5 text-left text-[12.5px] font-medium transition-colors"
                      style={{
                        backgroundColor: isHighlighted
                          ? "var(--accent)"
                          : "transparent",
                        color: isHighlighted ? "#ffffff" : "var(--text-primary)",
                      }}
                    >
                      <span className="flex h-3.5 w-3.5 shrink-0 items-center justify-center">
                        {isSelected && <Check className="h-3.5 w-3.5" strokeWidth={2.5} />}
                      </span>
                      <span className="min-w-0 flex-1 truncate">{opt.label}</span>
                    </button>
                  );
                })}
              </motion.div>
            )}
          </AnimatePresence>,
          document.body,
        )}
    </>
  );
}
