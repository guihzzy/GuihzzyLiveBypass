import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "framer-motion";
import { AppWindow, LogOut, Power } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import logoUrl from "../assets/logo.png";
import type { AppSettings, TunnelStatus } from "../types";

interface TrayStatePayload {
  status: TunnelStatus;
  settings: AppSettings;
}

const RED = "#e11d2e";

export function TrayMenu() {
  const [status, setStatus] = useState<TunnelStatus>({ state: "idle" });
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [version, setVersion] = useState("1.0.0");
  const [busyAction, setBusyAction] = useState<"tunnel" | "autostart" | null>(
    null
  );
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const syncState = useCallback(async () => {
    try {
      const payload = await invoke<TrayStatePayload>("get_tray_state");
      setStatus(payload.status);
      setSettings(payload.settings);
      setErrorMsg(null);
    } catch {
      // Ignore transient wake errors
    }
  }, []);

  useEffect(() => {
    void syncState();
    void getVersion()
      .then(setVersion)
      .catch(() => {});

    const unlistenStatus = listen<TunnelStatus>("tunnel-status", (e) => {
      setStatus(e.payload);
    });
    const unlistenSettings = listen<AppSettings>("settings-updated", (e) => {
      setSettings(e.payload);
    });
    const unlistenFocus = getCurrentWindow().listen("tauri://focus", () => {
      void syncState();
    });
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") void getCurrentWindow().hide();
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("keydown", onKeyDown);
      void unlistenStatus.then((f) => f());
      void unlistenSettings.then((f) => f());
      void unlistenFocus.then((f) => f());
    };
  }, [syncState]);

  const isRunning =
    status.state === "active" ||
    status.state === "switching" ||
    status.state === "stopping" ||
    status.state === "connecting" ||
    status.state === "probing";

  const statusPill = (() => {
    switch (status.state) {
      case "active":
        return {
          dot: "bg-emerald-400 shadow-[0_0_7px_#34d399]",
          text: "ativo",
          textColor: "text-emerald-300",
        };
      case "switching":
        return {
          dot: "bg-amber-400 animate-pulse",
          text: "trocando",
          textColor: "text-amber-200",
        };
      case "stopping":
        return {
          dot: "bg-amber-400 animate-pulse",
          text: "parando",
          textColor: "text-amber-200",
        };
      case "connecting":
        return {
          dot: "bg-amber-400 animate-pulse",
          text: "conectando",
          textColor: "text-amber-200",
        };
      case "probing":
        return {
          dot: "bg-amber-400 animate-pulse",
          text: "otimizando",
          textColor: "text-amber-200",
        };
      case "error":
        return {
          dot: "bg-rose-400",
          text: "erro",
          textColor: "text-rose-300",
        };
      default:
        return {
          dot: "bg-zinc-500",
          text: "inativo",
          textColor: "text-zinc-400",
        };
    }
  })();

  const handleToggleTunnel = async () => {
    if (busyAction) return;
    setBusyAction("tunnel");
    setErrorMsg(null);
    try {
      if (isRunning) {
        const next = await invoke<TunnelStatus>("stop_bypass");
        setStatus(next);
      } else {
        const mode = settings?.preferredMode ?? "protonAuto";
        const next = await invoke<TunnelStatus>("start_bypass", {
          mode,
          serverId: settings?.selectedServerId ?? null,
          confPath: settings?.savedConfPath ?? null,
        });
        setStatus(next);
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleOpenMain = () => {
    void invoke("show_main_window");
  };

  const handleToggleAutostart = async () => {
    if (!settings || busyAction) return;
    setBusyAction("autostart");
    setErrorMsg(null);
    try {
      const updated: AppSettings = {
        ...settings,
        startWithWindows: !settings.startWithWindows,
      };
      const saved = await invoke<AppSettings>("save_app_settings", {
        settings: updated,
      });
      setSettings(saved);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleQuit = () => {
    void invoke("quit_app");
  };

  const autostartOn = Boolean(settings?.startWithWindows);

  return (
    <div
      className="h-screen w-screen select-none bg-transparent p-2"
      onContextMenu={(event) => event.preventDefault()}
    >
      <motion.div
        initial={{ opacity: 0, y: 6, scale: 0.975 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.15, ease: [0.22, 1, 0.36, 1] }}
        className="flex h-full w-full flex-col overflow-hidden rounded-2xl border border-white/10 bg-[#1a1a1a] p-3 shadow-[0_18px_50px_rgba(0,0,0,0.9)]"
      >
        {/* Header */}
        <div className="flex h-10 shrink-0 items-center gap-2.5">
          <div className="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-[11px] border border-red-500/45 bg-[#2a0a0e]">
            <img
              src={logoUrl}
              alt=""
              draggable={false}
              className="h-full w-full object-cover"
            />
          </div>

          <div className="min-w-0 flex-1 leading-tight">
            <div className="truncate text-[13px] font-bold tracking-tight text-white">
              GuihzzyLiveBypass
            </div>
            <div className="mt-0.5 text-[11px] font-medium text-zinc-500">
              v{version}
            </div>
          </div>

          <span className="inline-flex h-6 shrink-0 items-center gap-1.5 rounded-full border border-white/10 bg-white/[0.03] px-2.5">
            <span
              className={`h-1.5 w-1.5 rounded-full ${statusPill.dot}`}
            />
            <span
              className={`text-[10px] font-medium leading-none ${statusPill.textColor}`}
            >
              {statusPill.text}
            </span>
          </span>
        </div>

        {/* Primary action */}
        <button
          type="button"
          disabled={busyAction === "tunnel"}
          onClick={handleToggleTunnel}
          style={{ backgroundColor: RED }}
          className="mt-3 flex h-10 w-full shrink-0 cursor-pointer items-center justify-center rounded-[9px] text-[13px] font-semibold text-white transition hover:brightness-110 active:scale-[0.985] disabled:cursor-default disabled:opacity-70"
        >
          {busyAction === "tunnel"
            ? isRunning
              ? "Desativando..."
              : "Ativando..."
            : isRunning
              ? "Desativar bypass"
              : "Ativar bypass"}
        </button>

        <AnimatePresence>
          {errorMsg && (
            <motion.p
              initial={{ opacity: 0, height: 0 }}
              animate={{ opacity: 1, height: "auto" }}
              exit={{ opacity: 0, height: 0 }}
              className="mt-1.5 line-clamp-2 shrink-0 text-[10px] leading-snug text-rose-300"
              title={errorMsg}
            >
              {errorMsg}
            </motion.p>
          )}
        </AnimatePresence>

        {/* Rows */}
        <div className="mt-1.5 flex flex-col">
          <button
            type="button"
            onClick={handleOpenMain}
            className="flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 text-left text-[12.5px] font-medium text-zinc-200 transition hover:bg-white/[0.06] hover:text-white"
          >
            <AppWindow className="h-4 w-4 shrink-0 text-zinc-400" />
            <span>Abrir janela</span>
          </button>

          <button
            type="button"
            disabled={!settings || busyAction === "autostart"}
            onClick={handleToggleAutostart}
            className="flex h-9 w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2 text-left text-[12.5px] font-medium text-zinc-200 transition hover:bg-white/[0.06] hover:text-white disabled:cursor-default disabled:opacity-60"
          >
            <span className="flex min-w-0 items-center gap-2.5">
              <Power className="h-4 w-4 shrink-0 text-zinc-400" />
              <span className="truncate">Iniciar com o Windows</span>
            </span>

            <span
              className={`relative inline-flex h-[20px] w-[36px] shrink-0 items-center rounded-full p-[2px] transition-colors ${
                autostartOn ? "bg-[#e11d2e]" : "bg-zinc-700/90"
              }`}
            >
              <span
                className={`h-4 w-4 rounded-full bg-white shadow-sm transition-transform ${
                  autostartOn ? "translate-x-4" : "translate-x-0"
                }`}
              />
            </span>
          </button>
        </div>

        {/* Footer */}
        <div className="mt-auto shrink-0 border-t border-white/10 pt-2">
          <button
            type="button"
            onClick={handleQuit}
            className="flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 text-left text-[12.5px] font-medium text-zinc-300 transition hover:bg-white/[0.06] hover:text-white"
          >
            <LogOut className="h-4 w-4 shrink-0 text-zinc-400" />
            <span>Sair</span>
          </button>
        </div>
      </motion.div>
    </div>
  );
}
