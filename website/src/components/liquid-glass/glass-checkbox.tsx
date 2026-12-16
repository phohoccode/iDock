'use client'

import { Checkbox, CheckboxIndicator, type CheckedState } from '@ui-sdk/react/checkbox'
import { Check, Minus } from 'lucide-react'

import { GlassLayer } from './glass-layer'

export type GlassCheckboxProps = {
  checked?: CheckedState
  defaultChecked?: CheckedState
  onCheckedChange?: (checked: CheckedState) => void
  shape?: 'rounded' | 'circle'
  size?: 'xs' | 'sm' | 'md'
  glass?: boolean
  tone?: 'auto' | 'dark' | 'light'
  disabled?: boolean
  readOnly?: boolean
  name?: string
  'aria-label'?: string
  'aria-labelledby'?: string
  className?: string
}

const sizes = {
  xs: 'size-3.5 [&_svg]:size-2',
  sm: 'size-4 [&_svg]:size-2.5',
  md: 'size-5 [&_svg]:size-3',
}

/**
 * GlassCheckbox — Liquid Glass checkbox supporting rounded-square and circular Apple-Photos selection states.
 */
export function GlassCheckbox({
  checked,
  defaultChecked,
  onCheckedChange,
  shape = 'rounded',
  size = 'sm',
  glass = true,
  tone = 'auto',
  disabled = false,
  readOnly = false,
  name,
  'aria-label': ariaLabel,
  'aria-labelledby': ariaLabelledBy,
  className = '',
}: GlassCheckboxProps) {
  const radius = shape === 'circle' ? 'rounded-full' : 'rounded-md'
  const uncheckedTone =
    tone === 'dark'
      ? 'border-white/35 bg-white/10 text-white'
      : tone === 'light'
        ? 'border-black/25 bg-white/65 text-white'
        : 'border-black/25 bg-white/65 text-white dark:border-white/35 dark:bg-white/10'

  return (
    <Checkbox
      checked={checked}
      defaultChecked={defaultChecked}
      onCheckedChange={(next) => onCheckedChange?.(next)}
      disabled={disabled}
      readOnly={readOnly}
      name={name}
      aria-label={ariaLabel}
      aria-labelledby={ariaLabelledBy}
      data-glass-host={glass ? '' : undefined}
      className={`relative inline-flex shrink-0 cursor-pointer items-center justify-center border backdrop-blur-md transition-colors duration-150 outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] disabled:cursor-not-allowed disabled:opacity-45 data-[checked]:border-[#007aff] data-[checked]:bg-[#007aff] data-[indeterminate]:border-[#007aff] data-[indeterminate]:bg-[#007aff] ${radius} ${sizes[size]} ${uncheckedTone} ${className}`}
    >
      {glass && <GlassLayer material="tinted" pull={false} />}
      <CheckboxIndicator className="relative z-10 flex items-center justify-center text-white">
        {(state) =>
          state.indeterminate ? (
            <Minus strokeWidth={3} aria-hidden="true" />
          ) : (
            <Check strokeWidth={3} aria-hidden="true" />
          )
        }
      </CheckboxIndicator>
    </Checkbox>
  )
}

export default GlassCheckbox
