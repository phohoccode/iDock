import { useCallback, useEffect, useState } from "react";
import {
  api,
  isTauriEnv,
  isWindowMaximized,
  listenWindowResized,
  toggleMaximizeWindow,
} from "../lib/tauri";

export function useWindowState(showToast: (text: string, isError?: boolean) => void) {
  const [miniMode, setMiniMode] = useState(false);
  const [isMaximized, setIsMaximized] = useState(false);

  // Sync window maximized state on mount & resize (handles snap/maximize/restore)
  useEffect(() => {
    if (!isTauriEnv()) return;
    let active = true;
    const syncMax = () => {
      void isWindowMaximized()
        .then((m) => {
          if (active) setIsMaximized(m);
        })
        .catch(() => {});
    };
    syncMax();
    let unlisten: (() => void) | null = null;
    void listenWindowResized(syncMax).then((fn) => {
      if (active) unlisten = fn;
      else fn();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const handleToggleMaximize = useCallback(async () => {
    if (!isTauriEnv()) {
      setIsMaximized((prev) => !prev);
      return;
    }
    try {
      const next = await toggleMaximizeWindow();
      setIsMaximized(next);
    } catch (e) {
      showToast(String(e), true);
    }
  }, [showToast]);

  const toggleMiniMode = useCallback(async () => {
    const next = !miniMode;
    if (next) setIsMaximized(false);
    setMiniMode(next);
    if (isTauriEnv()) {
      await api.setMiniMode(next);
    }
  }, [miniMode]);

  return {
    miniMode,
    isMaximized,
    handleToggleMaximize,
    toggleMiniMode,
  };
}
