import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  BookOpen,
  FileText,
  Home,
  Settings,
  Zap,
} from "lucide-react";
import { useState } from "react";
import logoUrl from "../assets/logo.png";
import type { DockTab, TunnelStatus, WireSockStatus } from "../types";

const SIDEBAR_EASE = [0.22, 1, 0.36, 1] as const;

export type SidebarSection = "home" | "connections" | Exclude<DockTab, null>;

interface SidebarProps {
  activeSection: SidebarSection;
  status: TunnelStatus;
  wiresock: WireSockStatus;
  installingWireSock: boolean;
  onNavigate: (section: SidebarSection) => void;
}

export function Sidebar({
  activeSection,
  status,
  wiresock,
  installingWireSock,
  onNavigate,
}: SidebarProps) {
  const [collapsed, setCollapsed] = useState(false);

  const navItems: {
    id: SidebarSection;
    label: string;
    icon: typeof Home;
  }[] = [
    { id: "home", label: "Início", icon: Home },
    { id: "connections", label: "Conexões", icon: Zap },
    { id: "logs", label: "Logs", icon: FileText },
    { id: "settings", label: "Configurações", icon: Settings },
    { id: "guide", label: "Guia", icon: BookOpen },
    { id: "diagnostics", label: "Diagnóstico", icon: Activity },
  ];

  const footerInfo = (() => {
    if (status.state === "switching") {
      return {
        dot: "bg-amber-400 animate-pulse shadow-[0_0_8px_#fbbf24]",
        title: "Trocando rota",
        subtitle: "O Discord continua conectado.",
      };
    }
    if (status.state === "stopping") {
      return {
        dot: "bg-amber-400 animate-pulse",
        title: "Parando túnel",
        subtitle: "Encerrando o WireSock...",
      };
    }
    if (status.state === "active") {
      return {
        dot: "bg-emerald-400 shadow-[0_0_8px_#34d399]",
        title: "Túnel Ativo",
        subtitle: "Discord isolado com segurança.",
      };
    }
    if (installingWireSock) {
      return {
        dot: "bg-purple-400 animate-pulse shadow-[0_0_8px_#c084fc]",
        title: "WireSock VPN",
        subtitle: "Instalando driver CLI...",
      };
    }
    if (wiresock.installed) {
      return {
        dot: "bg-purple-400 shadow-[0_0_8px_#a855f7]",
        title: "WireSock VPN",
        subtitle: "Pronto para conectar.",
      };
    }
    return {
      dot: "bg-amber-400",
      title: "WireSock VPN",
      subtitle: "Driver pendente.",
    };
  })();

  return (
    <motion.aside
      initial={false}
      animate={{ width: collapsed ? 72 : 184 }}
      transition={{ duration: 0.28, ease: SIDEBAR_EASE }}
      className="relative z-20 flex shrink-0 flex-col justify-between overflow-hidden border-r border-purple-500/15 bg-[#07050C]/90 px-3 py-5 backdrop-blur-xl"
    >
      <div>
        {/* Brand Header (clicável como toggle hambúrguer) */}
        <div className="mb-7 flex flex-col items-center justify-center px-1 pt-1">
          <motion.button
            type="button"
            onClick={() => setCollapsed((prev) => !prev)}
            title={collapsed ? "Expandir menu" : "Recolher menu"}
            aria-label={collapsed ? "Expandir menu" : "Recolher menu"}
            aria-expanded={!collapsed}
            whileHover={{ scale: 1.06 }}
            whileTap={{ scale: 0.94 }}
            className="group flex cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl p-1 focus:outline-none"
          >
            <motion.img
              src={logoUrl}
              alt="GuihzzyBypass"
              animate={{
                width: collapsed ? 40 : 48,
                height: collapsed ? 40 : 48,
              }}
              transition={{ duration: 0.24, ease: SIDEBAR_EASE }}
              className="object-contain drop-shadow-[0_0_18px_rgba(168,85,247,0.45)] transition-[filter] group-hover:drop-shadow-[0_0_24px_rgba(168,85,247,0.75)]"
            />
            <AnimatePresence initial={false}>
              {!collapsed && (
                <motion.span
                  initial={{ opacity: 0, height: 0, y: -4 }}
                  animate={{ opacity: 1, height: "auto", y: 0 }}
                  exit={{ opacity: 0, height: 0, y: -4 }}
                  transition={{ duration: 0.2, ease: SIDEBAR_EASE }}
                  className="overflow-hidden whitespace-nowrap text-sm font-bold tracking-tight text-white"
                >
                  Guihzzy<span className="text-purple-400">Bypass</span>
                </motion.span>
              )}
            </AnimatePresence>
          </motion.button>
        </div>

        {/* Navigation Links */}
        <nav className="space-y-1">
          {navItems.map((item) => {
            const Icon = item.icon;
            const isActive = activeSection === item.id;
            return (
              <button
                key={item.id}
                type="button"
                title={collapsed ? item.label : undefined}
                onClick={() => onNavigate(item.id)}
                className={`flex w-full items-center rounded-xl py-2.5 text-xs font-medium transition-all duration-200 ${
                  collapsed ? "justify-center gap-0 px-0" : "gap-3 px-3.5"
                } ${
                  isActive
                    ? "bg-gradient-to-r from-[#5B21B6] via-[#6D28D9] to-[#4C1D95] text-white shadow-[0_6px_22px_rgba(124,58,237,0.38)] border border-purple-400/35"
                    : "text-zinc-400 hover:bg-purple-500/10 hover:text-zinc-100 border border-transparent"
                }`}
              >
                <Icon
                  className={`h-4 w-4 shrink-0 ${
                    isActive ? "text-white" : "text-zinc-400"
                  }`}
                />
                <AnimatePresence initial={false}>
                  {!collapsed && (
                    <motion.span
                      initial={{ opacity: 0, width: 0, x: -6 }}
                      animate={{ opacity: 1, width: "auto", x: 0 }}
                      exit={{ opacity: 0, width: 0, x: -6 }}
                      transition={{ duration: 0.2, ease: SIDEBAR_EASE }}
                      className="overflow-hidden whitespace-nowrap"
                    >
                      {item.label}
                    </motion.span>
                  )}
                </AnimatePresence>
              </button>
            );
          })}
        </nav>
      </div>

      {/* Bottom Sidebar Card */}
      <div
        title={
          collapsed ? `${footerInfo.title}: ${footerInfo.subtitle}` : undefined
        }
        className={`relative overflow-hidden border border-purple-500/20 bg-[#0B0813]/95 transition-all duration-200 ${
          collapsed ? "flex items-center justify-center rounded-xl p-2.5" : "rounded-2xl p-3"
        }`}
      >
        <AnimatePresence mode="wait" initial={false}>
          {collapsed ? (
            <motion.div
              key="footer-collapsed"
              initial={{ opacity: 0, scale: 0.8 }}
              animate={{ opacity: 1, scale: 1 }}
              exit={{ opacity: 0, scale: 0.8 }}
              transition={{ duration: 0.16, ease: SIDEBAR_EASE }}
              className="flex items-center justify-center py-0.5"
            >
              <span className={`h-2.5 w-2.5 rounded-full ${footerInfo.dot}`} />
            </motion.div>
          ) : (
            <motion.div
              key="footer-expanded"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.18, ease: SIDEBAR_EASE }}
            >
              <div className="relative z-10 space-y-1">
                <div className="flex items-center gap-2">
                  <span className={`h-2 w-2 shrink-0 rounded-full ${footerInfo.dot}`} />
                  <span className="whitespace-nowrap text-[11px] font-semibold text-white">
                    {footerInfo.title}
                  </span>
                </div>
                <p className="text-[10px] leading-snug text-zinc-400">
                  {footerInfo.subtitle}
                </p>
              </div>

              {/* Subtle purple wave line inside mini card */}
              <svg
                viewBox="0 0 160 34"
                className="pointer-events-none mt-2 h-6 w-full opacity-75"
                preserveAspectRatio="none"
              >
                <path
                  d="M0 24 Q 40 6, 82 20 T 160 12"
                  fill="none"
                  stroke="#9333EA"
                  strokeWidth="1.5"
                  strokeOpacity="0.6"
                />
                <path
                  d="M0 28 Q 52 14, 96 24 T 160 18 L 160 34 L 0 34 Z"
                  fill="#7C3AED"
                  fillOpacity="0.14"
                />
              </svg>
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </motion.aside>
  );
}
