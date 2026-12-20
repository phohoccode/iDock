import {
  Select, SelectContent, SelectItem, SelectLabel, SelectList, SelectTrigger, SelectValue,
} from '@ui-sdk/react/select';
import { ChevronDown } from 'lucide-react';

interface Props {
  label: string;
  options: string[];
  value: string;
  onValueChange: (value: string) => void;
  tone: 'light' | 'dark';
}

export function UiSelect({ label, options, value, onValueChange, tone }: Props) {
  return (
    <Select value={value} onValueChange={(next) => {
      if (typeof next === 'string' && options.includes(next)) onValueChange(next);
    }}>
      <div className="flex flex-col gap-1">
        <SelectLabel className="text-[10px] font-medium">{label}</SelectLabel>
        <SelectTrigger className="flex h-7 cursor-pointer items-center justify-between rounded-lg border border-current/15 px-3 text-[11px] hover:border-blue-500">
          <SelectValue />
          <ChevronDown size={14} aria-hidden="true" />
        </SelectTrigger>
      </div>
      <SelectContent sideOffset={4} className={`z-50 rounded-xl border border-current/15 p-1 text-xs shadow-lg ${
        tone === 'dark' ? 'bg-[#202637] text-white' : 'bg-white text-slate-900'
      }`}>
        <SelectList className="max-h-64 overflow-y-auto">
          {options.map(option => (
            <SelectItem key={option} value={option} className="flex min-h-9 cursor-pointer items-center rounded-lg px-3 data-[highlighted]:bg-blue-500/20 data-[selected]:font-bold">
              {option}
            </SelectItem>
          ))}
        </SelectList>
      </SelectContent>
    </Select>
  );
}
