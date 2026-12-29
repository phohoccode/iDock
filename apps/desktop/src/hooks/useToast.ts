import { useCallback, useEffect, useRef, useState } from "react";
import type { ToastNotice } from "../lib/types";

export function useToast() {
  const [toast, setToast] = useState<ToastNotice | null>(null);
  const timerRef = useRef<number | null>(null);

  const showToast = useCallback((text: string, isError = false, durationMs?: number) => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
    }
    setToast({ id: Date.now(), isError, text });
    const ms = durationMs ?? (isError ? 5200 : 3600);
    timerRef.current = window.setTimeout(() => {
      setToast(null);
      timerRef.current = null;
    }, ms);
  }, []);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  return { toast, showToast };
}
