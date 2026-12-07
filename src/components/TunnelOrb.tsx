import { motion } from "framer-motion";
import { Download, Loader2, Play, RotateCcw, ShieldAlert, Square } from "lucide-react";
import type { TunnelStatus, WireSockStatus } from "../types";
import { SpotlightCard } from "./reactbits/SpotlightCard";

interface TunnelOrbProps {
  status: TunnelStatus;
  ready: boolean;
  readySubtitle: string;
  wiresock: WireSockStatus;
  installingWireSock: boolean;
  restoringInternet: boolean;
  allowedAppsCount: number;
  onToggleTunnel: () => void;
  onRestoreInternet: () => void;
  onInstallWireSock: () => void;
}

export function TunnelOrb({
  status,
  ready,
  readySubtitle,
  wiresock,
  installingWireSock,
  restoringInternet,
  allowedAppsCount,
  onToggleTunnel,
  onRestoreInternet,
  onInstallWireSock,
}: TunnelOrbProps) {
  const isSwitching = status.state === "switching";
  const isStopping = status.state === "stopping";
  const isActive = status.state === "active" || isSwitching;
  const isBusy =
    status.state === "connecting" || status.state === "probing" || isStopping;

  const orbTitle = (() => {
    if (status.state === "active") return "Bypass Ativo";
    if (isSwitching) return "Trocando rota";
    if (isStopping) return "Parando bypass";
    if (status.state === "probing") return "Buscando melhor rota";
    if (status.state === "connecting") return "Conectando WireSock";
    if (installingWireSock) return "Instalando WireSock";
    if (!wiresock.installed) return "Instale o WireSock";
    if (!ready) return "Selecione uma rota";
    return "Iniciar Bypass";
  })();

  const orbSub = (() => {
    if (status.state === "active") return "Clique para parar";
    if (isSwitching) return "clique para parar";
    if (isStopping) return "encerrando túnel...";
    if (status.state === "probing") return `${status.tested}/${status.total} servidores`;
    if (status.state === "connecting") return "Aplicando túnel...";
    if (installingWireSock) return "automaticamente...";
    if (!wiresock.installed) return "para continuar";
    if (!ready) return "ou conecte sua conta";
    return "Discord GoLive";
  })();

  const statusBadge = (() => {
    if (status.state === "active") {
      const cleanRoute = status.label.replace(/\s*\([A-Z]{2}\)$/, "");
      return {
        badge: "CONECTADO",
        badgeClass:
          "border-emerald-500/30 bg-emerald-500/15 text-emerald-300",
        dotClass: "bg-emerald-400 shadow-[0_0_8px_#34d399]",
        title: `Conectado em ${cleanRoute}`,
      };
    }
    if (isSwitching) {
      const cleanRoute = status.label.replace(/\.\.\.$/, "");
      return {
        badge: "TROCANDO ROTA",
        badgeClass: "border-amber-500/30 bg-amber-500/15 text-amber-200",
        dotClass: "bg-amber-400 animate-pulse shadow-[0_0_8px_#fbbf24]",
        title: `${cleanRoute} — o Discord continua aberto`,
      };
    }
    if (isStopping) {
      return {
        badge: "PARANDO",
        badgeClass: "border-purple-400/35 bg-purple-500/15 text-purple-200",
        dotClass: "bg-purple-400 animate-pulse shadow-[0_0_8px_#c084fc]",
        title: status.label,
      };
    }
    if (status.state === "error") {
      return {
        badge: "FALHA NA CONEXÃO",
        badgeClass: "border-rose-500/30 bg-rose-500/15 text-rose-300",
        dotClass: "bg-rose-400",
        title: status.message,
      };
    }
    if (installingWireSock) {
      return {
        badge: "INSTALANDO",
        badgeClass: "border-purple-400/35 bg-purple-500/15 text-purple-200",
        dotClass: "bg-purple-400 animate-pulse shadow-[0_0_8px_#c084fc]",
        title: "Instalando WireSock VPN CLI automaticamente via winget...",
      };
    }
    if (!wiresock.installed) {
      return {
        badge: "WIRESOCK AUSENTE",
        badgeClass: "border-amber-500/30 bg-amber-500/15 text-amber-300",
        dotClass: "bg-amber-400",
        title: "Instale o WireSock VPN CLI para isolar o Discord",
      };
    }
    if (!ready) {
      return {
        badge: "CONFIGURAÇÃO NECESSÁRIA",
        badgeClass: "border-purple-400/30 bg-purple-500/15 text-purple-200",
        dotClass: "bg-purple-400",
        title: "Conecte sua conta ProtonVPN ou carregue um .conf",
      };
    }
    return {
      badge: `PRONTO • ${allowedAppsCount} PROCESSOS`,
      badgeClass: "border-violet-400/30 bg-violet-500/15 text-violet-200",
      dotClass: "bg-violet-400 shadow-[0_0_8px_#a78bfa]",
      title: readySubtitle,
    };
  })();

  return (
    <div className="flex flex-col items-center justify-between gap-4 py-1">
      <div className="flex flex-col items-center gap-4">
        <div className="relative flex h-56 w-56 items-center justify-center">
          {/* Outer breathing neon purple halo */}
          <motion.div
            animate={{
              scale: isActive || installingWireSock ? [1, 1.07, 1] : [1, 1.03, 1],
              opacity: isActive || installingWireSock ? [0.55, 0.85, 0.55] : [0.32, 0.5, 0.32],
            }}
            transition={{
              duration: isActive ? 2.2 : 3.6,
              repeat: Infinity,
              ease: "easeInOut",
            }}
            className={`absolute inset-3 rounded-full blur-2xl ${
              isActive
                ? "bg-gradient-to-tr from-purple-600/60 via-fuchsia-500/45 to-emerald-400/35"
                : "bg-gradient-to-tr from-purple-600/45 via-fuchsia-600/35 to-violet-700/30"
            }`}
          />

          {/* Luminous double orbital ring */}
          <motion.svg
            viewBox="0 0 220 220"
            className="absolute inset-0 h-full w-full drop-shadow-[0_0_16px_rgba(168,85,247,0.7)]"
            animate={{ rotate: 360 }}
            transition={{
              duration: isBusy || installingWireSock ? 3.2 : isActive ? 7 : 15,
              repeat: Infinity,
              ease: "linear",
            }}
          >
            <defs>
              <linearGradient id="orbRingGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stopColor="#E879F9" />
                <stop offset="50%" stopColor="#9333EA" />
                <stop offset="100%" stopColor="#581C87" stopOpacity="0.1" />
              </linearGradient>
            </defs>
            <circle
              cx="110"
              cy="110"
              r="102"
              fill="none"
              stroke="rgba(168, 85, 247, 0.16)"
              strokeWidth="1.5"
            />
            <circle
              cx="110"
              cy="110"
              r="98"
              fill="none"
              stroke="url(#orbRingGrad)"
              strokeWidth="3.5"
              strokeLinecap="round"
              strokeDasharray="240 400"
            />
          </motion.svg>

          {/* Main interactive circular button */}
          <motion.button
            type="button"
            disabled={isBusy || (!isActive && (!ready || !wiresock.installed))}
            onClick={onToggleTunnel}
            whileHover={
              !isBusy && (isActive || (ready && wiresock.installed))
                ? { scale: 1.03 }
                : undefined
            }
            whileTap={
              !isBusy && (isActive || (ready && wiresock.installed))
                ? { scale: 0.97 }
                : undefined
            }
            className={`relative z-10 flex h-44 w-44 flex-col items-center justify-center gap-2 rounded-full border text-center transition-all duration-300 ${
              isActive
                ? "cursor-pointer border-purple-400/70 bg-gradient-to-b from-[#23103D] to-[#0D061A] shadow-[inset_0_0_32px_rgba(168,85,247,0.3)]"
                : ready && wiresock.installed
                  ? "cursor-pointer border-purple-400/50 bg-gradient-to-b from-[#1A0D2E] to-[#090512] shadow-[inset_0_0_26px_rgba(147,51,234,0.22)] hover:border-purple-300/80"
                  : "cursor-not-allowed border-purple-500/35 bg-gradient-to-b from-[#160B28] to-[#080510] shadow-[inset_0_0_24px_rgba(124,58,237,0.18)]"
            }`}
          >
            {isBusy || isSwitching ? (
              <Loader2 className="h-7 w-7 animate-spin text-purple-300" />
            ) : isActive ? (
              <Square className="h-6 w-6 fill-purple-300 text-purple-300" />
            ) : (
              <Play className="ml-0.5 h-7 w-7 fill-purple-300 text-purple-300 drop-shadow-[0_0_12px_rgba(192,132,252,0.85)]" />
            )}
            <div className="px-3 leading-tight">
              <p className="text-[13px] font-bold text-white">{orbTitle}</p>
              <p className="mt-0.5 text-[11px] font-medium text-zinc-400">
                {orbSub}
              </p>
            </div>
          </motion.button>
        </div>

        {/* Status simples fora do card: o card fica com os detalhes técnicos */}
        {isActive && (
          <motion.div
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            className={`flex items-center gap-2 rounded-full border px-3.5 py-1 text-[11px] font-semibold ${
              isSwitching
                ? "border-amber-500/30 bg-amber-500/10 text-amber-200"
                : "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
            }`}
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                isSwitching
                  ? "animate-pulse bg-amber-400"
                  : "bg-emerald-400 shadow-[0_0_6px_#34d399]"
              }`}
            />
            {isSwitching ? "Trocando rota..." : "Bypass Conectado"}
          </motion.div>
        )}

        {/* Panic reset button */}
        <motion.button
          type="button"
          onClick={onRestoreInternet}
          disabled={restoringInternet}
          whileHover={{ scale: 1.02 }}
          whileTap={{ scale: 0.98 }}
          className="inline-flex items-center gap-2 rounded-xl border border-purple-500/25 bg-[#100B1B]/90 px-4 py-2 text-xs font-medium text-zinc-200 shadow-[0_0_20px_rgba(139,92,246,0.1)] transition hover:border-purple-400/50 hover:bg-purple-500/15 hover:text-white disabled:opacity-50"
        >
          {restoringInternet ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin text-purple-400" />
          ) : (
            <RotateCcw className="h-3.5 w-3.5 text-purple-400" />
          )}
          Restaurar internet
        </motion.button>
      </div>

      {/* Bottom status / WireSock progress card */}
      <SpotlightCard className="w-full p-4">
        <div className="flex items-start gap-2.5">
          <span
            className={`mt-1.5 h-2 w-2 shrink-0 rounded-full ${statusBadge.dotClass}`}
          />
          <div className="min-w-0 flex-1 space-y-2.5">
            <p className="text-xs font-medium leading-snug text-zinc-200">
              {statusBadge.title}
            </p>

            {installingWireSock ? (
              <div className="relative h-7 w-full overflow-hidden rounded-full border border-purple-500/25 bg-[#07050C]">
                <motion.div
                  initial={{ width: "22%" }}
                  animate={{ width: ["25%", "78%", "52%", "88%"] }}
                  transition={{ duration: 3.4, repeat: Infinity, ease: "easeInOut" }}
                  className="flex h-full items-center gap-2 rounded-full bg-gradient-to-r from-[#581C87] via-[#7E22CE] to-[#9333EA] px-3 shadow-[0_0_16px_rgba(147,51,234,0.6)]"
                >
                  <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-white" />
                  <span className="truncate text-[11px] font-semibold text-white">
                    Instalando...
                  </span>
                </motion.div>
              </div>
            ) : (
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span
                  className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[10px] font-bold tracking-wider ${statusBadge.badgeClass}`}
                >
                  {statusBadge.badge}
                </span>

                {!wiresock.installed && (
                  <button
                    type="button"
                    onClick={onInstallWireSock}
                    disabled={installingWireSock}
                    className="inline-flex items-center gap-1.5 rounded-lg bg-gradient-to-r from-purple-600 to-violet-600 px-3 py-1 text-[11px] font-semibold text-white shadow-[0_0_16px_rgba(147,51,234,0.4)] transition hover:brightness-110 disabled:opacity-50"
                  >
                    <Download className="h-3 w-3" />
                    Instalar WireSock
                  </button>
                )}

                {wiresock.installed && !wiresock.isAdmin && !isActive && !isStopping && (
                  <span className="inline-flex items-center gap-1 text-[10px] text-zinc-400">
                    <ShieldAlert className="h-3 w-3 text-purple-400" />
                    UAC ao iniciar
                  </span>
                )}

                {isActive && (
                  <span className="text-[10px] font-medium text-zinc-400">
                    {status.state === "active" && status.latencyMs
                      ? `${status.latencyMs}ms • Apenas Discord`
                      : "Apenas Discord"}
                  </span>
                )}
              </div>
            )}
          </div>
        </div>
      </SpotlightCard>
    </div>
  );
}
