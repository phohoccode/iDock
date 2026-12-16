'use client'

import { Select, SelectContent, SelectItem, SelectItemIndicator, SelectItemText, SelectTrigger, SelectValue } from '@ui-sdk/react/select'
import { Check, ChevronDown } from 'lucide-react'

import { GlassLayer, type GlassMaterial } from './glass-layer'

export type GlassSelectOption<T extends string = string> =
  | T
  | {
      value: T
      label: string
      disabled?: boolean
    }

export type GlassSelectProps<T extends string = string> = {
  options: readonly GlassSelectOption<T>[]
  value?: T | null
  defaultValue?: T | null
  onValueChange?: (value: T) => void
  placeholder?: string
  size?: 'xs' | 'sm' | 'md'
  material?: GlassMaterial
  glass?: boolean
  tone?: 'auto' | 'dark' | 'light'
  disabled?: boolean
  name?: string
  'aria-label'?: string
  'aria-labelledby'?: string
  className?: string
  contentClassName?: string
}

const triggerSizes = {
  xs: 'h-7 gap-1.5 rounded-lg px-2.5 text-[10px] [&_svg]:size-3',
  sm: 'h-9 gap-2 rounded-xl px-3 text-xs [&_svg]:size-3.5',
  md: 'h-10 gap-2 rounded-xl px-3.5 text-sm [&_svg]:size-4',
}

const itemSizes = {
  xs: 'rounded-md px-2 py-1 text-[10px] [&_svg]:size-3',
  sm: 'rounded-lg px-2.5 py-1.5 text-xs [&_svg]:size-3.5',
  md: 'rounded-lg px-3 py-2 text-sm [&_svg]:size-4',
}

function normalizeOption<T extends string>(option: GlassSelectOption<T>) {
  return typeof option === 'string' ? { value: option, label: option, disabled: false } : option
}

/**
 * GlassSelect — dropdown select control with a Liquid Glass trigger and frosted glass menu.
 */
export function GlassSelect<T extends string = string>({
  options,
  value,
  defaultValue,
  onValueChange,
  placeholder,
  size = 'md',
  material = 'clear',
  glass = true,
  tone = 'auto',
  disabled = false,
  name,
  'aria-label': ariaLabel,
  'aria-labelledby': ariaLabelledBy,
  className = '',
  contentClassName = '',
}: GlassSelectProps<T>) {
  const normalized = options.map(normalizeOption)

  const triggerTone =
    tone === 'dark'
      ? 'border-white/15 bg-white/10 text-white'
      : tone === 'light'
        ? 'border-black/10 bg-white/75 text-neutral-900'
        : 'border-black/10 bg-white/60 text-neutral-900 dark:border-white/15 dark:bg-white/10 dark:text-white data-[glass-tone=dark]:text-white data-[glass-tone=light]:text-neutral-900'

  const popupTone =
    tone === 'dark'
      ? 'border-white/15 bg-[#141822]/92 text-slate-100'
      : tone === 'light'
        ? 'border-black/10 bg-white/92 text-slate-900'
        : 'border-black/10 bg-white/90 text-neutral-900 dark:border-white/15 dark:bg-[#141822]/92 dark:text-white'

  const itemHover =
    tone === 'dark'
      ? 'data-[highlighted]:bg-white/12 data-[selected]:text-sky-300'
      : tone === 'light'
        ? 'data-[highlighted]:bg-black/6 data-[selected]:text-[#0066cc]'
        : 'data-[highlighted]:bg-black/6 data-[selected]:text-[#0066cc] dark:data-[highlighted]:bg-white/12 dark:data-[selected]:text-sky-300'

  return (
    <Select<T>
      value={value}
      defaultValue={defaultValue}
      onValueChange={(next) => {
        if (next !== null) onValueChange?.(next)
      }}
      disabled={disabled}
      name={name}
    >
      <SelectTrigger
        data-glass-host={glass ? '' : undefined}
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        className={`relative inline-flex w-full cursor-pointer items-center justify-between border font-medium whitespace-nowrap shadow-sm backdrop-blur-md transition-colors outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] disabled:cursor-not-allowed disabled:opacity-45 ${triggerSizes[size]} ${triggerTone} ${className}`}
      >
        {glass && <GlassLayer material={material} pull={false} />}
        <span className="relative z-10 min-w-0 truncate">
          <SelectValue placeholder={placeholder} />
        </span>
        <ChevronDown
          className="relative z-10 shrink-0 opacity-70 transition-transform duration-150 [[aria-expanded=true]_&]:rotate-180"
          aria-hidden="true"
        />
      </SelectTrigger>

      <SelectContent
        sideOffset={6}
        align="start"
        alignItemWithTrigger={false}
        className={`z-50 max-h-60 min-w-[var(--anchor-width)] overflow-y-auto rounded-xl border p-1 shadow-xl backdrop-blur-xl outline-none ${popupTone} ${contentClassName}`}
      >
        {normalized.map((opt) => (
          <SelectItem
            key={opt.value}
            value={opt.value}
            disabled={opt.disabled}
            className={`flex cursor-pointer items-center justify-between gap-2 font-medium outline-none select-none data-[disabled]:cursor-not-allowed data-[disabled]:opacity-40 ${itemSizes[size]} ${itemHover}`}
          >
            <SelectItemText className="truncate">{opt.label}</SelectItemText>
            <SelectItemIndicator className="shrink-0">
              <Check aria-hidden="true" />
            </SelectItemIndicator>
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  )
}

export default GlassSelect
