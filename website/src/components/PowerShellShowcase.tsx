import { Fragment, useEffect, useReducer, useRef, useState, type KeyboardEvent } from 'react';
import { Check, Copy, LoaderCircle } from 'lucide-react';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import type { Dictionary } from '@/i18n/types';

type CliDictionary = Dictionary['modes']['tabs']['cli'];
type Command = CliDictionary['commands'][number];
type Phase = 'IDLE' | 'TYPING' | 'EXECUTING' | 'STREAMING_OUTPUT' | 'COMPLETED' | 'CANCELLED';

interface Playback {
  phase: Phase;
  commandIndex: number;
  typed: number;
  shown: number;
}

type Action =
  | { type: 'select'; commandIndex: number }
  | { type: 'advance'; scheduled: Playback; command: Command; reducedMotion: boolean };

function play(state: Playback, action: Action): Playback {
  if (action.type === 'select') {
    const phase = state.phase === 'COMPLETED' || state.phase === 'IDLE' ? 'TYPING' : 'CANCELLED';
    return { phase, commandIndex: action.commandIndex, typed: 0, shown: 0 };
  }

  // Ignore a callback queued before selection changed, even if it already left the timer queue.
  if (action.scheduled !== state) return state;

  const length = action.command.command.length;
  const total = action.command.output.length;
  if (action.reducedMotion) return { ...state, phase: 'COMPLETED', typed: length, shown: total };

  switch (state.phase) {
    case 'IDLE':
    case 'CANCELLED':
      return { ...state, phase: 'TYPING' };
    case 'TYPING': {
      const typed = state.typed + 1;
      return { ...state, typed, phase: typed === length ? 'EXECUTING' : 'TYPING' };
    }
    case 'EXECUTING':
      return { ...state, phase: total ? 'STREAMING_OUTPUT' : 'COMPLETED' };
    case 'STREAMING_OUTPUT': {
      const shown = state.shown + 1;
      return { ...state, shown, phase: shown === total ? 'COMPLETED' : 'STREAMING_OUTPUT' };
    }
    case 'COMPLETED':
      return state;
  }
}

function nextDelay(playback: Playback, command: Command) {
  switch (playback.phase) {
    case 'IDLE':
      return 100;
    case 'CANCELLED':
      return 0;
    case 'TYPING':
      return 20 + Math.random() * 25 + (command.command[playback.typed - 1] === ' ' ? 40 : 0);
    case 'EXECUTING':
      return command.id === 'version' ? 205 : 290;
    case 'STREAMING_OUTPUT':
      return command.output[playback.shown].delayMs;
    case 'COMPLETED':
      return 0;
  }
}

function outputColor(line: string) {
  if (/^\[(OK|PASS)\]/i.test(line)) return 'text-emerald-400';
  if (/^\[WARN\]/i.test(line)) return 'text-amber-300';
  if (/^\[(ERR|ERROR|FAIL)\]/i.test(line)) return 'text-rose-400';
  if (/^\[(INFO|SKIP)\]/i.test(line)) return 'text-cyan-200/75';
  return 'text-slate-200';
}

const cursor = <span aria-hidden="true" className="terminal-caret inline-block h-[1em] w-[0.55em] align-[-0.13em] bg-sky-300" />;

interface Props {
  dict: CliDictionary;
  initialCommandIndex: number;
  onCommandSelect: (index: number) => void;
  version: string;
  sourceBuildUrl: string;
}

