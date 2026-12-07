import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { motion, AnimatePresence } from "framer-motion";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { open as openExternal } from "@tauri-apps/plugin-shell";
import {
  ChevronDown,
  ExternalLink,
  Eye,
  EyeOff,
  FileCode2,
  KeyRound,
  Loader2,
  Lock,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Trash2,
  UploadCloud,
  User,
  Zap,
} from "lucide-react";
import type {
  ConfInspection,
  HumanVerificationChallenge,
  ProtonServerCandidate,
  ProtonSessionInfo,
  RouteMode,
  RouteOptimizationResult,
} from "../types";
import { CountryFlag, getPingColor } from "./CountryFlag";
import { SpotlightCard } from "./reactbits/SpotlightCard";

interface RoutePanelProps {
  activeTab: "proton" | "conf";
  routeMode: RouteMode;
  session: ProtonSessionInfo | null;
  requiresTwoFactor: boolean;
  twoFactorUsername: string;
  humanVerification: HumanVerificationChallenge | null;
  optimization: RouteOptimizationResult | null;
  selectedServerId: string | null;
  confInspection: ConfInspection | null;
  loggingIn: boolean;
  probing: boolean;
  probeProgress: { tested: number; total: number } | null;
  onTabChange: (tab: "proton" | "conf") => void;
  onModeChange: (mode: RouteMode, serverId?: string | null) => void;
  onLogin: (
    username: string,
    password: string,
    hvToken?: string,
    hvType?: string
  ) => Promise<void>;
  onCancelHumanVerification: () => void;
  onSubmit2fa: (code: string) => Promise<void>;
  onLogout: () => Promise<void>;
  onRefreshPlan: () => Promise<void>;
  onOptimizeRoutes: () => Promise<void>;
  onInspectConf: (path: string) => Promise<void>;
  onClearConf: () => Promise<void>;
}

