'use client';

import { useEffect, useRef, useState } from 'react';
import { X } from 'lucide-react';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import { GlassCard } from '@/components/liquid-glass/glass-card';

interface Props {
  swUrl: string;
  scopeUrl: string;
  updateReady: string;
  reloadBtn: string;
  dismissAria: string;
}

export default function PwaUpdateToast({
  swUrl,
  scopeUrl,
  updateReady,
  reloadBtn,
  dismissAria,
}: Props) {
  const toastRef = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const el = toastRef.current;
    if (el && el.classList.contains('flex') && !el.classList.contains('hidden')) {
      setVisible(true);
    }
    const onPwaUpdate = (event: Event) => {
      const next = (event as CustomEvent<{ visible?: boolean }>).detail?.visible;
      if (typeof next === 'boolean') setVisible(next);
    };
    window.addEventListener('idock:pwa-update', onPwaUpdate);
    return () => window.removeEventListener('idock:pwa-update', onPwaUpdate);
  }, []);

  return (
    <div
      ref={toastRef}
      id="pwa-update-toast"
      data-sw-url={swUrl}
      data-scope-url={scopeUrl}
      role="status"
      aria-live="polite"
      className={`fixed right-4 bottom-4 z-50 max-w-[calc(100vw-2rem)] ${visible ? 'flex' : 'hidden'}`}
    >
      <GlassCard
        blur={4}
        className="flex items-center gap-3 rounded-2xl px-4 py-2.5 text-xs"
      >
        <span
          className="h-2 w-2 shrink-0 rounded-full"
          style={{ backgroundColor: 'var(--emerald)' }}
          aria-hidden="true"
        />
        <span className="font-medium">{updateReady}</span>
        <GlassButton
          id="pwa-update-reload"
          material="tinted"
          size="sm"
          pull={false}
          className="h-8 rounded-lg bg-[var(--accent)] px-3 text-xs font-semibold text-white"
        >
          {reloadBtn}
        </GlassButton>
        <GlassButton
          id="pwa-update-dismiss"
          material="clear"
          size="sm"
          pull={false}
          aria-label={dismissAria}
          onClick={() => setVisible(false)}
          className="h-8 w-8 rounded-lg px-0"
        >
          <X className="h-3.5 w-3.5" aria-hidden="true" />
        </GlassButton>
      </GlassCard>
    </div>
  );
}