export default function PowerShellShowcase({ dict, initialCommandIndex, onCommandSelect, version, sourceBuildUrl }: Props) {
  const [playback, dispatch] = useReducer(play, {
    phase: 'IDLE',
    commandIndex: initialCommandIndex,
    typed: 0,
    shown: 0,
  });
  const [copiedCommand, setCopiedCommand] = useState<string | null>(null);
  const viewport = useRef<HTMLDivElement>(null);
  const command = dict.commands[playback.commandIndex];
  const visibleSteps = command.output.slice(0, playback.shown);
  const progress = visibleSteps.at(-1)?.progress;
  const typing = playback.phase === 'TYPING' || playback.phase === 'IDLE' || playback.phase === 'CANCELLED';
  const running = playback.phase === 'EXECUTING' || playback.phase === 'STREAMING_OUTPUT';
  // Append text nodes while typing so existing selection ranges keep their endpoints.
  const typedCommand = Array.from(command.command.slice(0, playback.typed), (character, index) => (
    <Fragment key={index}>{character}</Fragment>
  ));
  const executableLength = command.command.split(' ', 1)[0].length;

  useEffect(() => {
    if (playback.phase === 'COMPLETED') return;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const timer = window.setTimeout(() => {
      dispatch({ type: 'advance', scheduled: playback, command, reducedMotion });
    }, reducedMotion ? 0 : nextDelay(playback, command));
    return () => window.clearTimeout(timer);
  }, [playback, command]);

  useEffect(() => {
    const transcript = viewport.current;
    if (!transcript) return;

    const selection = transcript.ownerDocument.getSelection();
    if (selection && !selection.isCollapsed && selection.getRangeAt(0).intersectsNode(transcript)) return;

    transcript.scrollTop = transcript.scrollHeight;
  }, [playback]);

  useEffect(() => {
    if (!copiedCommand) return;
    const timer = window.setTimeout(() => setCopiedCommand(null), 1600);
    return () => window.clearTimeout(timer);
  }, [copiedCommand]);

  const copyCommand = async () => {
    try {
      await navigator.clipboard.writeText(command.command);
      setCopiedCommand(command.command);
    } catch {
      // The full command remains selectable when the Clipboard API is unavailable.
    }
  };

  function selectTranscript(event: KeyboardEvent<HTMLDivElement>) {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey || event.key.toLowerCase() !== 'a') return;

    const selection = event.currentTarget.ownerDocument.getSelection();
    if (!selection) return;

    event.preventDefault();
    selection.selectAllChildren(event.currentTarget);
  }

  return (
    <div className="grid grid-cols-1 items-start gap-10 lg:grid-cols-12">
      <div className="lg:col-span-5">
        <h2 className="text-3xl font-semibold leading-[1.12] tracking-tight sm:text-4xl" style={{ color: 'var(--text)' }}>
          {dict.headline}
        </h2>
        <p className="mt-3 text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
          {dict.description}
        </p>
        <a
          className="mt-2 inline-block text-sm underline underline-offset-4"
          href={sourceBuildUrl}
          style={{ color: 'var(--accent-text)' }}
        >
          {dict.sourceBuildLink}
        </a>

        <div className="mt-8 divide-y divide-[var(--divider)] border-t border-[var(--divider)]">
          {dict.commands.map((entry, index) => {
            const selected = index === playback.commandIndex;
            return (
              <button
                key={entry.id}
                type="button"
                aria-pressed={selected}
                aria-controls="powershell-transcript"
                onClick={() => {
                  dispatch({ type: 'select', commandIndex: index });
                  onCommandSelect(index);
                }}
                className="w-full cursor-pointer border-l-2 py-3.5 pl-4 text-left transition-colors"
                style={{
                  borderLeftColor: selected ? 'var(--accent)' : 'transparent',
                  borderBottomColor: 'var(--divider)',
                }}
              >
                <span className="block font-mono text-xs font-semibold" style={{ color: selected ? 'var(--accent-text)' : 'var(--text)' }}>
                  {entry.command}
                </span>
                <span className="mt-1 block text-xs" style={{ color: 'var(--text-muted)' }}>
                  {entry.summary}
                </span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="min-w-0 lg:col-span-7">
        <div
          className="dark-code-surface overflow-hidden rounded-2xl border border-white/10 bg-[#0b0e14] text-slate-200"
          style={{ boxShadow: 'var(--shadow-window)' }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-white/10 bg-[#121620] px-4 py-3">
            <div className="flex min-w-0 items-center gap-2 font-mono text-xs text-slate-300">
              <span className="hidden shrink-0 gap-1.5 sm:flex" aria-hidden="true">
                <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
              </span>
              <span>PowerShell</span>
              <span aria-hidden="true" className="text-slate-600">/</span>
              <span className="text-slate-400">{dict.previewLabel}</span>
            </div>
            <GlassButton
              material="clear"
              size="sm"
              pull={false}
              aria-label={copiedCommand === command.command ? dict.copiedBtn : dict.copyBtn}
              onClick={copyCommand}
              icon={
                copiedCommand === command.command ? (
                  <Check className="h-3.5 w-3.5 text-emerald-400" aria-hidden="true" />
                ) : (
                  <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                )
              }
              iconPosition="start"
              className="h-8 rounded-lg px-2.5 font-mono text-[11px] text-slate-200"
            >
              {copiedCommand === command.command ? dict.copiedBtn : dict.copyBtn}
            </GlassButton>
          </div>

          <div
            ref={viewport}
            id="powershell-transcript"
            data-phase={playback.phase}
            role="region"
            aria-label={`PowerShell · ${dict.previewLabel} · ${command.command}`}
            tabIndex={0}
            onKeyDown={selectTranscript}
            className="thin-scrollbar surface-scroll-dark h-[350px] overflow-auto overscroll-contain whitespace-pre-wrap break-words p-5 font-mono font-code-ligatures text-xs leading-relaxed"
          >
            <div aria-hidden="true" className="mb-3">
              <span className="text-slate-400">PS&gt; </span>
              <span className="text-sky-400">{typedCommand.slice(0, executableLength)}</span>
              <span className="text-slate-100">{typedCommand.slice(executableLength)}</span>
              {typing && cursor}
            </div>

            <div role="log" aria-relevant="additions">
              {visibleSteps.map((step, index) => step.lines.length > 0 && (
                <div key={index}>
                  {step.lines.map((line, lineIndex) => (
                    <div key={lineIndex} className={outputColor(line)}>
                      {line.replace('{version}', version || '—') || '\u00A0'}
                    </div>
                  ))}
                </div>
              ))}
            </div>

            {progress !== undefined && (
              <div
                role="progressbar"
                aria-label={dict.progressLabel}
                aria-valuenow={progress}
                className="mt-3 h-1.5 max-w-56 overflow-hidden rounded-full bg-white/10"
              >
                <div
                  className="h-full rounded-full bg-sky-400 transition-[width] duration-200 motion-reduce:transition-none"
                  style={{ width: `${progress}%` }}
                />
              </div>
            )}

            {running && (
              <div className="mt-3 flex items-center gap-2 text-slate-400">
                <LoaderCircle className="h-3.5 w-3.5 motion-safe:animate-spin" aria-hidden="true" />
                <span>{dict.runningLabel}</span>
              </div>
            )}

            {playback.phase === 'COMPLETED' && (
              <div className="mt-3" aria-hidden="true">
                <span className="text-slate-400">PS&gt; </span>
                {cursor}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
