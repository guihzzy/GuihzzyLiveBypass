import { Activity, BookOpen, FileText, Settings } from "lucide-react";
import type { DockTab } from "../types";

interface BottomDockProps {
  activeModal: DockTab;
  logCount: number;
  onSelect: (tab: DockTab) => void;
}

export function BottomDock({ activeModal, logCount, onSelect }: BottomDockProps) {
  const items: { id: Exclude<DockTab, null>; label: string; icon: typeof Settings }[] = [
    { id: "settings", label: "Ajustes", icon: Settings },
    { id: "guide", label: "Guia", icon: BookOpen },
    { id: "logs", label: "Relatório", icon: FileText },
    { id: "diagnostics", label: "Diagnóstico", icon: Activity },
  ];

  return (
    <nav className="relative z-20 flex justify-center pb-4">
      <div className="flex items-center gap-1 rounded-2xl border border-purple-500/20 bg-[#0A0712]/90 px-2.5 py-1.5 shadow-[0_12px_35px_rgba(0,0,0,0.75)] backdrop-blur-xl">
        {items.map((item) => {
          const Icon = item.icon;
          const isOpen = activeModal === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onSelect(isOpen ? null : item.id)}
              className={`relative flex items-center gap-1.5 sm:gap-2 rounded-xl px-2.5 sm:px-4 py-2 text-[11px] sm:text-xs font-medium transition ${
                isOpen
                  ? "text-white"
                  : "text-zinc-400 hover:bg-purple-500/10 hover:text-zinc-100"
              }`}
            >
              <Icon
                className={`h-3.5 w-3.5 ${
                  isOpen ? "text-purple-300" : "text-purple-400/80"
                }`}
              />
              <span>{item.label}</span>
              {item.id === "logs" && logCount > 0 && (
                <span className="rounded-full bg-purple-500/25 px-1.5 py-0.2 text-[10px] font-semibold text-purple-200">
                  {logCount > 99 ? "99+" : logCount}
                </span>
              )}
              {isOpen && (
                <span className="absolute bottom-0.5 left-3 right-3 h-[2px] rounded-full bg-gradient-to-r from-purple-400 to-fuchsia-400 shadow-[0_0_8px_#c084fc]" />
              )}
            </button>
          );
        })}
      </div>
    </nav>
  );
}
