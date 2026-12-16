'use client'

import { Input, type InputProps } from '@ui-sdk/react/input'
import { Textarea, type TextareaProps } from '@ui-sdk/react/textarea'
import type { ComponentProps } from 'react'

import { GlassLayer } from './glass-layer'

export type GlassInputProps = Omit<ComponentProps<typeof Input>, 'className' | 'size'> &
  InputProps & {
    size?: 'xs' | 'sm' | 'md'
    tone?: 'auto' | 'dark' | 'light'
    glass?: boolean
    className?: string
    inputClassName?: string
  }

export type GlassTextareaProps = Omit<ComponentProps<typeof Textarea>, 'className'> &
  TextareaProps & {
    tone?: 'auto' | 'dark' | 'light'
    glass?: boolean
    className?: string
    textareaClassName?: string
  }

const inputSizes = {
  xs: 'h-7 rounded-lg px-2.5 text-[11px]',
  sm: 'h-9 rounded-xl px-3 text-xs',
  md: 'h-10 rounded-xl px-3.5 text-sm',
}

function toneClasses(tone: 'auto' | 'dark' | 'light') {
  if (tone === 'dark') {
    return 'border-white/15 bg-white/10 text-white placeholder:text-slate-400'
  }
  if (tone === 'light') {
    return 'border-black/10 bg-white/75 text-slate-900 placeholder:text-slate-500'
  }
  return 'border-black/10 bg-white/60 text-neutral-900 placeholder:text-neutral-500 dark:border-white/15 dark:bg-white/10 dark:text-white dark:placeholder:text-neutral-400'
}

/**
 * GlassInput — text field wrapped in a Liquid Glass surface.
 */
export function GlassInput({
  size = 'md',
  tone = 'auto',
  glass = true,
  className = '',
  inputClassName = '',
  ...rest
}: GlassInputProps) {
  return (
    <div
      data-glass-host={glass ? '' : undefined}
      className={`relative flex items-center border shadow-sm backdrop-blur-md transition-colors focus-within:ring-2 focus-within:ring-[#3291FF] ${inputSizes[size]} ${toneClasses(tone)} ${className}`}
    >
      {glass && <GlassLayer material="clear" swell={false} pull={false} />}
      <Input
        className={`relative z-10 h-full w-full min-w-0 bg-transparent text-inherit outline-none placeholder:text-current/55 disabled:cursor-not-allowed disabled:opacity-45 ${inputClassName}`}
        {...rest}
      />
    </div>
  )
}

/**
 * GlassTextarea — multiline text area wrapped in a Liquid Glass surface.
 */
export function GlassTextarea({
  tone = 'auto',
  glass = false,
  className = '',
  textareaClassName = '',
  ...rest
}: GlassTextareaProps) {
  return (
    <div
      data-glass-host={glass ? '' : undefined}
      className={`relative flex rounded-xl border p-3 shadow-sm backdrop-blur-md transition-colors focus-within:ring-2 focus-within:ring-[#3291FF] ${toneClasses(tone)} ${className}`}
    >
      {glass && <GlassLayer material="clear" swell={false} pull={false} />}
      <Textarea
        className={`relative z-10 w-full min-w-0 resize-none bg-transparent text-inherit outline-none placeholder:text-current/55 disabled:cursor-not-allowed disabled:opacity-45 ${textareaClassName}`}
        {...rest}
      />
    </div>
  )
}

export default GlassInput
