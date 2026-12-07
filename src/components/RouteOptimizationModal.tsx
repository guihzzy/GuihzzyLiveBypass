import { motion, AnimatePresence } from "framer-motion";
import type { ProtonServerCandidate } from "../types";
import { CountryFlag, getPingColor } from "./CountryFlag";

interface RouteOptimizationModalProps {
  open: boolean;
  tested: number;
  total: number;
  servers: ProtonServerCandidate[];
  onCancel: () => void;
}

export function RouteOptimizationModal({
  open,
  tested,
  total,
  servers,
  onCancel,
}: RouteOptimizationModalProps) {
  const safeTotal = Math.max(1, total);
  const pct = Math.min(100, Math.round((tested / safeTotal) * 100));
  const remaining = Math.max(0, total - tested);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          key="route-opt-backdrop"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm"
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.96, y: 10 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96, y: 10 }}
            transition={{ duration: 0.16 }}
            className="relative w-full max-w-lg overflow-hidden rounded-2xl border border-purple-500/30 bg-[#0A0712] shadow-[0_0_55px_rgba(147,51,234,0.28)]"
          >
            {/* Top accent progress line */}
            <div className="h-[3px] w-full bg-purple-950/60">
              <div
                className="h-full bg-gradient-to-r from-purple-500 via-fuchsia-500 to-violet-400 transition-all duration-200 shadow-[0_0_12px_#a855f7]"
                style={{ width: `${pct}%` }}
              />
            </div>

            <div className="space-y-4 p-5">
              {/* Header */}
              <div className="flex items-start justify-between gap-4 border-b border-purple-500/15 pb-3.5">
                <div>
                  <p className="text-[10px] font-bold uppercase tracking-[0.18em] text-purple-400">
                    Otimização em andamento
                  </p>
                  <h3 className="mt-1 text-base font-bold text-white">
                    Validando as rotas com menor ping
                  </h3>
                </div>
                <button
                  type="button"
                  onClick={onCancel}
                  className="shrink-0 rounded-lg px-2.5 py-1 text-xs font-medium text-zinc-400 transition hover:bg-purple-500/10 hover:text-white"
                >
                  Cancelar teste
                </button>
              </div>

              {/* Progress bar + counter */}
              <div className="flex items-center gap-3">
                <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-purple-950/60">
                  <div
                    className="h-full rounded-full bg-gradient-to-r from-purple-500 to-fuchsia-500 transition-all duration-200"
                    style={{ width: `${pct}%` }}
                  />
                </div>
                <span className="shrink-0 font-mono text-[11px] text-zinc-400">
                  {tested} de {total} túneis verificados · faltam {remaining}
                </span>
              </div>

              {/* Live server results list */}
              <div className="max-h-64 space-y-2 overflow-y-auto pr-1">
                {servers.length === 0 ? (
                  <div className="rounded-xl border border-purple-500/15 bg-[#07050C] p-4 text-center text-xs text-zinc-400">
                    Consultando servidores Proton VPN e iniciando testes em paralelo...
                  </div>
                ) : (
                  servers.map((srv) => {
                    const hasPing = srv.latencyMs !== null;
                    const pingColor = getPingColor(srv.latencyMs);
                    return (
                      <motion.div
                        key={srv.id}
                        initial={{ opacity: 0, y: 6 }}
                        animate={{ opacity: 1, y: 0 }}
                        className="flex items-center justify-between gap-3 rounded-xl border border-purple-500/20 bg-[#0D0916] px-3.5 py-2.5"
                      >
                        <div className="flex min-w-0 items-center gap-3">
                          <CountryFlag
                            country={srv.exitCountry}
                            className="h-5 w-7"
                          />
                          <div className="min-w-0">
                            <p className="truncate text-xs font-bold text-white">
                              {srv.name}
                            </p>
                            <p className="truncate text-[11px] text-zinc-400">
                              {hasPing ? (
                                <>
                                  <span className={`font-semibold ${pingColor.text}`}>
                                    {srv.latencyMs} ms
                                  </span>
                                  <span>
                                    {" "}
                                    · {srv.city || srv.exitCountry} · carga{" "}
                                    {srv.load}%
                                  </span>
                                </>
                              ) : (
                                `Carga ${srv.load}% · verificada via Proton`
                              )}
                            </p>
                          </div>
                        </div>

                        <span
                          className={`shrink-0 text-[11px] font-semibold ${
                            hasPing ? pingColor.text : "text-zinc-500"
                          }`}
                        >
                          {hasPing ? `${srv.latencyMs} ms` : "Sem ping"}
                        </span>
                      </motion.div>
                    );
                  })
                )}
              </div>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