export function RoutePanel({
  activeTab,
  routeMode,
  session,
  requiresTwoFactor,
  twoFactorUsername,
  humanVerification,
  optimization,
  selectedServerId,
  confInspection,
  loggingIn,
  probing,
  probeProgress,
  onTabChange,
  onModeChange,
  onLogin,
  onCancelHumanVerification,
  onSubmit2fa,
  onLogout,
  onRefreshPlan,
  onOptimizeRoutes,
  onInspectConf,
  onClearConf,
}: RoutePanelProps) {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [totpCode, setTotpCode] = useState("");
  const [showServerPicker, setShowServerPicker] = useState(false);
  const [refreshingPlan, setRefreshingPlan] = useState(false);

  useEffect(() => {
    if (!humanVerification) return;

    const unlistenNative = listen<string>("proton-captcha-solved", (e) => {
      if (typeof e.payload === "string" && e.payload.length > 0) {
        void onLogin(username, password, e.payload, "captcha");
      }
    });

    const handleMessage = (event: MessageEvent) => {
      if (!event.origin.includes("proton.me")) return;
      const raw = event.data as
        | {
            type?: string;
            token?: string;
            payload?: { token?: string; type?: string };
          }
        | undefined;
      if (!raw) return;

      if (
        (raw.type === "pm_captcha" || raw.type === "proton_captcha") &&
        typeof raw.token === "string" &&
        raw.token.length > 0
      ) {
        void onLogin(username, password, raw.token, "captcha");
        return;
      }

      if (
        raw.type === "HUMAN_VERIFICATION_SUCCESS" &&
        raw.payload?.token
      ) {
        void onLogin(
          username,
          password,
          raw.payload.token,
          raw.payload.type || "captcha"
        );
      }
    };

    window.addEventListener("message", handleMessage);
    return () => {
      window.removeEventListener("message", handleMessage);
      void unlistenNative.then((f) => f());
    };
  }, [humanVerification, onLogin, password, username]);

  const handlePickConf = async () => {
    const selected = await openDialog({
      multiple: false,
      title: "Selecionar arquivo WireGuard (.conf)",
      filters: [{ name: "WireGuard Config", extensions: ["conf"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onInspectConf(selected);
    }
  };

  const activeServer: ProtonServerCandidate | null = (() => {
    if (!optimization) return null;
    if (routeMode === "protonManual" && selectedServerId) {
      return (
        optimization.candidates.find((s) => s.id === selectedServerId) ??
        optimization.bestServer
      );
    }
    return optimization.bestServer;
  })();

  return (
    <SpotlightCard className="flex h-full flex-col p-5">
      <div className="mb-4">
        <div className="flex items-center gap-1.5 text-[10px] font-bold uppercase tracking-[0.18em] text-purple-400">
          <ShieldCheck className="h-3.5 w-3.5 text-purple-400" />
          <span>Conexão Segura</span>
        </div>
        <h2 className="mt-1 text-lg font-bold tracking-tight text-white">
          Escolha como rotear o Discord
        </h2>
      </div>

      {/* Animated Tabs */}
      <div className="relative mb-4 grid grid-cols-2 rounded-xl border border-purple-500/20 bg-[#07050B] p-1">
        {(
          [
            { id: "proton", label: "Proton Otimizado", icon: Zap },
            { id: "conf", label: "Arquivo .conf", icon: FileCode2 },
          ] as const
        ).map((tab) => {
          const Icon = tab.icon;
          const isCurrent = activeTab === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => onTabChange(tab.id)}
              className={`relative z-10 flex items-center justify-center gap-2 rounded-lg py-2 text-xs font-semibold transition-colors ${
                isCurrent ? "text-white" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {isCurrent && (
                <motion.div
                  layoutId="route-tab-indicator"
                  transition={{ type: "spring", stiffness: 380, damping: 32 }}
                  className="absolute inset-0 rounded-lg border border-purple-400/60 bg-gradient-to-r from-purple-700/45 to-violet-700/35 shadow-[0_0_22px_rgba(147,51,234,0.35)]"
                />
              )}
              <Icon className="relative z-10 h-3.5 w-3.5 text-purple-200" />
              <span className="relative z-10">{tab.label}</span>
            </button>
          );
        })}
      </div>

      {/* Tab Content */}
      <div className="flex-1 overflow-y-auto pr-0.5">
        <AnimatePresence mode="wait">
          {activeTab === "proton" ? (
            <motion.div
              key="proton-tab"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.18 }}
              className="space-y-3.5"
            >
              {!session ? (
                humanVerification ? (
                  <div className="space-y-3">
                    <div className="flex items-start gap-2.5 rounded-xl border border-amber-500/30 bg-amber-500/10 p-3 text-xs text-amber-100">
                      <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0 text-amber-300" />
                      <div className="space-y-1">
                        <p className="font-semibold text-white">
                          Verificação humana solicitada pelo Proton (9001)
                        </p>
                        <p className="text-[11px] leading-relaxed text-zinc-300">
                          Clique abaixo para abrir o CAPTCHA oficial do Proton em uma
                          janela segura, ou use um arquivo{" "}
                          <code className="text-purple-300">.conf</code> baixado do
                          site do Proton.
                        </p>
                      </div>
                    </div>

                    <button
                      type="button"
                      onClick={() => {
                        void invoke("open_proton_captcha_window", {
                          url: humanVerification.verificationUrl,
                          challengeToken: humanVerification.challengeToken,
                        });
                      }}
                      className="flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-[#7C3AED] via-[#9333EA] to-[#7E22CE] py-2.5 text-xs font-semibold text-white shadow-[0_0_24px_rgba(147,51,234,0.45)] transition hover:brightness-110"
                    >
                      <ShieldCheck className="h-4 w-4" />
                      Abrir CAPTCHA oficial do Proton
                    </button>

                    <div className="grid grid-cols-2 gap-2">
                      <button
                        type="button"
                        onClick={() => {
                          void openExternal("https://account.protonvpn.com/downloads");
                          onCancelHumanVerification();
                          onTabChange("conf");
                        }}
                        className="flex items-center justify-center gap-1.5 rounded-xl border border-purple-400/45 bg-purple-600/20 px-3 py-2 text-[11px] font-semibold text-purple-100 transition hover:bg-purple-600/35"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                        Baixar .conf no site
                      </button>
                      <button
                        type="button"
                        onClick={onCancelHumanVerification}
                        className="rounded-xl border border-white/10 bg-white/[0.03] px-3 py-2 text-[11px] font-medium text-zinc-300 transition hover:text-white"
                      >
                        Voltar ao login
                      </button>
                    </div>
                  </div>
                ) : requiresTwoFactor ? (
                  <form
                    onSubmit={(e) => {
                      e.preventDefault();
                      void onSubmit2fa(totpCode);
                    }}
                    className="space-y-3"
                  >
                    <div className="rounded-xl border border-purple-500/25 bg-purple-950/25 p-3 text-xs text-purple-100">
                      Autenticação 2FA necessária para{" "}
                      <span className="font-semibold text-white">
                        {twoFactorUsername}
                      </span>
                      .
                    </div>
                    <div>
                      <label className="mb-1.5 block text-xs font-medium text-zinc-300">
                        Código 2FA (6 dígitos)
                      </label>
                      <div className="relative">
                        <KeyRound className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-purple-400" />
                        <input
                          type="text"
                          value={totpCode}
                          onChange={(e) => setTotpCode(e.target.value)}
                          placeholder="000000"
                          maxLength={8}
                          className="w-full rounded-xl border border-purple-500/25 bg-[#08060D] py-2.5 pl-9 pr-3 text-sm text-white placeholder-zinc-600 outline-none transition focus:border-purple-400"
                        />
                      </div>
                    </div>
                    <button
                      type="submit"
                      disabled={loggingIn || !totpCode.trim()}
                      className="flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-[#7C3AED] via-[#9333EA] to-[#7E22CE] py-2.5 text-sm font-semibold text-white shadow-[0_0_28px_rgba(147,51,234,0.48)] transition hover:brightness-110 disabled:opacity-50"
                    >
                      {loggingIn && <Loader2 className="h-4 w-4 animate-spin" />}
                      Verificar 2FA
                    </button>
                  </form>
                ) : (
                  <form
                    onSubmit={(e) => {
                      e.preventDefault();
                      void onLogin(username, password);
                    }}
                    className="space-y-3"
                  >
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-semibold text-white">
                        Rota automática
                      </span>
                      <span className="rounded-md border border-emerald-500/30 bg-emerald-500/15 px-2 py-0.5 text-[10px] font-bold tracking-wider text-emerald-300">
                        RECOMENDADO
                      </span>
                    </div>

                    <div>
                      <label className="mb-1.5 block text-xs font-medium text-zinc-400">
                        Usuário ou e-mail
                      </label>
                      <div className="relative">
                        <User className="absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-zinc-500" />
                        <input
                          type="text"
                          value={username}
                          onChange={(e) => setUsername(e.target.value)}
                          placeholder="voce@email.com"
                          className="w-full rounded-xl border border-purple-500/20 bg-[#08060E] py-2.5 pl-10 pr-3.5 text-sm text-white placeholder-zinc-600 outline-none transition focus:border-purple-400/70"
                        />
                      </div>
                    </div>

                    <div>
                      <label className="mb-1.5 block text-xs font-medium text-zinc-400">
                        Senha
                      </label>
                      <div className="relative">
                        <Lock className="absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-zinc-500" />
                        <input
                          type={showPassword ? "text" : "password"}
                          value={password}
                          onChange={(e) => setPassword(e.target.value)}
                          placeholder="Sua senha"
                          className="w-full rounded-xl border border-purple-500/20 bg-[#08060E] py-2.5 pl-10 pr-10 text-sm text-white placeholder-zinc-600 outline-none transition focus:border-purple-400/70"
                        />
                        <button
                          type="button"
                          onClick={() => setShowPassword((v) => !v)}
                          className="absolute right-3 top-1/2 -translate-y-1/2 text-zinc-500 transition hover:text-purple-300"
                        >
                          {showPassword ? (
                            <EyeOff className="h-4 w-4" />
                          ) : (
                            <Eye className="h-4 w-4" />
                          )}
                        </button>
                      </div>
                    </div>

                    <button
                      type="submit"
                      disabled={loggingIn || !username.trim() || !password}
                      className="flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-[#7C3AED] via-[#9333EA] to-[#7E22CE] py-2.5 text-sm font-semibold text-white shadow-[0_0_28px_rgba(147,51,234,0.48)] transition hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-50"
                    >
                      {loggingIn ? (
                        <Loader2 className="h-4 w-4 animate-spin" />
                      ) : (
                        <Zap className="h-4 w-4" />
                      )}
                      Conectar conta Proton
                    </button>

                    <p className="flex items-center justify-center gap-1.5 pt-0.5 text-[11px] text-zinc-500">
                      <Lock className="h-3 w-3 text-zinc-500" />
                      A conexão é segura e criptografada. A conta grátis já basta.
                    </p>
                  </form>
                )
              ) : (
                <div className="space-y-3.5">
                  {/* Account header matching reference */}
                  <div className="space-y-2.5 rounded-xl border border-purple-500/20 bg-[#08060D] px-3.5 py-3">
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex min-w-0 items-center gap-2.5">
                        <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />
                        <div className="min-w-0">
                          <p className="text-[11px] font-medium text-zinc-400">
                            Conta conectada
                          </p>
                          <p className="truncate text-xs font-semibold text-white blur-[4px] transition-all duration-200 hover:blur-none">
                            {session.username}
                          </p>
                        </div>
                      </div>
                      <button
                        type="button"
                        onClick={() => void onLogout()}
                        className="shrink-0 rounded-lg border border-purple-500/20 bg-[#120D1E] px-3 py-1.5 text-[11px] font-medium text-zinc-200 transition hover:border-rose-500/40 hover:text-rose-200"
                      >
                        Sair
                      </button>
                    </div>

                    <div className="flex items-center justify-between border-t border-purple-500/10 pt-2">
                      <span className="text-xs font-semibold text-emerald-400">
                        Plano: {session.planName}
                      </span>
                      <button
                        type="button"
                        disabled={refreshingPlan}
                        onClick={() => {
                          setRefreshingPlan(true);
                          void onRefreshPlan().finally(() =>
                            setRefreshingPlan(false)
                          );
                        }}
                        className="text-[11px] font-medium text-zinc-300 underline underline-offset-2 transition hover:text-purple-300 disabled:opacity-50"
                      >
                        {refreshingPlan ? "Atualizando..." : "Atualizar plano"}
                      </button>
                    </div>
                  </div>

                  {/* Step 2: Escolha sua rota */}
                  <div className="space-y-2.5">
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-bold text-purple-400">2</span>
                      <span className="text-xs font-semibold text-white">
                        Escolha sua rota
                      </span>
                    </div>

                    <div className="flex items-stretch gap-2">
                      {/* Route selector dropdown trigger */}
                      <button
                        type="button"
                        disabled={!optimization}
                        onClick={() => setShowServerPicker((v) => !v)}
                        className="flex min-w-0 flex-1 items-center justify-between gap-2 rounded-xl border border-purple-500/25 bg-[#08060D] px-3 py-2 text-left transition hover:border-purple-400/50 disabled:cursor-default"
                      >
                        <div className="flex min-w-0 items-center gap-2.5">
                          <CountryFlag
                            country={activeServer?.exitCountry}
                            className="h-5 w-7"
                          />
                          <div className="min-w-0">
                            <p className="truncate text-xs font-bold text-white">
                              {activeServer
                                ? activeServer.name
                                : "Nenhuma rota..."}
                            </p>
                            <p className="truncate text-[10px] text-zinc-400">
                              {activeServer
                                ? `${activeServer.city || activeServer.entryIp} • ${activeServer.load}%`
                                : "Otimize para selecionar"}
                            </p>
                          </div>
                        </div>

                        <div className="flex shrink-0 items-center gap-1.5">
                          <span
                            className={`flex h-6 min-w-[26px] items-center justify-center rounded-full border px-2 text-[10px] font-semibold ${getPingColor(activeServer?.latencyMs).pill}`}
                          >
                            {activeServer?.latencyMs
                              ? `${activeServer.latencyMs}ms`
                              : "—"}
                          </span>
                          <ChevronDown
                            className={`h-3.5 w-3.5 text-zinc-400 transition-transform ${
                              showServerPicker ? "rotate-180" : ""
                            }`}
                          />
                        </div>
                      </button>

                      {/* Otimizar rota button */}
                      <button
                        type="button"
                        onClick={() => void onOptimizeRoutes()}
                        disabled={probing}
                        className="inline-flex shrink-0 items-center gap-1.5 rounded-xl border border-purple-500/30 bg-[#120D1E] px-3.5 py-2 text-xs font-semibold text-white transition hover:border-purple-400/60 hover:bg-purple-600/25 disabled:opacity-50"
                      >
                        <RefreshCw
                          className={`h-3.5 w-3.5 text-purple-300 ${
                            probing ? "animate-spin" : ""
                          }`}
                        />
                        <span>{probing ? "Medindo..." : "Otimizar rota"}</span>
                      </button>
                    </div>
                  </div>

                  {probing && probeProgress && (
                    <div className="space-y-1">
                      <div className="flex justify-between text-[10px] text-purple-300">
                        <span>Testando rotas Proton em paralelo (Rust)</span>
                        <span>
                          {probeProgress.tested}/{probeProgress.total}
                        </span>
                      </div>
                      <div className="h-1.5 overflow-hidden rounded-full bg-purple-950/60">
                        <div
                          className="h-full rounded-full bg-gradient-to-r from-purple-500 to-fuchsia-400 transition-all duration-150"
                          style={{
                            width: `${Math.min(
                              100,
                              (probeProgress.tested / Math.max(1, probeProgress.total)) * 100
                            )}%`,
                          }}
                        />
                      </div>
                    </div>
                  )}

                  {showServerPicker && optimization && (
                    <div className="max-h-36 space-y-1 overflow-y-auto rounded-xl border border-purple-500/20 bg-[#07050B] p-1.5">
                      <button
                        type="button"
                        onClick={() => {
                          onModeChange("protonAuto", null);
                          setShowServerPicker(false);
                        }}
                        className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-[11px] transition ${
                          routeMode !== "protonManual"
                            ? "bg-purple-600/30 text-white"
                            : "text-zinc-300 hover:bg-purple-500/10"
                        }`}
                      >
                        <span className="font-semibold text-purple-200">
                          Automática ({optimization.bestServer.name})
                        </span>
                        <span className="text-emerald-300">Melhor rota</span>
                      </button>

                      {optimization.candidates.slice(0, 24).map((srv) => {
                        const isPicked =
                          routeMode === "protonManual" && selectedServerId === srv.id;
                        const pingColor = getPingColor(srv.latencyMs);
                        return (
                          <button
                            key={srv.id}
                            type="button"
                            onClick={() => {
                              onModeChange("protonManual", srv.id);
                              setShowServerPicker(false);
                            }}
                            className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-[11px] transition ${
                              isPicked
                                ? "bg-purple-600/30 text-white"
                                : "text-zinc-300 hover:bg-purple-500/10"
                            }`}
                          >
                            <span className="flex items-center gap-2 truncate">
                              <CountryFlag
                                country={srv.exitCountry}
                                className="h-3.5 w-5"
                              />
                              <span className="font-medium">{srv.name}</span>
                              <span className="text-zinc-500">
                                {srv.city || srv.exitCountry}
                              </span>
                            </span>
                            <span className="flex shrink-0 items-center gap-1.5">
                              <span className={`font-semibold ${pingColor.text}`}>
                                {srv.latencyMs ? `${srv.latencyMs}ms` : "—"}
                              </span>
                              <span className="text-zinc-500">• {srv.load}%</span>
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  )}

                  {activeServer ? (
                    <div className="rounded-xl border border-emerald-500/35 bg-emerald-500/10 px-3.5 py-2.5 text-xs font-medium leading-relaxed text-emerald-300">
                      Conectado com sucesso! Servidor rápido selecionado.
                    </div>
                  ) : (
                    <div className="rounded-xl border border-purple-500/25 bg-purple-500/10 px-3.5 py-2.5 text-xs leading-relaxed text-purple-200">
                      Conta conectada! Clique em{" "}
                      <strong className="text-white">Otimizar rota</strong> para
                      selecionar o servidor mais rápido.
                    </div>
                  )}
                </div>
              )}
            </motion.div>
          ) : (
            <motion.div
              key="conf-tab"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.18 }}
              className="space-y-3.5"
            >
              <button
                type="button"
                onClick={() => void handlePickConf()}
                className="flex w-full flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-purple-500/35 bg-[#08060D]/80 px-4 py-5 text-center transition hover:border-purple-400/70 hover:bg-purple-950/20"
              >
                <UploadCloud className="h-7 w-7 text-purple-400" />
                <span className="text-xs font-semibold text-white">
                  Selecionar arquivo WireGuard (.conf)
                </span>
                <span className="text-[11px] text-zinc-500">
                  O GuihzzyLiveBypass injeta AllowedApps apenas para o Discord
                </span>
              </button>

              {confInspection && (
                <div className="space-y-2 rounded-xl border border-purple-500/25 bg-[#08060D] p-3">
                  <div className="flex items-center justify-between">
                    <div className="flex min-w-0 items-center gap-2">
                      <ShieldCheck className="h-4 w-4 shrink-0 text-purple-400" />
                      <span className="truncate text-xs font-semibold text-white">
                        {confInspection.fileName}
                      </span>
                    </div>
                    <button
                      type="button"
                      onClick={() => void onClearConf()}
                      className="text-zinc-500 transition hover:text-rose-400"
                      title="Remover arquivo"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                  <div className="grid grid-cols-2 gap-1.5 text-[11px] text-zinc-400">
                    <div>
                      <span className="text-zinc-500">Endpoint:</span>{" "}
                      <span className="text-zinc-200">{confInspection.endpoint}</span>
                    </div>
                    <div>
                      <span className="text-zinc-500">IP Túnel:</span>{" "}
                      <span className="text-zinc-200">{confInspection.address}</span>
                    </div>
                  </div>
                  <p className="text-[10px] text-purple-300">
                    Isolamento ativo:{" "}
                    {confInspection.effectiveAllowedApps.join(", ")}
                  </p>
                </div>
              )}
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </SpotlightCard>
  );
}
