export type RouteMode = "protonAuto" | "protonManual" | "confFile";

export type TunnelStatus =
  | { state: "idle" }
  | { state: "probing"; tested: number; total: number }
  | { state: "connecting"; label: string }
  | { state: "switching"; label: string }
  | { state: "stopping"; label: string }
  | {
      state: "active";
      label: string;
      endpoint: string;
      latencyMs: number | null;
      mode: RouteMode;
      startedAt: string;
    }
  | { state: "error"; message: string };

export interface ProtonSessionInfo {
  authenticated: boolean;
  username: string;
  tier: number;
  planName: string;
}

export interface HumanVerificationChallenge {
  username: string;
  verificationUrl: string;
  challengeToken: string;
  methods: string[];
}

export type ProtonLoginOutcome =
  | { authenticated: { session: ProtonSessionInfo } }
  | { requiresTwoFactor: { username: string } }
  | { requiresHumanVerification: HumanVerificationChallenge };

export interface ProtonServerCandidate {
  id: string;
  name: string;
  entryCountry: string;
  exitCountry: string;
  city: string | null;
  tier: number;
  load: number;
  score: number;
  entryIp: string;
  exitIp: string;
  x25519PublicKey: string;
  latencyMs: number | null;
  rankScore: number;
  features: number;
}

export interface RouteOptimizationResult {
  bestServer: ProtonServerCandidate;
  candidates: ProtonServerCandidate[];
  probedCount: number;
  totalAvailable: number;
  durationMs: number;
}

export interface WireSockStatus {
  installed: boolean;
  binaryPath: string | null;
  version: string | null;
  isAdmin: boolean;
  running: boolean;
}

export interface DiscordDetection {
  runningProcesses: string[];
  installedVariants: string[];
}

export interface ConfInspection {
  fileName: string;
  filePath: string;
  endpoint: string;
  address: string;
  dns: string | null;
  hasAllowedApps: boolean;
  effectiveAllowedApps: string[];
}

export interface AppSettings {
  allowedApps: string[];
  customWiresockPath: string | null;
  networkLock: boolean;
  persistentKeepalive: number;
  dnsOverride: string | null;
  preferredMode: RouteMode;
  selectedServerId: string | null;
  savedConfPath: string | null;
  startWithWindows: boolean;
  compactWindow: boolean;
  backgroundAnimations: boolean;
  developerMode: boolean;
  autoRouteSwitch: boolean;
}

export interface LogEntry {
  timestamp: string;
  level: string;
  source: string;
  message: string;
}

export interface BootstrapPayload {
  status: TunnelStatus;
  session: ProtonSessionInfo | null;
  settings: AppSettings;
  wiresock: WireSockStatus;
  discord: DiscordDetection;
  optimization: RouteOptimizationResult | null;
  confInspection: ConfInspection | null;
}

export interface SystemSnapshot {
  wiresock: WireSockStatus;
  discord: DiscordDetection;
  status: TunnelStatus;
}

export type DockTab = "settings" | "guide" | "logs" | "diagnostics" | null;
