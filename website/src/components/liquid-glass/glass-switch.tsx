'use client'

import { Switch, SwitchThumb } from '@ui-sdk/react/switch'

import { GlassLayer } from './glass-layer'

export type GlassSwitchProps = {
  checked?: boolean
  defaultChecked?: boolean
  onCheckedChange?: (checked: boolean) => void
  disabled?: boolean
  readOnly?: boolean
  name?: string
  size?: 'xs' | 'sm' | 'md'
  glass?: boolean
  tone?: 'auto' | 'dark' | 'light'
  'aria-label'?: string
  'aria-labelledby'?: string
  className?: string
}

const sizes = {
  xs: {
    track: 'h-5 w-9 p-0.5',
    thumb: 'size-4 group-data-[checked]:translate-x-4',
  },
  sm: {
    track: 'h-6 w-10 p-0.5',
    thumb: 'size-5 group-data-[checked]:translate-x-4',
  },
  md: {
    track: 'h-7 w-12 p-0.5',
    thumb: 'size-6 group-data-[checked]:translate-x-5',
  },
}

/**
 * GlassSwitch — iOS-inspired toggle switch with tinted Liquid Glass track and droplet thumb.
 */
export function GlassSwitch({
  checked,
  defaultChecked,
  onCheckedChange,
  disabled = false,
  readOnly = false,
  name,
  size = 'sm',
  glass = true,
  tone = 'auto',
  'aria-label': ariaLabel,
  'aria-labelledby': ariaLabelledBy,
  className = '',
}: GlassSwitchProps) {
  const s = sizes[size]
  const offTone =
    tone === 'dark'
      ? 'border-white/15 bg-white/15'
      : tone === 'light'
        ? 'border-black/12 bg-black/15'
        : 'border-black/12 bg-black/15 dark:border-white/15 dark:bg-white/15'

  return (
    <Switch
      checked={checked}
      defaultChecked={defaultChecked}
      onCheckedChange={(next) => onCheckedChange?.(next)}
      disabled={disabled}
      readOnly={readOnly}
      name={name}
      aria-label={ariaLabel}
      aria-labelledby={ariaLabelledBy}
      data-glass-host={glass ? '' : undefined}
      className={`group relative inline-flex shrink-0 cursor-pointer items-center rounded-full border backdrop-blur-sm transition-colors duration-200 outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] disabled:cursor-not-allowed disabled:opacity-45 data-[checked]:border-[#30d158]/60 data-[checked]:bg-[#30d158] ${s.track} ${offTone} ${className}`}
    >
      {glass && <GlassLayer material="tinted" pull={false} />}
      <SwitchThumb
        className={`pointer-events-none relative z-10 block rounded-full bg-white shadow-[0_1px_4px_rgba(0,0,0,0.28)] transition-transform duration-200 ease-[cubic-bezier(.2,.8,.2,1)] motion-reduce:transition-none ${s.thumb}`}
      />
    </Switch>
  )
}

export default GlassSwitch
