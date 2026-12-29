import { X } from "lucide-react";

interface IosInputProps {
  value: string;
  onChange: (val: string) => void;
  onSubmit?: () => void;
  placeholder?: string;
  autoFocus?: boolean;
  className?: string;
}

export function IosInput({
  value,
  onChange,
  onSubmit,
  placeholder,
  autoFocus = false,
  className = "",
}: IosInputProps) {
  return (
    <div
      className={`flex h-8 flex-1 items-center gap-1.5 rounded-[10px] px-2.5 transition-colors focus-within:ring-2 focus-within:ring-[var(--accent)]/30 ${className}`}
      style={{
        backgroundColor: "var(--surface-subtle)",
        border: "1px solid var(--card-border)",
      }}
    >
      <input
        type="text"
        autoFocus={autoFocus}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            onSubmit?.();
          }
        }}
        placeholder={placeholder}
        className="min-w-0 flex-1 bg-transparent text-[12.5px] font-medium text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:outline-none"
      />
      {value.length > 0 && (
        <button
          type="button"
          onClick={() => onChange("")}
          className="flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded-full bg-[var(--surface-active)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
        >
          <X className="h-2.5 w-2.5" />
        </button>
      )}
    </div>
  );
}
