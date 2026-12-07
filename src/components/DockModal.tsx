import { useEffect, useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import {
  Activity,
  ArrowLeftRight,
  Check,
  ChevronDown,
  Code2,
  Copy,
  Download,
  FolderOpen,
  ListFilter,
  Plus,
  Power,
  RefreshCw,
  Shield,
  Smartphone,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import type {
  AppSettings,
  DiscordDetection,
  DockTab,
  LogEntry,
  WireSockStatus,
} from "../types";
import { GuideCarousel } from "./GuideCarousel";

interface DockModalProps {
  tab: DockTab;
  settings: AppSettings;
  logs: LogEntry[];
  wiresock: WireSockStatus;
  discord: DiscordDetection;
  installingWireSock: boolean;
  onClose: () => void;
  onSaveSettings: (next: AppSettings, silent?: boolean) => Promise<void>;
  onClearLogs: () => void;
  onRefreshDiagnostics: () => Promise<void>;
  onInstallWireSock: () => Promise<void>;
}

const STANDARD_DISCORD_APPS = [
  "Discord",
  "DiscordPTB",
  "DiscordCanary",
  "DiscordDevelopment",
  "Vesktop",
];

function PurpleSwitch({
  checked,
  onChange,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border transition-colors duration-200 ${
        checked
          ? "border-purple-400/70 bg-gradient-to-r from-purple-600 to-fuchsia-600 shadow-[0_0_14px_rgba(168,85,247,0.45)]"
          : "border-purple-500/25 bg-[#09070F]"
      }`}
    >
      <span
        className={`inline-block h-4 w-4 transform rounded-full bg-white shadow transition-transform duration-200 ${
          checked ? "translate-x-6" : "translate-x-1"
        }`}
      />
    </button>
  );
}

export function DockModal({
  tab,
  settings,
  logs,
  wiresock,
  discord,
  installingWireSock,
  onClose,
  onSaveSettings,
  onClearLogs,
  onRefreshDiagnostics,
  onInstallWireSock,
}: DockModalProps) {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [newProc, setNewProc] = useState("");
  const [copied, setCopied] = useState(false);
  const [saving, setSaving] = useState(false);
  const [showAdvanced, setShowAdvanced] = useState(false);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const applyImmediate = async (next: AppSettings) => {
    setDraft(next);
    await onSaveSettings(next, true);
  };

  const toggleApp = (appName: string) => {
    const exists = draft.allowedApps.includes(appName);
    const nextApps = exists
      ? draft.allowedApps.filter((a) => a !== appName)
      : [...draft.allowedApps, appName];
    setDraft({ ...draft, allowedApps: nextApps });
  };

  const addCustomApp = () => {
    const clean = newProc.trim().replace(/\.exe$/i, "");
    if (!clean || draft.allowedApps.includes(clean)) return;
    setDraft({ ...draft, allowedApps: [...draft.allowedApps, clean] });
    setNewProc("");
  };

  const handleBrowseWireSock = async () => {
    const selected = await openDialog({
      multiple: false,
      title: "Localizar wiresock-client.exe",
      filters: [{ name: "Executável", extensions: ["exe"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      setDraft({ ...draft, customWiresockPath: selected });
    }
  };

  const handleSaveAdvanced = async () => {
    setSaving(true);
    try {
      await onSaveSettings(draft, false);
    } finally {
      setSaving(false);
    }
  };

  const handleCopyLogs = async () => {
    const text = logs
      .map((l) => `[${l.timestamp}] [${l.level.toUpperCase()}] [${l.source}] ${l.message}`)
      .join("\n");
    await navigator.clipboard.writeText(text || "Sem logs registrados.");
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const isAutoRoute = draft.preferredMode !== "protonManual";

  return (
    <AnimatePresence>
      {tab && (
        <motion.div
          key="dock-modal-backdrop"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          onClick={onClose}
          className="fixed inset-0 z-40 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm"
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.96, y: 12 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96, y: 12 }}
            transition={{ duration: 0.18 }}
            onClick={(e) => e.stopPropagation()}
            className="flex max-h-[85vh] w-full max-w-md flex-col overflow-hidden rounded-2xl border border-purple-500/30 bg-[#0B0812] shadow-[0_0_55px_rgba(139,92,246,0.25)]"
          >
            {/* Header */}
            <div className="flex items-center justify-between border-b border-purple-500/15 px-5 py-3.5">
              <div>
                {tab === "guide" && (
                  <p className="text-[10px] font-bold uppercase tracking-[0.18em] text-zinc-400">
                    Passo a passo
                  </p>
                )}
                <h3 className="text-sm font-bold text-white">
                  {tab === "settings" && "Ajustes"}
                  {tab === "guide" && "Como funciona"}
                  {tab === "logs" && "Relatório em Tempo Real"}
                  {tab === "diagnostics" && "Diagnóstico do Sistema"}
                </h3>
              </div>
              <button
                type="button"
                onClick={onClose}
                className="rounded-lg p-1 text-zinc-400 transition hover:bg-white/10 hover:text-white"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {/* Body */}
            <div className="flex-1 overflow-y-auto p-5 text-xs">
              {tab === "settings" && (
                <div className="space-y-4">
                  {/* OTIMIZAÇÃO DE ROTA */}
                  <div>
                    <p className="mb-2 text-[10px] font-bold uppercase tracking-[0.16em] text-zinc-400">
                      Otimização de Rota
                    </p>
                    <div className="grid grid-cols-2 gap-1.5 rounded-xl border border-purple-500/20 bg-[#06040A] p-1">
                      <button
                        type="button"
                        onClick={() =>
                          void applyImmediate({
                            ...draft,
                            preferredMode: "protonAuto",
                          })
                        }
                        className={`flex items-center justify-center gap-1.5 rounded-lg py-2 text-xs font-semibold transition ${
                          isAutoRoute
                            ? "border border-purple-400/50 bg-purple-600/20 text-white shadow-[0_0_16px_rgba(147,51,234,0.22)]"
                            : "border border-transparent text-zinc-400 hover:text-zinc-200"
                        }`}
                      >
                        <RefreshCw className="h-3.5 w-3.5 text-purple-300" />
                        <span>Automática</span>
                        {isAutoRoute && (
                          <Check className="h-3.5 w-3.5 text-purple-300" />
                        )}
                      </button>

                      <button
                        type="button"
                        onClick={() =>
                          void applyImmediate({
                            ...draft,
                            preferredMode: "protonManual",
                          })
                        }
                        className={`flex items-center justify-center gap-1.5 rounded-lg py-2 text-xs font-semibold transition ${
                          !isAutoRoute
                            ? "border border-purple-400/50 bg-purple-600/20 text-white shadow-[0_0_16px_rgba(147,51,234,0.22)]"
                            : "border border-transparent text-zinc-400 hover:text-zinc-200"
                        }`}
                      >
                        <ListFilter className="h-3.5 w-3.5 text-purple-300" />
                        <span>Manual</span>
                        {!isAutoRoute && (
                          <Check className="h-3.5 w-3.5 text-purple-300" />
                        )}
                      </button>
                    </div>
                  </div>

                  {/* 5 Core Toggles matching reference layout in Black & Purple */}
                  <div className="space-y-2.5">
                    {[
                      {
                        key: "startWithWindows" as const,
                        icon: Power,
                        title: "Iniciar com o Windows",
                        desc: "Abre só na bandeja, sem janela",
                        value: draft.startWithWindows,
                      },
                      {
                        key: "compactWindow" as const,
                        icon: Smartphone,
                        title: "Janela compacta",
                        desc: "Menor tamanho, em coluna, e trava o tamanho",
                        value: draft.compactWindow,
                      },
                      {
                        key: "backgroundAnimations" as const,
                        icon: Sparkles,
                        title: "Animações de fundo",
                        desc: "Desligue para gastar menos processador",
                        value: draft.backgroundAnimations,
                      },
                      {
                        key: "developerMode" as const,
                        icon: Code2,
                        title: "Modo desenvolvedor",
                        desc: "Janela de logs e tráfego do túnel",
                        value: draft.developerMode,
                      },
                      {
                        key: "autoRouteSwitch" as const,
                        icon: ArrowLeftRight,
                        title: "Troca automática de rota",
                        desc: "Recupera rotas Proton sem fechar o Discord",
                        value: draft.autoRouteSwitch,
                      },
                    ].map((row) => {
                      const Icon = row.icon;
                      return (
                        <div
                          key={row.key}
                          className="flex items-center justify-between gap-3 rounded-xl px-1 py-1.5 transition hover:bg-purple-500/[0.04]"
                        >
                          <div className="flex items-center gap-3 min-w-0">
                            <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl border border-purple-500/20 bg-[#120D1E] text-zinc-300">
                              <Icon className="h-4 w-4 text-purple-300" />
                            </div>
                            <div className="min-w-0">
                              <p className="text-xs font-semibold text-white">
                                {row.title}
                              </p>
                              <p className="truncate text-[11px] text-zinc-400">
                                {row.desc}
                              </p>
                            </div>
                          </div>

                          <PurpleSwitch
                            checked={row.value}
                            onChange={(val) =>
                              void applyImmediate({
                                ...draft,
                                [row.key]: val,
                              })
                            }
                          />
                        </div>
                      );
                    })}
                  </div>

                  {/* Expandable Advanced WireSock & Discord Process Filter */}
                  <div className="border-t border-purple-500/15 pt-3">
                    <button
                      type="button"
                      onClick={() => setShowAdvanced((v) => !v)}
                      className="flex w-full items-center justify-between rounded-xl border border-purple-500/20 bg-[#08060D] px-3 py-2 text-[11px] font-semibold text-purple-200 transition hover:border-purple-400/40"
                    >
                      <span>Avançado (AllowedApps & WireSock)</span>
                      <ChevronDown
                        className={`h-3.5 w-3.5 transition-transform ${
                          showAdvanced ? "rotate-180" : ""
                        }`}
                      />
                    </button>

                    <AnimatePresence>
                      {showAdvanced && (
                        <motion.div
                          initial={{ opacity: 0, height: 0 }}
                          animate={{ opacity: 1, height: "auto" }}
                          exit={{ opacity: 0, height: 0 }}
                          className="overflow-hidden"
                        >
                          <div className="mt-3 space-y-3 rounded-xl border border-purple-500/20 bg-[#07050B] p-3">
                            <div>
                              <p className="mb-1.5 font-semibold text-purple-200">
                                Processos isolados (AllowedApps)
                              </p>
                              <div className="flex flex-wrap gap-1.5">
                                {Array.from(
                                  new Set([
                                    ...STANDARD_DISCORD_APPS,
                                    ...draft.allowedApps,
                                  ])
                                ).map((appName) => {
                                  const checked =
                                    draft.allowedApps.includes(appName);
                                  return (
                                    <button
                                      key={appName}
                                      type="button"
                                      onClick={() => toggleApp(appName)}
                                      className={`rounded-lg border px-2 py-1 text-[10px] font-medium transition ${
                                        checked
                                          ? "border-purple-400/60 bg-purple-600/25 text-white"
                                          : "border-white/10 bg-white/[0.03] text-zinc-400"
                                      }`}
                                    >
                                      {appName}
                                    </button>
                                  );
                                })}
                              </div>
                              <div className="mt-2 flex gap-1.5">
                                <input
                                  type="text"
                                  value={newProc}
                                  onChange={(e) => setNewProc(e.target.value)}
                                  placeholder="Extra (ex: ArmCord)"
                                  className="flex-1 rounded-lg border border-purple-500/20 bg-[#0B0812] px-2.5 py-1.5 text-[11px] text-white outline-none focus:border-purple-400"
                                />
                                <button
                                  type="button"
                                  onClick={addCustomApp}
                                  className="inline-flex items-center gap-1 rounded-lg border border-purple-500/30 bg-purple-600/20 px-2.5 py-1.5 text-[11px] font-semibold text-purple-200"
                                >
                                  <Plus className="h-3 w-3" />
                                </button>
                              </div>
                            </div>

                            <div className="grid grid-cols-2 gap-2">
                              <div>
                                <label className="mb-1 block text-[10px] text-zinc-400">
                                  DNS (opcional)
                                </label>
                                <input
                                  type="text"
                                  value={draft.dnsOverride ?? ""}
                                  onChange={(e) =>
                                    setDraft({
                                      ...draft,
                                      dnsOverride: e.target.value.trim() || null,
                                    })
                                  }
                                  placeholder="10.2.0.1"
                                  className="w-full rounded-lg border border-purple-500/20 bg-[#0B0812] px-2.5 py-1.5 text-[11px] text-white outline-none"
                                />
                              </div>
                              <div>
                                <label className="mb-1 block text-[10px] text-zinc-400">
                                  Keepalive (s)
                                </label>
                                <input
                                  type="number"
                                  min={10}
                                  max={120}
                                  value={draft.persistentKeepalive}
                                  onChange={(e) =>
                                    setDraft({
                                      ...draft,
                                      persistentKeepalive: Math.max(
                                        10,
                                        Number(e.target.value) || 25
                                      ),
                                    })
                                  }
                                  className="w-full rounded-lg border border-purple-500/20 bg-[#0B0812] px-2.5 py-1.5 text-[11px] text-white outline-none"
                                />
                              </div>
                            </div>

                            <div>
                              <label className="mb-1 block text-[10px] text-zinc-400">
                                Caminho wiresock-client.exe
                              </label>
                              <div className="flex gap-1.5">
                                <input
                                  type="text"
                                  value={draft.customWiresockPath ?? ""}
                                  onChange={(e) =>
                                    setDraft({
                                      ...draft,
                                      customWiresockPath:
                                        e.target.value.trim() || null,
                                    })
                                  }
                                  placeholder="Automático"
                                  className="flex-1 rounded-lg border border-purple-500/20 bg-[#0B0812] px-2.5 py-1.5 text-[11px] text-white outline-none"
                                />
                                <button
                                  type="button"
                                  onClick={() => void handleBrowseWireSock()}
                                  className="rounded-lg border border-white/10 bg-white/[0.04] px-2.5 text-purple-300"
                                >
                                  <FolderOpen className="h-3.5 w-3.5" />
                                </button>
                              </div>
                            </div>

                            <div className="flex items-center justify-between pt-1">
                              <span className="text-[11px] text-zinc-300">
                                Network Lock (-network-lock)
                              </span>
                              <PurpleSwitch
                                checked={draft.networkLock}
                                onChange={(val) =>
                                  setDraft({ ...draft, networkLock: val })
                                }
                              />
                            </div>

                            <button
                              type="button"
                              disabled={saving}
                              onClick={() => void handleSaveAdvanced()}
                              className="w-full rounded-lg bg-gradient-to-r from-purple-600 to-violet-600 py-2 text-[11px] font-semibold text-white hover:brightness-110 disabled:opacity-50"
                            >
                              {saving ? "Salvando..." : "Salvar opções avançadas"}
                            </button>
                          </div>
                        </motion.div>
                      )}
                    </AnimatePresence>
                  </div>
                </div>
              )}

              {tab === "guide" && <GuideCarousel onClose={onClose} />}

              {tab === "logs" && (
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="text-zinc-400">
                      {logs.length} eventos registrados
                    </span>
                    <div className="flex gap-2">
                      <button
                        type="button"
                        onClick={() => void handleCopyLogs()}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-purple-500/25 bg-purple-500/10 px-2.5 py-1 text-[11px] font-medium text-purple-200 hover:bg-purple-500/20"
                      >
                        {copied ? (
                          <Check className="h-3 w-3 text-emerald-400" />
                        ) : (
                          <Copy className="h-3 w-3" />
                        )}
                        {copied ? "Copiado" : "Copiar"}
                      </button>
                      <button
                        type="button"
                        onClick={onClearLogs}
                        className="inline-flex items-center gap-1 rounded-lg border border-white/10 bg-white/[0.03] px-2.5 py-1 text-[11px] text-zinc-400 hover:text-white"
                      >
                        <Trash2 className="h-3 w-3" />
                        Limpar
                      </button>
                    </div>
                  </div>
                  <div className="h-64 overflow-y-auto rounded-xl border border-purple-500/20 bg-[#050408] p-3 font-mono text-[11px] leading-relaxed">
                    {logs.length === 0 ? (
                      <p className="text-zinc-500">
                        Nenhum evento ainda. Conecte ou inicie o túnel para acompanhar os logs em tempo real.
                      </p>
                    ) : (
                      logs.map((entry, idx) => (
                        <div key={`${entry.timestamp}-${idx}`} className="py-0.5">
                          <span className="text-zinc-600">[{entry.timestamp}]</span>{" "}
                          <span
                            className={
                              entry.level === "error"
                                ? "text-rose-400"
                                : entry.level === "warn"
                                  ? "text-amber-300"
                                  : "text-purple-400"
                            }
                          >
                            [{entry.source}]
                          </span>{" "}
                          <span className="text-zinc-200">{entry.message}</span>
                        </div>
                      ))
                    )}
                  </div>
                </div>
              )}

              {tab === "diagnostics" && (
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="text-zinc-400">
                      Estado dos componentes no Windows
                    </span>
                    <button
                      type="button"
                      onClick={() => void onRefreshDiagnostics()}
                      className="inline-flex items-center gap-1.5 rounded-lg border border-purple-500/25 bg-purple-500/10 px-2.5 py-1 text-[11px] font-medium text-purple-200 hover:bg-purple-500/20"
                    >
                      <RefreshCw className="h-3 w-3" />
                      Reverificar
                    </button>
                  </div>

                  <div className="space-y-2 rounded-xl border border-purple-500/20 bg-[#08060D] p-3.5">
                    <div className="flex items-center justify-between">
                      <span className="flex items-center gap-2 font-semibold text-white">
                        <Shield className="h-4 w-4 text-purple-400" />
                        WireSock CLI
                      </span>
                      <span
                        className={`rounded px-2 py-0.5 text-[10px] font-bold ${
                          wiresock.installed
                            ? "bg-emerald-500/15 text-emerald-300"
                            : "bg-amber-500/15 text-amber-300"
                        }`}
                      >
                        {wiresock.installed ? "INSTALADO" : "AUSENTE"}
                      </span>
                    </div>
                    <p className="break-all text-[11px] text-zinc-400">
                      {wiresock.binaryPath ||
                        "wiresock-client.exe não encontrado"}
                    </p>
                    {wiresock.version && (
                      <p className="text-[11px] text-purple-300">
                        Versão: {wiresock.version}
                      </p>
                    )}
                    {!wiresock.installed && (
                      <button
                        type="button"
                        disabled={installingWireSock}
                        onClick={() => void onInstallWireSock()}
                        className="mt-1 inline-flex items-center gap-1.5 rounded-lg bg-purple-600 px-3 py-1.5 text-[11px] font-semibold text-white hover:bg-purple-500 disabled:opacity-50"
                      >
                        <Download className="h-3.5 w-3.5" />
                        {installingWireSock
                          ? "Instalando via winget..."
                          : "Instalar WireSock via winget"}
                      </button>
                    )}
                  </div>

                  <div className="space-y-1.5 rounded-xl border border-purple-500/20 bg-[#08060D] p-3.5">
                    <div className="flex items-center justify-between">
                      <span className="flex items-center gap-2 font-semibold text-white">
                        <Activity className="h-4 w-4 text-purple-400" />
                        Discord Detectado
                      </span>
                      <span className="text-[11px] text-zinc-400">
                        Admin: {wiresock.isAdmin ? "Sim" : "Via UAC"}
                      </span>
                    </div>
                    <p className="text-[11px] text-zinc-400">
                      Em execução agora:{" "}
                      <span className="text-zinc-200">
                        {discord.runningProcesses.length > 0
                          ? discord.runningProcesses.join(", ")
                          : "Nenhum aberto no momento"}
                      </span>
                    </p>
                    <p className="text-[11px] text-zinc-400">
                      Instalações encontradas:{" "}
                      <span className="text-zinc-200">
                        {discord.installedVariants.length > 0
                          ? discord.installedVariants.join(", ")
                          : "Nenhuma em AppData\\Local"}
                      </span>
                    </p>
                  </div>
                </div>
              )}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
