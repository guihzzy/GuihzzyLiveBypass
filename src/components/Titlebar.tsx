import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import type { TunnelStatus } from "../types";

interface TitlebarProps {
  status?: TunnelStatus;
  compact?: boolean;
}

export function Titlebar({ compact = false }: TitlebarProps) {
  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleMaximize = () => {
    void getCurrentWindow().toggleMaximize();
  };

  const handleClose = () => {
    void getCurrentWindow().hide();
  };

  return (
    <header
      data-tauri-drag-region
      className="relative z-20 flex h-14 select-none items-center justify-between px-5"
    >
      <div className={compact ? "w-4" : "flex-1"} data-tauri-drag-region />

      <div data-tauri-drag-region className="flex items-center">
        <span
          data-tauri-drag-region
          className="rounded-full border border-purple-500/25 bg-[#0D0A16]/90 px-3 py-1 text-[11px] font-medium text-zinc-300 shadow-[0_0_24px_rgba(139,92,246,0.16)] backdrop-blur-md"
        >
          v1.0.0
        </span>
      </div>

      <div className="ml-4 flex items-center gap-1.5">
        <button
          type="button"
          onClick={handleMinimize}
          aria-label="Minimizar"
          className="flex h-7 w-7 items-center justify-center rounded-full border border-purple-500/20 bg-[#0E0A17]/80 text-zinc-400 transition hover:border-purple-400/50 hover:bg-purple-500/15 hover:text-white"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>
        {!compact && (
          <button
            type="button"
            onClick={handleMaximize}
            aria-label="Maximizar"
            className="flex h-7 w-7 items-center justify-center rounded-full border border-purple-500/20 bg-[#0E0A17]/80 text-zinc-400 transition hover:border-purple-400/50 hover:bg-purple-500/15 hover:text-white"
          >
            <Square className="h-3 w-3" />
          </button>
        )}
        <button
          type="button"
          onClick={handleClose}
          aria-label="Fechar para bandeja"
          className="flex h-7 w-7 items-center justify-center rounded-full border border-purple-500/20 bg-[#0E0A17]/80 text-zinc-400 transition hover:border-rose-400/50 hover:bg-rose-500/20 hover:text-rose-200"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
}
