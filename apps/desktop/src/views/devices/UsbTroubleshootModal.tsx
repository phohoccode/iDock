import {
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  Loader2,
  RefreshCw,
  ShieldCheck,
  Smartphone,
  Usb,
  X,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useState } from "react";
import { IosButton } from "../../components/apple/IosButton";
import {
  ANDROID_OEM_GUIDES,
  ANDROID_UNIVERSAL_USB_STEPS,
  type AndroidOemGuideKey,
  WINDOWS_OPTIONAL_UPDATES_URI,
} from "../../lib/androidUsbGuide";
import type { UiStrings } from "../../lib/i18n";
import { EASE_APPLE } from "../../lib/motion";
import { api, isTauriEnv } from "../../lib/tauri";
import type { AndroidUsbOemHint, ResolvedLanguage } from "../../lib/types";

interface UsbTroubleshootModalProps {
  open: boolean;
  lang: ResolvedLanguage;
  strings: UiStrings;
  onClose: () => void;
  onRescan: () => void;
  onOpenDoctor: () => void;
}

export function UsbTroubleshootModal({
  open,
  lang,
  strings,
  onClose,
  onRescan,
  onOpenDoctor,
}: UsbTroubleshootModalProps) {
  const [selectedOem, setSelectedOem] = useState<AndroidOemGuideKey>("samsung");
  const [usbHints, setUsbHints] = useState<AndroidUsbOemHint[]>([]);
  const [probing, setProbing] = useState(false);
  const vi = lang === "vi";

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  useEffect(() => {
    if (!open || !isTauriEnv()) return;
    let alive = true;
    setProbing(true);
    api
      .detectAndroidUsbHints()
      .then((hints) => {
        if (!alive) return;
        setUsbHints(hints);
        const first = hints[0];
        if (first && ANDROID_OEM_GUIDES.some((g) => g.key === first.oemKey)) {
          setSelectedOem(first.oemKey as AndroidOemGuideKey);
        }
      })
      .catch(() => {
        if (alive) setUsbHints([]);
      })
      .finally(() => {
        if (alive) setProbing(false);
      });
    return () => {
      alive = false;
    };
  }, [open]);

  const activeGuide =
    ANDROID_OEM_GUIDES.find((g) => g.key === selectedOem) ?? ANDROID_OEM_GUIDES[0];
  const universalSteps = ANDROID_UNIVERSAL_USB_STEPS[lang];
  const detectedHint = usbHints[0] ?? null;

  const openUrl = (url: string) => {
    if (isTauriEnv()) {
      void api.openExternalUrl(url);
    } else if (url.startsWith("http")) {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  };

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.16 }}
          onClick={onClose}
          className="absolute inset-0 z-50 flex items-center justify-center p-3"
          style={{
            backgroundColor: "rgba(0, 0, 0, 0.42)",
            backdropFilter: "blur(6px)",
          }}
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.96, y: 8 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96, y: 8 }}
            transition={EASE_APPLE}
            onClick={(e) => e.stopPropagation()}
            className="apple-popover flex max-h-[90%] w-full max-w-[476px] flex-col overflow-hidden rounded-[20px]"
          >
            {/* Header */}
            <div
              className="flex items-center justify-between gap-2 px-4 py-3.5"
              style={{ borderBottom: "1px solid var(--divider)" }}
            >
              <div className="flex items-center gap-2.5">
                <div
                  className="flex h-8 w-8 items-center justify-center rounded-xl"
                  style={{
                    backgroundColor: "var(--accent-soft)",
                    color: "var(--accent)",
                  }}
                >
                  <Usb className="h-4 w-4" />
                </div>
                <div>
                  <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                    {strings.usbGuideTitle}
                  </h2>
                  <p className="text-[11px] text-[var(--text-secondary)]">
                    {strings.usbGuideSubtitle}
                  </p>
                </div>
              </div>
              <button
                type="button"
                onClick={onClose}
                className="cursor-pointer rounded-full p-1.5 text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)]"
                aria-label={strings.tooltipClose}
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {/* Scrollable Body */}
            <div className="apple-scroll flex-1 space-y-3.5 px-4 py-3.5">
              {/* Live Windows PnP Detection Banner */}
              {probing ? (
                <div
                  className="flex items-center gap-2 rounded-[14px] px-3 py-2.5 text-[12px] text-[var(--text-secondary)]"
                  style={{ backgroundColor: "var(--surface-subtle)" }}
                >
                  <Loader2 className="h-3.5 w-3.5 animate-spin text-[var(--accent)]" />
                  <span>{strings.usbGuideProbing}</span>
                </div>
              ) : detectedHint ? (
                <div
                  className="rounded-[14px] p-3"
                  style={{
                    backgroundColor: "var(--amber-soft)",
                    border: "1px solid var(--amber-border)",
                  }}
                >
                  <div className="flex items-start gap-2.5">
                    <AlertTriangle
                      className="mt-0.5 h-4 w-4 shrink-0"
                      style={{ color: "var(--amber)" }}
                    />
                    <div className="min-w-0 flex-1">
                      <p className="text-[12.5px] font-semibold text-[var(--text-primary)]">
                        {detectedHint.hasDriverProblem
                          ? strings.usbGuideDetectedDriverProblem(detectedHint.oemName)
                          : strings.usbGuideDetectedNoAdb(detectedHint.oemName)}
                      </p>
                      <div className="mt-2 flex flex-wrap gap-2">
                        {detectedHint.driverUrl && (
                          <IosButton
                            variant="primary"
                            size="xs"
                            onClick={() => openUrl(detectedHint.driverUrl!)}
                          >
                            <ExternalLink className="h-3 w-3" />
                            {strings.usbGuideBtnDownloadDriver(detectedHint.oemName)}
                          </IosButton>
                        )}
                        <IosButton
                          variant="secondary"
                          size="xs"
                          onClick={() => openUrl(WINDOWS_OPTIONAL_UPDATES_URI)}
                        >
                          <ExternalLink className="h-3 w-3" />
                          {strings.usbGuideBtnOptionalUpdates}
                        </IosButton>
                      </div>
                    </div>
                  </div>
                </div>
              ) : null}

              {/* Universal 3-Step Checklist */}
              <div
                className="rounded-[14px] p-3"
                style={{
                  backgroundColor: "var(--shell-bg)",
                  border: "1px solid var(--card-border)",
                }}
              >
                <div className="mb-2 flex items-center gap-1.5 text-[11px] font-semibold tracking-wide text-[var(--text-secondary)] uppercase">
                  <CheckCircle2 className="h-3.5 w-3.5 text-[var(--green)]" />
                  <span>{strings.usbGuideQuickChecksTitle}</span>
                </div>
                <ul className="space-y-1.5 text-[12px] leading-relaxed text-[var(--text-primary)]">
                  {universalSteps.map((step, idx) => (
                    <li key={idx} className="flex items-start gap-2">
                      <span
                        className="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full text-[10px] font-bold"
                        style={{
                          backgroundColor: "var(--accent-soft)",
                          color: "var(--accent)",
                        }}
                      >
                        {idx + 1}
                      </span>
                      <span>{step}</span>
                    </li>
                  ))}
                </ul>
              </div>

              {/* OEM Brand Selector */}
              <div>
                <div className="mb-2 flex items-center gap-1.5 text-[11px] font-semibold tracking-wide text-[var(--text-secondary)] uppercase">
                  <Smartphone className="h-3.5 w-3.5 text-[var(--accent)]" />
                  <span>{strings.usbGuideByBrandTitle}</span>
                </div>

                <div className="flex flex-wrap gap-1.5">
                  {ANDROID_OEM_GUIDES.map((g) => {
                    const active = g.key === selectedOem;
                    const isDetected = detectedHint?.oemKey === g.key;
                    return (
                      <button
                        key={g.key}
                        type="button"
                        onClick={() => setSelectedOem(g.key)}
                        className="cursor-pointer rounded-full px-2.5 py-1 text-[11.5px] font-medium transition-all"
                        style={{
                          backgroundColor: active ? "var(--accent)" : "var(--surface-subtle)",
                          color: active ? "#fff" : "var(--text-primary)",
                          border: isDetected && !active
                            ? "1px solid var(--amber)"
                            : "1px solid transparent",
                        }}
                      >
                        {vi ? g.labelVi : g.labelEn}
                      </button>
                    );
                  })}
                </div>

                {/* Selected Brand Card */}
                <div
                  className="mt-2.5 rounded-[14px] p-3"
                  style={{
                    backgroundColor: "var(--shell-bg)",
                    border: "1px solid var(--card-border)",
                  }}
                >
                  <p className="text-[12.5px] font-semibold text-[var(--text-primary)]">
                    {vi ? activeGuide.headlineVi : activeGuide.headlineEn}
                  </p>
                  <ul className="mt-2 space-y-1.5 text-[12px] leading-relaxed text-[var(--text-secondary)]">
                    {(vi ? activeGuide.stepsVi : activeGuide.stepsEn).map((line, i) => (
                      <li key={i} className="flex items-start gap-2">
                        <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent)]" />
                        <span>{line}</span>
                      </li>
                    ))}
                  </ul>

                  <div className="mt-3 flex flex-wrap gap-2">
                    {activeGuide.driverUrl && (
                      <IosButton
                        variant="tinted"
                        size="xs"
                        onClick={() => openUrl(activeGuide.driverUrl!)}
                      >
                        <ExternalLink className="h-3 w-3" />
                        {vi ? activeGuide.driverLabelVi : activeGuide.driverLabelEn}
                      </IosButton>
                    )}
                    <IosButton
                      variant="secondary"
                      size="xs"
                      onClick={() => openUrl(WINDOWS_OPTIONAL_UPDATES_URI)}
                    >
                      <ExternalLink className="h-3 w-3" />
                      {strings.usbGuideBtnOptionalUpdates}
                    </IosButton>
                  </div>
                </div>
              </div>
            </div>

            {/* Footer Actions */}
            <div
              className="flex flex-wrap items-center justify-between gap-2 px-4 py-3"
              style={{ borderTop: "1px solid var(--divider)" }}
            >
              <IosButton
                variant="secondary"
                size="xs"
                onClick={() => {
                  onClose();
                  onOpenDoctor();
                }}
              >
                <ShieldCheck className="h-3.5 w-3.5" />
                {strings.usbGuideBtnOpenDoctor}
              </IosButton>
              <div className="flex items-center gap-2">
                <IosButton
                  variant="primary"
                  size="xs"
                  onClick={() => {
                    onClose();
                    onRescan();
                  }}
                >
                  <RefreshCw className="h-3 w-3" />
                  {strings.btnRescan}
                </IosButton>
              </div>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
