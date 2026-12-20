import { SegmentedControl, SegmentedControlItem } from '@ui-sdk/react/segmented-control'
import type { ReactNode } from 'react'

export type UiTabOption<T extends string> = { value: T; label: ReactNode; icon?: ReactNode; 'aria-label'?: string }

export type UiTabsProps<T extends string> = {
  options: readonly UiTabOption<T>[]
  value: T | null
  onValueChange: (value: T) => void
  'aria-label': string
  /** Side by side (default) or stacked. */
  orientation?: 'horizontal' | 'vertical'
  /** Submits the selected value under this name with the form around it. */
  name?: string
  size?: 'sm' | 'md' | 'lg'
  highlightClassName?: string
  tone?: 'auto' | 'dark' | 'light'
  className?: string
}

const sizes = {
  sm: 'h-7 px-3 text-xs gap-1.5 [&_svg]:size-3.5',
  md: 'h-8 px-3.5 text-[13px] gap-1.5 [&_svg]:size-4',
  lg: 'h-10 px-4 text-sm gap-2 [&_svg]:size-4',
}

// Outer corners concentric with the pill items (`item half-height + p-1`).
const stacked = {
  sm: 'rounded-[18px]',
  md: 'rounded-[20px]',
  lg: 'rounded-[24px]',
}

export function UiTabs<T extends string>({
  options,
  value,
  onValueChange,
  orientation = 'horizontal',
  name,
  size = 'md',
  highlightClassName,
  tone = 'auto',
  className = '',
  ...aria
}: UiTabsProps<T>) {
  const vertical = orientation === 'vertical'
  const corners = /(^|\s)!?rounded-/.test(className) ? '' : vertical ? stacked[size] : 'rounded-full'
  const trackTone =
    tone === 'dark'
      ? 'bg-white/[0.08]'
      : tone === 'light'
        ? 'bg-black/[0.05]'
        : 'bg-black/[0.05] dark:bg-white/[0.08]'
  const highlight =
    highlightClassName ??
    (tone === 'dark' ? 'bg-neutral-700' : tone === 'light' ? 'bg-white' : 'bg-white dark:bg-neutral-700')
  const selectedText =
    tone === 'dark' ? 'text-white' : tone === 'light' ? 'text-neutral-900' : 'text-neutral-900 dark:text-white'
  const unselectedText =
    tone === 'dark'
      ? 'text-neutral-400 hover:text-white'
      : tone === 'light'
        ? 'text-neutral-500 hover:text-neutral-900'
        : 'text-neutral-500 hover:text-neutral-900 dark:text-neutral-400 dark:hover:text-white'

  return (
    <SegmentedControl<T>
      aria-label={aria['aria-label']}
      value={value}
      onValueChange={(next) => {
        if (next !== null) onValueChange(next)
      }}
      orientation={orientation}
      name={name}
      className={`relative isolate inline-flex ${vertical ? 'flex-col items-stretch' : 'items-center'} gap-1 ${corners} ${trackTone} p-1 ${className}`}
    >
      {options.map((o) => {
        const selected = o.value === value
        return (
          <SegmentedControlItem
            key={o.value}
            value={o.value}
            aria-label={o['aria-label']}
            className={`relative inline-flex cursor-pointer items-center justify-center rounded-full font-semibold whitespace-nowrap transition-colors duration-200 outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] [&_svg]:shrink-0 ${sizes[size]} ${
              selected ? selectedText + ' ' + highlight : unselectedText
            }`}
          >
            {o.icon && <span className="relative flex">{o.icon}</span>}
            {o.label !== undefined && o.label !== null && o.label !== '' && <span className="relative">{o.label}</span>}
          </SegmentedControlItem>
        )
      })}
    </SegmentedControl>
  )
}
