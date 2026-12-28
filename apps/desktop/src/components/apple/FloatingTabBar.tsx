import { motion } from "motion/react";
import { FolderOpen, ShieldCheck, SlidersHorizontal, Smartphone } from "lucide-react";
import type { UiStrings } from "../../lib/i18n";
import { SPRING_PILL } from "../../lib/motion";
import type { HubTab } from "../../lib/types";

interface FloatingTabBarProps {
  activeTab: HubTab;
  onSelect: (tab: HubTab) => void;
  strings: UiStrings;
  version: string;
  doctorIssues?: number;
}

export function FloatingTabBar({
  activeTab,
  onSelect,
  strings,
  version,
  doctorIssues = 0,
}: FloatingTabBarProps) {
  const tabs: { id: HubTab; label: string; icon: typeof Smartphone; badge?: number }[] = [
    { id: "devices", label: strings.tabDevices, icon: Smartphone },
    { id: "files", label: strings.tabFiles, icon: FolderOpen },
    {
      id: "doctor",
      label: strings.tabDoctor,
      icon: ShieldCheck,
      badge: doctorIssues > 0 ? doctorIssues : undefined,
    },
    { id: "settings", label: strings.tabSettings, icon: SlidersHorizontal },
  ];

  return (
    <div className="shrink-0 px-4 pt-2 pb-3">
      <div className="apple-dock mx-auto flex w-fit items-center gap-1 rounded-full p-1.5">
        {tabs.map((tab) => {
          const Icon = tab.icon;
          const active = activeTab === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => onSelect(tab.id)}
              className="relative z-10 flex cursor-pointer items-center gap-1.5 rounded-full px-2.5 sm:px-3.5 py-2 text-[12px] sm:text-[12.5px] font-medium transition-colors duration-150 select-none"
              style={{
                color: active ? "var(--accent)" : "var(--text-secondary)",
              }}
            >
              {active && (
                <motion.span
                  layoutId="floating-tab-pill"
                  transition={SPRING_PILL}
                  className="absolute inset-0 -z-10 rounded-full"
                  style={{
                    backgroundColor: "var(--accent-soft)",
                    border: "1px solid var(--accent-border)",
                  }}
                />
              )}
              <Icon className="h-[15px] w-[15px] shrink-0" strokeWidth={active ? 2.2 : 1.85} />
              <span className="whitespace-nowrap">{tab.label}</span>
              {tab.badge !== undefined && (
                <span
                  className="ml-0.5 inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] font-semibold text-white tabular-nums"
                  style={{ backgroundColor: "var(--red)" }}
                >
                  {tab.badge}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <div className="mt-1.5 text-center text-[10.5px] font-medium text-[var(--text-tertiary)]">
        iDock v{version} · by phohoccode
      </div>
    </div>
  );
}
