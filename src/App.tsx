import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "framer-motion";
import { AlertCircle, Terminal } from "lucide-react";
import { BottomDock } from "./components/BottomDock";
import { DockModal } from "./components/DockModal";
import { PurpleParticles } from "./components/reactbits/PurpleParticles";
import { RouteOptimizationModal } from "./components/RouteOptimizationModal";
import { RoutePanel } from "./components/RoutePanel";
import { Sidebar, type SidebarSection } from "./components/Sidebar";
import { Titlebar } from "./components/Titlebar";
import { TunnelOrb } from "./components/TunnelOrb";
import type {
  AppSettings,
  BootstrapPayload,
  ConfInspection,
  DiscordDetection,
  DockTab,
  HumanVerificationChallenge,
  LogEntry,
  ProtonLoginOutcome,
  ProtonServerCandidate,
  ProtonSessionInfo,
  RouteMode,
  RouteOptimizationResult,
  SystemSnapshot,
  TunnelStatus,
  WireSockStatus,
} from "./types";

const DEFAULT_SETTINGS: AppSettings = {
  allowedApps: ["Discord", "DiscordPTB", "DiscordCanary", "DiscordDevelopment"],
  customWiresockPath: null,
  networkLock: false,
  persistentKeepalive: 25,
  dnsOverride: null,
  preferredMode: "protonAuto",
  selectedServerId: null,
  savedConfPath: null,
  startWithWindows: false,
  compactWindow: false,
  backgroundAnimations: true,
  developerMode: false,
  autoRouteSwitch: true,
};

