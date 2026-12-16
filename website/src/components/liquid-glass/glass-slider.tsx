'use client'

import { Slider, SliderControl, SliderIndicator, SliderThumb, SliderTrack } from '@ui-sdk/react/slider'

import { GlassLayer } from './glass-layer'

export type GlassSliderProps = {
  value?: number
  defaultValue?: number
  onValueChange?: (value: number) => void
  onValueCommit?: (value: number) => void
  min?: number
  max?: number
  step?: number
  disabled?: boolean
  name?: string
  size?: 'xs' | 'sm' | 'md'
  glass?: boolean
  tone?: 'auto' | 'dark' | 'light'
  'aria-label'?: string
  'aria-labelledby'?: string
  className?: string
}

const sizes = {
  xs: { control: 'h-4', track: 'h-1.5', thumb: 'h-3.5 w-5' },
  sm: { control: 'h-5', track: 'h-2', thumb: 'h-4 w-6' },
  md: { control: 'h-6', track: 'h-2.5', thumb: 'h-5 w-7' },
}

/**
 * GlassSlider — continuous range slider with an accented glass track and clear Liquid Glass thumb droplet.
 */
export function GlassSlider({
  value,
  defaultValue,
  onValueChange,
  onValueCommit,
  min = 0,
  max = 100,
  step = 1,
  disabled = false,
  name,
  size = 'sm',
  glass = true,
  tone = 'auto',
  'aria-label': ariaLabel,
  'aria-labelledby': ariaLabelledBy,
  className = '',
}: GlassSliderProps) {
  const s = sizes[size]
  const trackTone =
    tone === 'dark'
      ? 'bg-white/14'
      : tone === 'light'
        ? 'bg-black/12'
        : 'bg-black/12 dark:bg-white/14'

  const thumbFallback =
    tone === 'dark'
      ? 'border-white/30 bg-white/90 shadow-[0_2px_8px_rgba(0,0,0,0.45)]'
      : tone === 'light'
        ? 'border-black/15 bg-white/95 shadow-[0_2px_8px_rgba(15,23,42,0.22)]'
        : 'border-black/15 bg-white/90 shadow-[0_2px_8px_rgba(15,23,42,0.25)] dark:border-white/30 dark:bg-white/90'

  return (
    <Slider
      value={value}
      defaultValue={defaultValue}
      onValueChange={(next) => {
        if (typeof next === 'number') onValueChange?.(next)
      }}
      onValueCommit={(next) => {
        if (typeof next === 'number') onValueCommit?.(next)
      }}
      min={min}
      max={max}
      step={step}
      disabled={disabled}
      name={name}
      className={`w-full select-none data-[disabled]:opacity-45 ${className}`}
    >
      <SliderControl className={`relative flex w-full cursor-pointer items-center touch-none ${s.control}`}>
        <SliderTrack className={`relative w-full overflow-visible rounded-full ${s.track} ${trackTone}`}>
          <SliderIndicator className="rounded-full bg-[#007aff] dark:bg-[#0a84ff]" />
          <SliderThumb
            aria-label={ariaLabel}
            aria-labelledby={ariaLabelledBy}
            data-glass-host={glass ? '' : undefined}
            data-glass-slide="disc"
            className={`rounded-full border backdrop-blur-md outline-none has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-[#3291FF] ${s.thumb} ${thumbFallback}`}
          >
            {glass && <GlassLayer material="clear" tint={0.35} pull={false} />}
          </SliderThumb>
        </SliderTrack>
      </SliderControl>
    </Slider>
  )
}

export default GlassSlider
