import React, { useRef, useState } from 'react';
import { ArrowUp, ClipboardPaste, Plus } from 'lucide-react';
import { composeVietnameseInput } from '../vietnameseInput';
import type { HeroSimCopy } from '../types';

export function NotesApp({
  copy,
  locale,
  landscape,
  isAirPlay,
  typingMode,
  noteText,
  onNoteChange,
  onInsertQuickNote,
  onPasteNote,
}: {
  copy: HeroSimCopy;
  locale: 'en' | 'vi';
  landscape: boolean;
  isAirPlay: boolean;
  typingMode: 'vni' | 'telex';
  noteText: string;
  onNoteChange: (val: string) => void;
  onInsertQuickNote: (chip: string) => void;
  onPasteNote: () => void;
}) {
  const isVi = locale === 'vi';
  const taRef = useRef<HTMLTextAreaElement | null>(null);

  const handleChange = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    const raw = e.target.value;
    const caret = e.target.selectionStart;
    const { value, caret: nextCaret } = composeVietnameseInput(noteText, raw, typingMode, caret);
    onNoteChange(value);
    if (typeof nextCaret === 'number') {
      requestAnimationFrame(() => {
        if (taRef.current) {
          taRef.current.selectionStart = nextCaret;
          taRef.current.selectionEnd = nextCaret;
        }
      });
    }
  };

  return (
    <div className="flex h-full w-full flex-col bg-[#1c1c1e] pt-8 pb-5 text-white">
      {/* iOS Notes Toolbar */}
      <div className="flex shrink-0 items-center justify-between border-b border-white/10 px-3 pb-1.5">
        <span className="text-[11px] font-semibold text-amber-400">{copy.phoneApps.notes}</span>
        <div className="flex items-center gap-1">
          <span className="rounded bg-amber-400/15 px-1.5 py-0.5 font-mono text-[8px] font-semibold uppercase text-amber-300">
            {typingMode}
          </span>
          <button
            type="button"
            disabled={isAirPlay}
            onClick={onPasteNote}
            className="inline-flex cursor-pointer items-center gap-0.5 rounded-md bg-sky-500/20 px-1.5 py-0.5 text-[8.5px] font-medium text-sky-300 hover:bg-sky-500/30 disabled:opacity-40"
          >
            <ClipboardPaste className="h-2.5 w-2.5" />
            <span>{copy.notesPasteBtn}</span>
          </button>
          <button
            type="button"
            disabled={isAirPlay}
            onClick={() => onNoteChange('')}
            title={isVi ? 'Ghi chú mới' : 'New note'}
            className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-md bg-white/8 text-amber-300 hover:bg-white/15 disabled:opacity-40"
          >
            <Plus className="h-3 w-3" />
          </button>
        </div>
      </div>

      {/* Paper Body */}
      <div className="flex min-h-0 flex-1 flex-col px-3 pt-2">
        {!landscape && (
          <div className="mb-1 flex items-center justify-between text-[9px] text-zinc-400">
            <span>{isVi ? 'Hôm nay · 13:04' : 'Today · 13:04'}</span>
            <span>{isVi ? 'Thử gõ tie6ng1 / tieesng' : 'Live keyboard ready'}</span>
          </div>
        )}
        <textarea
          ref={taRef}
          value={noteText}
          onChange={handleChange}
          disabled={isAirPlay}
          placeholder={copy.notesPlaceholder}
          className="thin-scrollbar surface-scroll-dark min-h-0 flex-1 resize-none bg-transparent text-[11px] leading-relaxed text-zinc-100 placeholder:text-zinc-500 focus:outline-none disabled:opacity-60"
        />

        <div className="mt-1.5 flex shrink-0 flex-wrap gap-1 border-t border-white/10 pt-1.5">
          {copy.notesQuickChips.map((chip) => (
            <button
              key={chip}
              type="button"
              disabled={isAirPlay}
              onClick={() => onInsertQuickNote(chip)}
              className="cursor-pointer rounded-full border border-white/10 bg-white/6 px-2 py-0.5 text-[8.5px] text-zinc-200 hover:bg-white/12 disabled:opacity-40"
            >
              + {chip}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

interface ChatMsg {
  id: number;
  from: 'me' | 'them';
  text: string;
}

export function MessagesApp({
  locale,
  landscape,
  isAirPlay,
  typingMode,
}: {
  locale: 'en' | 'vi';
  landscape: boolean;
  isAirPlay: boolean;
  typingMode: 'vni' | 'telex';
}) {
  const isVi = locale === 'vi';
  const [messages, setMessages] = useState<ChatMsg[]>(() =>
    isVi
      ? [
          { id: 1, from: 'them', text: 'Bạn đang nhắn tin trên iPhone từ laptop đó hả?' },
          { id: 2, from: 'me', text: 'Đúng rồi! Dùng iDock v0.5.0 gõ tiếng Việt thẳng từ máy tính luôn.' },
        ]
      : [
          { id: 1, from: 'them', text: 'Are you texting from your Windows laptop?' },
          { id: 2, from: 'me', text: 'Yep! Typing straight into iPhone with iDock v0.5.0.' },
        ]
  );
  const [draft, setDraft] = useState('');
  const inputRef = useRef<HTMLInputElement | null>(null);
  const nextId = useRef(3);

  const handleDraftChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const raw = e.target.value;
    const { value, caret } = composeVietnameseInput(draft, raw, typingMode, e.target.selectionStart);
    setDraft(value);
    if (typeof caret === 'number') {
      requestAnimationFrame(() => {
        if (inputRef.current) {
          inputRef.current.selectionStart = caret;
          inputRef.current.selectionEnd = caret;
        }
      });
    }
  };

  const send = () => {
    const trimmed = draft.trim();
    if (!trimmed || isAirPlay) return;
    const id = nextId.current++;
    setMessages((prev) => [...prev, { id, from: 'me', text: trimmed }]);
    setDraft('');
    window.setTimeout(() => {
      setMessages((prev) => [
        ...prev,
        {
          id: nextId.current++,
          from: 'them',
          text: isVi ? 'Mượt quá, không cần cầm điện thoại luôn!' : 'So smooth without picking up the phone!',
        },
      ]);
    }, 550);
  };

  return (
    <div className="flex h-full w-full flex-col bg-[#000000] pt-8 pb-5 text-white">
      {/* iMessage Header */}
      <div className="flex shrink-0 items-center justify-center gap-2 border-b border-white/10 bg-[#161618]/90 px-3 pb-1.5 backdrop-blur-md">
        <span className="flex h-5 w-5 items-center justify-center rounded-full bg-gradient-to-br from-sky-400 to-blue-600 text-[9px] font-bold">
          M
        </span>
        <div className="text-center">
          <div className="text-[10px] font-semibold leading-tight">{isVi ? 'Minh Anh' : 'Alex'}</div>
          {!landscape && <div className="text-[7.5px] text-zinc-400">iMessage</div>}
        </div>
      </div>

      {/* Chat Bubbles */}
      <div className="thin-scrollbar surface-scroll-dark min-h-0 flex-1 space-y-1.5 overflow-y-auto px-2.5 py-2">
        {messages.map((m) => (
          <div key={m.id} className={`flex ${m.from === 'me' ? 'justify-end' : 'justify-start'}`}>
            <div
              className={`max-w-[82%] rounded-2xl px-2.5 py-1.5 text-[9.5px] leading-snug ${
                m.from === 'me' ? 'bg-[#0a84ff] text-white' : 'bg-[#262629] text-zinc-100'
              }`}
            >
              {m.text}
            </div>
          </div>
        ))}
      </div>

      {/* Input Bar */}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          send();
        }}
        className="flex shrink-0 items-center gap-1.5 px-2.5 pt-1"
      >
        <input
          ref={inputRef}
          type="text"
          value={draft}
          onChange={handleDraftChange}
          disabled={isAirPlay}
          placeholder={isVi ? `iMessage (${typingMode.toUpperCase()})…` : 'iMessage…'}
          className="h-6 min-w-0 flex-1 rounded-full border border-white/15 bg-[#1c1c1e] px-2.5 text-[9.5px] text-white placeholder:text-zinc-500 focus:border-[#0a84ff] focus:outline-none disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={isAirPlay || !draft.trim()}
          className="flex h-6 w-6 shrink-0 cursor-pointer items-center justify-center rounded-full bg-[#30d158] text-black disabled:opacity-35"
          aria-label="Send"
        >
          <ArrowUp className="h-3.5 w-3.5 stroke-[2.5]" />
        </button>
      </form>
    </div>
  );
}

export function CalendarApp({ locale, landscape }: { locale: 'en' | 'vi'; landscape: boolean }) {
  const isVi = locale === 'vi';
  const days = isVi ? ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'] : ['M', 'T', 'W', 'T', 'F', 'S', 'S'];
  const dates = Array.from({ length: 31 }, (_, i) => i + 1);

  return (
    <div className="flex h-full w-full flex-col bg-[#0b0c10] pt-8 pb-5 px-3 text-white">
      <div className="flex shrink-0 items-baseline justify-between border-b border-white/10 pb-1.5">
        <span className="text-xs font-bold text-rose-500">{isVi ? 'Tháng 12, 2026' : 'December 2026'}</span>
        <span className="text-[9px] text-zinc-400">v0.5.0</span>
      </div>

      <div className={`min-h-0 flex-1 ${landscape ? 'grid grid-cols-2 gap-3 pt-1.5' : 'flex flex-col pt-2'}`}>
        <div>
          <div className="grid grid-cols-7 text-center text-[7.5px] font-semibold text-zinc-500">
            {days.map((d, idx) => (
              <span key={idx}>{d}</span>
            ))}
          </div>
          <div className="mt-1 grid grid-cols-7 gap-y-0.5 text-center text-[8.5px]">
            {/* Dec 1, 2026 starts on Tuesday -> 1 empty offset */}
            <span />
            {dates.slice(0, landscape ? 21 : 31).map((d) => {
              const today = d === 11;
              return (
                <span
                  key={d}
                  className={`mx-auto flex h-4.5 w-4.5 items-center justify-center rounded-full tabular-nums ${
                    today ? 'bg-rose-500 font-bold text-white' : 'text-zinc-300'
                  }`}
                >
                  {d}
                </span>
              );
            })}
          </div>
        </div>

        <div className="mt-auto space-y-1.5 pt-2">
          <div className="rounded-xl border-l-2 border-emerald-400 bg-white/6 px-2.5 py-1.5">
            <div className="text-[9px] font-semibold text-emerald-300">iDock v0.5.0</div>
            <div className="text-[8px] text-zinc-400">{isVi ? 'Âm thanh sẵn · Gõ tiếng Việt' : 'Built-in Audio · Easy Typing'}</div>
          </div>
          {!landscape && (
            <div className="rounded-xl border-l-2 border-sky-400 bg-white/6 px-2.5 py-1.5">
              <div className="text-[9px] font-semibold text-sky-300">{isVi ? 'Hình siêu nét, Wi-Fi mượt' : 'Sharp Screen & Steady Wi-Fi'}</div>
              <div className="text-[8px] text-zinc-400">{isVi ? 'Chuyển nhanh USB ↔ Wi-Fi' : 'Quick USB ↔ Wi-Fi Switch'}</div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