export function App() {
  const [status, setStatus] = useState<TunnelStatus>({ state: "idle" });
  const [session, setSession] = useState<ProtonSessionInfo | null>(null);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [wiresock, setWiresock] = useState<WireSockStatus>({
    installed: false,
    binaryPath: null,
    version: null,
    isAdmin: false,
    running: false,
  });
  const [discord, setDiscord] = useState<DiscordDetection>({
    runningProcesses: [],
    installedVariants: [],
  });
  const [optimization, setOptimization] =
    useState<RouteOptimizationResult | null>(null);
  const [confInspection, setConfInspection] = useState<ConfInspection | null>(
    null
  );

  const [activeTab, setActiveTab] = useState<"proton" | "conf">("proton");
  const [routeMode, setRouteMode] = useState<RouteMode>("protonAuto");
  const [selectedServerId, setSelectedServerId] = useState<string | null>(null);

  const [requiresTwoFactor, setRequiresTwoFactor] = useState(false);
  const [twoFactorUser, setTwoFactorUser] = useState("");
  const [humanVerification, setHumanVerification] =
    useState<HumanVerificationChallenge | null>(null);
  const [loggingIn, setLoggingIn] = useState(false);
  const [probing, setProbing] = useState(false);
  const [probeProgress, setProbeProgress] = useState<{
    tested: number;
    total: number;
  } | null>(null);
  const [probedLiveList, setProbedLiveList] = useState<ProtonServerCandidate[]>(
    []
  );
  const [installingWireSock, setInstallingWireSock] = useState(false);
  const [restoringInternet, setRestoringInternet] = useState(false);
  const [activeModal, setActiveModal] = useState<DockTab>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [toast, setToast] = useState<string | null>(null);
  const autoInstallTriedRef = useRef(false);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => {
      setToast((prev) => (prev === msg ? null : prev));
    }, 4200);
  }, []);

  useEffect(() => {
    let mounted = true;

    const init = async () => {
      try {
        const data = await invoke<BootstrapPayload>("get_bootstrap_state");
        if (!mounted) return;
        setStatus(data.status);
        setSession(data.session);
        setSettings(data.settings);
        setWiresock(data.wiresock);
        setDiscord(data.discord);
        setOptimization(data.optimization);
        setConfInspection(data.confInspection);
        setRouteMode(data.settings.preferredMode);
        setSelectedServerId(data.settings.selectedServerId);
        if (data.settings.preferredMode === "confFile") {
          setActiveTab("conf");
        }

        if (!data.wiresock.installed && !autoInstallTriedRef.current) {
          autoInstallTriedRef.current = true;
          setInstallingWireSock(true);
          showToast("WireSock não encontrado — iniciando instalação automática...");
          try {
            const ws = await invoke<WireSockStatus>("install_wiresock");
            if (!mounted) return;
            setWiresock(ws);
            showToast(
              ws.installed
                ? "WireSock instalado automaticamente e pronto!"
                : "Instalação concluída — clique em Reverificar caso necessário."
            );
          } catch (installErr) {
            if (mounted) {
              showToast(
                `Instalação automática do WireSock falhou ou foi cancelada: ${String(installErr)}`
              );
            }
          } finally {
            if (mounted) setInstallingWireSock(false);
          }
        }
      } catch (err) {
        if (mounted) showToast(String(err));
      }
    };

    void init();

    const unlistenStatus = listen<TunnelStatus>("tunnel-status", (e) => {
      setStatus(e.payload);
    });

    const unlistenLogs = listen<LogEntry>("tunnel-log", (e) => {
      setLogs((prev) => [...prev.slice(-249), e.payload]);
    });

    const unlistenProbe = listen<{
      tested: number;
      total: number;
      server?: ProtonServerCandidate | null;
    }>("probe-progress", (e) => {
      setProbeProgress({ tested: e.payload.tested, total: e.payload.total });
      if (e.payload.server) {
        const srv = e.payload.server;
        setProbedLiveList((prev) =>
          [srv, ...prev.filter((p) => p.id !== srv.id)].slice(0, 30)
        );
      }
    });

    const unlistenSettings = listen<AppSettings>("settings-updated", (e) => {
      setSettings(e.payload);
    });

    const interval = setInterval(() => {
      void invoke<SystemSnapshot>("refresh_system_status")
        .then((snap) => {
          setWiresock(snap.wiresock);
          setDiscord(snap.discord);
          setStatus(snap.status);
        })
        .catch(() => {});
    }, 6000);

    return () => {
      mounted = false;
      clearInterval(interval);
      void unlistenStatus.then((f) => f());
      void unlistenLogs.then((f) => f());
      void unlistenProbe.then((f) => f());
      void unlistenSettings.then((f) => f());
    };
  }, [showToast]);

  const handleLogin = useCallback(
    async (
      username: string,
      password: string,
      hvToken?: string,
      hvType?: string
    ) => {
      setLoggingIn(true);
      try {
        const outcome = await invoke<ProtonLoginOutcome>("proton_login", {
          username,
          password,
          hvToken: hvToken ?? null,
          hvType: hvType ?? null,
        });
        if ("requiresHumanVerification" in outcome) {
          setHumanVerification(outcome.requiresHumanVerification);
          setRequiresTwoFactor(false);
        } else if ("requiresTwoFactor" in outcome) {
          setRequiresTwoFactor(true);
          setTwoFactorUser(outcome.requiresTwoFactor.username);
          setHumanVerification(null);
        } else if ("authenticated" in outcome) {
          setSession(outcome.authenticated.session);
          setRequiresTwoFactor(false);
          setHumanVerification(null);
          await handleOptimizeRoutes();
        }
      } catch (err) {
        showToast(String(err));
      } finally {
        setLoggingIn(false);
      }
    },
    [showToast]
  );

  const handleSubmit2fa = async (code: string) => {
    setLoggingIn(true);
    try {
      const sess = await invoke<ProtonSessionInfo>("proton_submit_2fa", {
        code,
      });
      setSession(sess);
      setRequiresTwoFactor(false);
      await handleOptimizeRoutes();
    } catch (err) {
      showToast(String(err));
    } finally {
      setLoggingIn(false);
    }
  };

  const handleLogout = async () => {
    try {
      if (status.state === "active" || status.state === "switching") {
        await invoke("stop_bypass");
      }
      await invoke("proton_logout");
      setSession(null);
      setOptimization(null);
      setSelectedServerId(null);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleRefreshPlan = async () => {
    try {
      const updated = await invoke<ProtonSessionInfo>("refresh_proton_plan");
      setSession(updated);
      showToast(`Plano atualizado: ${updated.planName}`);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleOptimizeRoutes = async () => {
    setProbing(true);
    setProbedLiveList([]);
    setProbeProgress({ tested: 0, total: 64 });
    try {
      const res = await invoke<RouteOptimizationResult>(
        "optimize_proton_routes"
      );
      setOptimization(res);
    } catch (err) {
      const msg = String(err);
      if (!msg.includes("cancelada")) {
        showToast(msg);
      }
    } finally {
      setProbing(false);
      setProbeProgress(null);
    }
  };

  const handleCancelOptimization = async () => {
    await invoke("cancel_route_optimization").catch(() => {});
    setProbing(false);
    setProbeProgress(null);
  };

  const handleInspectConf = async (path: string) => {
    try {
      const info = await invoke<ConfInspection>("inspect_conf_file", { path });
      setConfInspection(info);
      setRouteMode("confFile");
      setActiveTab("conf");
      const nextSettings: AppSettings = {
        ...settings,
        preferredMode: "confFile",
        savedConfPath: path,
      };
      setSettings(nextSettings);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleClearConf = async () => {
    await invoke("clear_conf_file");
    setConfInspection(null);
    setSettings({ ...settings, savedConfPath: null });
  };

  const handleTabChange = (tab: "proton" | "conf") => {
    setActiveTab(tab);
    if (tab === "conf") {
      setRouteMode("confFile");
    } else if (routeMode === "confFile") {
      setRouteMode(selectedServerId ? "protonManual" : "protonAuto");
    }
  };

  const handleModeChange = (mode: RouteMode, serverId?: string | null) => {
    setRouteMode(mode);
    setSelectedServerId(serverId ?? null);
  };

  const handleToggleTunnel = async () => {
    try {
      if (status.state === "stopping") return;
      if (status.state === "active" || status.state === "switching") {
        setStatus({ state: "stopping", label: "Encerrando túnel WireSock..." });
        const next = await invoke<TunnelStatus>("stop_bypass");
        setStatus(next);
        return;
      }

      const modeToRun: RouteMode =
        activeTab === "conf"
          ? "confFile"
          : routeMode === "protonManual" && selectedServerId
            ? "protonManual"
            : "protonAuto";

      const next = await invoke<TunnelStatus>("start_bypass", {
        mode: modeToRun,
        serverId: selectedServerId,
        confPath: confInspection?.filePath ?? null,
      });
      setStatus(next);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleRestoreInternet = async () => {
    setRestoringInternet(true);
    try {
      const actions = await invoke<string[]>("panic_restore_internet");
      showToast(actions[0] ?? "Rede restaurada com sucesso.");
      setStatus({ state: "idle" });
    } catch (err) {
      showToast(String(err));
    } finally {
      setRestoringInternet(false);
    }
  };

  const handleInstallWireSock = async () => {
    setInstallingWireSock(true);
    try {
      const ws = await invoke<WireSockStatus>("install_wiresock");
      setWiresock(ws);
      showToast(
        ws.installed
          ? "WireSock instalado e pronto!"
          : "Instalação finalizada — clique em Reverificar em Diagnóstico."
      );
    } catch (err) {
      showToast(String(err));
    } finally {
      setInstallingWireSock(false);
    }
  };

  const handleSaveSettings = async (next: AppSettings, silent = false) => {
    try {
      const prevCompact = settings.compactWindow;
      const saved = await invoke<AppSettings>("save_app_settings", {
        settings: next,
      });
      setSettings(saved);
      if (saved.preferredMode !== "confFile") {
        setRouteMode(saved.preferredMode);
      }

      if (prevCompact !== saved.compactWindow) {
        const win = getCurrentWindow();
        if (saved.compactWindow) {
          await win.setResizable(true);
          await win.setSize(new LogicalSize(430, 690));
          await win.setResizable(false);
        } else {
          await win.setResizable(true);
          await win.setSize(new LogicalSize(1080, 660));
        }
      }

      const snap = await invoke<SystemSnapshot>("refresh_system_status");
      setWiresock(snap.wiresock);
      setDiscord(snap.discord);
      if (!silent) {
        showToast("Ajustes salvos.");
      }
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleRefreshDiagnostics = async () => {
    const snap = await invoke<SystemSnapshot>("refresh_system_status");
    setWiresock(snap.wiresock);
    setDiscord(snap.discord);
    setStatus(snap.status);
  };

  const isReady =
    activeTab === "conf" ? confInspection !== null : session !== null;

  const readySubtitle = (() => {
    if (activeTab === "conf" && confInspection) {
      return `Pronto via ${confInspection.fileName} (${confInspection.endpoint})`;
    }
    if (optimization) {
      const target =
        routeMode === "protonManual" && selectedServerId
          ? optimization.candidates.find((s) => s.id === selectedServerId) ??
            optimization.bestServer
          : optimization.bestServer;
      return `Melhor rota: ${target.name} (${
        target.latencyMs ? `${target.latencyMs}ms` : "Auto"
      })`;
    }
    return "Proton conectado • Rota automática será medida ao iniciar";
  })();

  const handleSidebarNavigate = (section: SidebarSection) => {
    if (section === "home") {
      setActiveModal(null);
      return;
    }
    if (section === "connections") {
      setActiveModal(null);
      setActiveTab("proton");
      return;
    }
    setActiveModal(section);
  };

  const sidebarActiveSection: SidebarSection = activeModal ?? "home";

  return (
    <div className="relative flex h-screen w-screen overflow-hidden bg-[#050409] text-white select-none">
      <PurpleParticles
        active={status.state === "active" || status.state === "switching"}
        animate={settings.backgroundAnimations}
      />

      {!settings.compactWindow && (
        <Sidebar
          activeSection={sidebarActiveSection}
          status={status}
          wiresock={wiresock}
          installingWireSock={installingWireSock}
          onNavigate={handleSidebarNavigate}
        />
      )}

      <div className="relative z-10 flex min-w-0 flex-1 flex-col overflow-hidden">
        <Titlebar status={status} compact={settings.compactWindow} />

        <main
          className={`relative z-10 mx-auto w-full flex-1 overflow-y-auto px-6 py-3 ${
            settings.compactWindow
              ? "flex max-w-md flex-col gap-4"
              : "grid max-w-4xl grid-cols-1 gap-6 md:grid-cols-12"
          }`}
        >
          <section
            className={`flex flex-col justify-center ${
              settings.compactWindow ? "" : "md:col-span-5"
            }`}
          >
            <TunnelOrb
              status={status}
              ready={isReady}
              readySubtitle={readySubtitle}
              wiresock={wiresock}
              installingWireSock={installingWireSock}
              restoringInternet={restoringInternet}
              allowedAppsCount={settings.allowedApps.length}
              onToggleTunnel={() => void handleToggleTunnel()}
              onRestoreInternet={() => void handleRestoreInternet()}
              onInstallWireSock={() => void handleInstallWireSock()}
            />
          </section>

          <section
            className={`flex flex-col justify-center ${
              settings.compactWindow ? "" : "md:col-span-7"
            }`}
          >
            <RoutePanel
              activeTab={activeTab}
              routeMode={routeMode}
              session={session}
              requiresTwoFactor={requiresTwoFactor}
              twoFactorUsername={twoFactorUser}
              humanVerification={humanVerification}
              optimization={optimization}
              selectedServerId={selectedServerId}
              confInspection={confInspection}
              loggingIn={loggingIn}
              probing={probing}
              probeProgress={probeProgress}
              onTabChange={handleTabChange}
              onModeChange={handleModeChange}
              onLogin={handleLogin}
              onCancelHumanVerification={() => setHumanVerification(null)}
              onSubmit2fa={handleSubmit2fa}
              onLogout={handleLogout}
              onRefreshPlan={handleRefreshPlan}
              onOptimizeRoutes={handleOptimizeRoutes}
              onInspectConf={handleInspectConf}
              onClearConf={handleClearConf}
            />
          </section>
        </main>

        {settings.developerMode && (
          <div className="relative z-20 mx-auto mb-2 w-full max-w-4xl px-6">
            <button
              type="button"
              onClick={() => setActiveModal("logs")}
              className="flex w-full items-center justify-between gap-3 rounded-xl border border-purple-500/25 bg-[#0B0814]/92 px-3.5 py-2 text-left font-mono text-[11px] text-zinc-300 transition hover:border-purple-400/50"
            >
              <span className="flex items-center gap-2 truncate">
                <Terminal className="h-3.5 w-3.5 shrink-0 text-purple-400" />
                <span className="truncate">
                  {logs.length > 0
                    ? `[${logs[logs.length - 1].source}] ${logs[logs.length - 1].message}`
                    : `Dev Mode ativo • WireSock ${
                        wiresock.running ? "em execução" : "em espera"
                      } • ${settings.allowedApps.join(", ")}`}
                </span>
              </span>
              <span className="shrink-0 text-[10px] font-semibold text-purple-300">
                Abrir logs ({logs.length})
              </span>
            </button>
          </div>
        )}

        <BottomDock
          activeModal={activeModal}
          logCount={logs.length}
          onSelect={setActiveModal}
        />
      </div>

      <DockModal
        tab={activeModal}
        settings={settings}
        logs={logs}
        wiresock={wiresock}
        discord={discord}
        installingWireSock={installingWireSock}
        onClose={() => setActiveModal(null)}
        onSaveSettings={handleSaveSettings}
        onClearLogs={() => setLogs([])}
        onRefreshDiagnostics={handleRefreshDiagnostics}
        onInstallWireSock={handleInstallWireSock}
      />

      <RouteOptimizationModal
        open={probing}
        tested={probeProgress?.tested ?? 0}
        total={probeProgress?.total ?? 64}
        servers={probedLiveList}
        onCancel={() => void handleCancelOptimization()}
      />

      {/* Floating toast notification */}
      <AnimatePresence>
        {toast && (
          <motion.div
            initial={{ opacity: 0, y: 16 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 16 }}
            className="fixed bottom-20 left-1/2 z-50 flex -translate-x-1/2 items-center gap-2 rounded-xl border border-purple-400/40 bg-[#140E22]/95 px-4 py-2.5 text-xs font-medium text-purple-100 shadow-[0_8px_30px_rgba(139,92,246,0.3)] backdrop-blur-md"
          >
            <AlertCircle className="h-4 w-4 shrink-0 text-purple-400" />
            <span>{toast}</span>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

export default App;
