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
    <footer className="apple-tabbar shrink-0 px-3 pt-2 pb-2.5">
      <nav className="grid grid-cols-4 gap-1">
        {tabs.map((tab) => {
          const Icon = tab.icon;
          const active = activeTab === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => onSelect(tab.id)}
              className="relative z-10 flex cursor-pointer items-center justify-center gap-1.5 rounded-[11px] px-2 py-2 text-[12px] font-semibold transition-colors duration-150 select-none"
              style={{
                color: active ? "var(--accent)" : "var(--text-secondary)",
              }}
            >
              {active && (
                <motion.span
                  layoutId="flat-tab-pill"
                  transition={SPRING_PILL}
                  className="absolute inset-0 -z-10 rounded-[11px]"
                  style={{
                    backgroundColor: "var(--accent-soft)",
                  }}
                />
              )}
              <Icon className="h-[15px] w-[15px] shrink-0" strokeWidth={active ? 2.2 : 1.85} />
              <span className="truncate">{tab.label}</span>
              {tab.badge !== undefined && (
                <span
                  className="inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] font-bold text-white tabular-nums"
                  style={{ backgroundColor: "var(--red)" }}
                >
                  {tab.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>
      <div className="mt-1 text-center text-[10px] font-medium text-[var(--text-tertiary)]">
        iDock v{version}
      </div>
    </footer>
  );
}
