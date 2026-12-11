import { useState } from 'react';
import { Monitor, Terminal, Copy, Check } from 'lucide-react';
import type { Dictionary } from '@/i18n/types';

type ModeTab = 'gui' | 'cli';

interface Props {
  dict: Dictionary['modes'];
  basePath: string;
  versionTag: string;
}

const TAB_ORDER: ModeTab[] = ['gui', 'cli'];

export default function ModesShowcase({ dict, basePath, versionTag }: Props) {
  const [activeTab, setActiveTab] = useState<ModeTab>('gui');
  const [activeCaptureIdx, setActiveCaptureIdx] = useState(0);
  const [activeCmdIdx, setActiveCmdIdx] = useState(0);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const normalizedBase = basePath.endsWith('/') ? basePath : `${basePath}/`;
  const captures = dict.tabs.gui.captures;
  const commands = dict.tabs.cli.commands;
  const currentCapture = captures[activeCaptureIdx] ?? captures[0];
  const currentCommand = commands[activeCmdIdx] ?? commands[0];
  const activeTabIndex = TAB_ORDER.indexOf(activeTab);

  const copyCommand = async (id: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedId(id);
      window.setTimeout(() => setCopiedId(null), 1600);
    } catch {
      // Clipboard blocked in non-secure context
    }
  };

  return (
    <section
      id="modes"
      className="scroll-mt-20 border-b py-16 sm:py-22"
      style={{ borderColor: 'var(--divider)' }}
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        {/* Header + Shared-Layout Sliding Tab Switcher */}
        <div className="flex flex-col justify-between gap-8 lg:flex-row lg:items-end">
          <div className="max-w-2xl">
            <div
              className="mb-3 text-xs font-semibold uppercase tracking-[0.14em]"
              style={{ color: 'var(--accent-text)' }}
            >
              {dict.eyebrow}
            </div>
            <h2
              className="text-3xl font-semibold tracking-tight sm:text-5xl sm:leading-[1.08]"
              style={{ color: 'var(--text)' }}
            >
              {dict.title}
            </h2>
            <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--text-secondary)' }}>
              {dict.subtitle}
            </p>
          </div>

          {/* Minimal Sliding Tab Bar (Shared Indicator Transition) */}
          <div
            className="relative grid w-full max-w-[300px] grid-cols-2 rounded-xl border p-1 lg:w-[300px]"
            style={{
              borderColor: 'var(--border)',
              backgroundColor: 'var(--bg-subtle)',
            }}
            role="tablist"
            aria-label="iDock Interfaces"
          >
            <span
              aria-hidden="true"
              className="pointer-events-none absolute top-1 bottom-1 left-1 w-[calc((100%-8px)/2)] rounded-lg transition-transform duration-300"
              style={{
                backgroundColor: 'var(--accent)',
                transform: `translateX(${activeTabIndex * 100}%)`,
                transitionTimingFunction: 'var(--ease-spring)',
              }}
            />
            {(
              [
                { id: 'gui', label: dict.tabs.gui.label, Icon: Monitor },
                { id: 'cli', label: dict.tabs.cli.label, Icon: Terminal },
              ] as const
            ).map(({ id, label, Icon }) => {
              const active = activeTab === id;
              return (
                <button
                  key={id}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => setActiveTab(id)}
                  className="relative z-10 inline-flex h-9 cursor-pointer items-center justify-center gap-1.5 rounded-lg px-2 text-xs font-semibold transition-colors"
                  style={{ color: active ? '#ffffff' : 'var(--text-secondary)' }}
                >
                  <Icon className="h-3.5 w-3.5 shrink-0" />
                  <span className="truncate">{label}</span>
                </button>
              );
            })}
          </div>
        </div>

        {/* Single Clean Open Showcase Stage (ZERO outer wrapper card!) */}
        <div className="mt-10 border-t pt-10" style={{ borderColor: 'var(--divider)' }}>
          {/* GUI STAGE */}
          {activeTab === 'gui' && (
            <div className="grid grid-cols-1 items-center gap-12 lg:grid-cols-12">
              <div className="lg:col-span-5">
                <div className="text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--emerald)' }}>
                  {dict.tabs.gui.capturesTitle}
                </div>
                <h3 className="mt-2.5 text-2xl font-semibold tracking-tight" style={{ color: 'var(--text)' }}>
                  {dict.tabs.gui.headline}
                </h3>
                <p className="mt-3 text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                  {dict.tabs.gui.description}
                </p>

                {/* Open Hairline Capture List (no nested boxes) */}
                <div className="mt-8 divide-y border-t" style={{ borderColor: 'var(--divider)' }}>
                  {captures.map((cap, idx) => {
                    const selected = idx === activeCaptureIdx;
                    return (
                      <button
                        key={cap.id}
                        type="button"
                        onClick={() => setActiveCaptureIdx(idx)}
                        className="group flex w-full cursor-pointer items-start gap-4 border-l-2 py-4 pl-4 text-left transition-all"
                        style={{
                          borderLeftColor: selected ? 'var(--accent)' : 'transparent',
                          borderBottomColor: 'var(--divider)',
                        }}
                      >
                        <div className="flex-1">
                          <div
                            className="text-sm font-semibold transition-colors"
                            style={{ color: selected ? 'var(--text)' : 'var(--text-secondary)' }}
                          >
                            {cap.title}
                          </div>
                          <p
                            className="mt-1 text-xs leading-relaxed"
                            style={{ color: selected ? 'var(--text-secondary)' : 'var(--text-muted)' }}
                          >
                            {cap.caption}
                          </p>
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Generous Open HiDPI Screenshot Display (no enclosing box!) */}
              <div className="flex flex-col items-center justify-center lg:col-span-7">
                <div className="relative flex min-h-[460px] w-full items-center justify-center py-4">
                  <img
                    key={currentCapture.id}
                    src={`${normalizedBase}${currentCapture.image.replace(/\.png$/i, '.webp')}`}
                    alt={currentCapture.title}
                    width={360}
                    height={540}
                    loading="lazy"
                    decoding="async"
                    className="h-auto max-h-[540px] w-auto rounded-[24px] object-contain transition-all duration-300"
                    style={{ boxShadow: 'var(--shadow-window)' }}
                  />
                </div>
                <div className="mt-3 text-center text-xs" style={{ color: 'var(--text-muted)' }}>
                  {currentCapture.title}
                </div>
              </div>
            </div>
          )}

          {/* CLI STAGE */}
          {activeTab === 'cli' && (
            <div className="grid grid-cols-1 items-start gap-10 lg:grid-cols-12">
              <div className="lg:col-span-5">
                <h3 className="text-2xl font-semibold tracking-tight" style={{ color: 'var(--text)' }}>
                  {dict.tabs.cli.headline}
                </h3>
                <p className="mt-3 text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                  {dict.tabs.cli.description}
                </p>

                <div className="mt-8 divide-y border-t" style={{ borderColor: 'var(--divider)' }}>
                  {commands.map((cmd, idx) => {
                    const selected = idx === activeCmdIdx;
                    return (
                      <button
                        key={cmd.id}
                        type="button"
                        onClick={() => setActiveCmdIdx(idx)}
                        className="w-full cursor-pointer border-l-2 py-3.5 pl-4 text-left transition-all"
                        style={{
                          borderLeftColor: selected ? 'var(--accent)' : 'transparent',
                          borderBottomColor: 'var(--divider)',
                        }}
                      >
                        <div
                          className="font-mono text-xs font-semibold"
                          style={{ color: selected ? 'var(--accent-text)' : 'var(--text)' }}
                        >
                          $ {cmd.command}
                        </div>
                        <div className="mt-1 text-xs" style={{ color: 'var(--text-muted)' }}>
                          {cmd.summary}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Single Crisp Interactive Terminal Window */}
              <div className="lg:col-span-7">
                <div
                  className="overflow-hidden rounded-2xl border border-white/10 bg-[#0b0e14] text-slate-200"
                  style={{ boxShadow: 'var(--shadow-window)' }}
                >
                  <div className="flex items-center justify-between border-b border-white/10 bg-[#121620] px-4 py-3">
                    <div className="flex items-center gap-2 font-mono text-xs text-slate-400">
                      <span className="flex gap-1.5" aria-hidden="true">
                        <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                        <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                        <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                      </span>
                      <span className="ml-1">PowerShell — idock.exe</span>
                    </div>
                    <button
                      type="button"
                      onClick={() => copyCommand(currentCommand.id, currentCommand.command)}
                      className="btn-press inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border border-white/12 bg-white/5 px-2.5 font-mono text-[11px] text-slate-200 hover:bg-white/10"
                    >
                      {copiedId === currentCommand.id ? (
                        <>
                          <Check className="h-3.5 w-3.5 text-[#34d366]" />
                          <span className="text-[#34d366]">{dict.tabs.cli.copiedBtn}</span>
                        </>
                      ) : (
                        <>
                          <Copy className="h-3.5 w-3.5" />
                          <span>{dict.tabs.cli.copyBtn}</span>
                        </>
                      )}
                    </button>
                  </div>

                  <div className="min-h-[350px] overflow-x-auto p-5 font-mono font-code-ligatures text-xs leading-relaxed">
                    <div className="mb-3 text-sky-400">
                      <span className="text-slate-400">PS C:\Users\dev&gt; </span>
                      <span>{currentCommand.command}</span>
                    </div>
                    <pre className="whitespace-pre text-slate-200">
                      {currentCommand.output.map((rawLine, i) => {
                        const line = rawLine.replace(/v0\.2\.0/g, versionTag);
                        const isOk = line.includes('[OK]') || line.includes('[ok]') || line.includes('LOCKED');
                        const isLive = line.includes('[live]');
                        return (
                          <div
                            key={i}
                            className={
                              isOk ? 'text-[#34d366]' : isLive ? 'text-sky-300' : 'text-slate-300'
                            }
                          >
                            {line || '\u00A0'}
                          </div>
                        );
                      })}
                    </pre>
                  </div>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
