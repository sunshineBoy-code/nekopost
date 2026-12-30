export type TaskCategory = "build" | "test" | "deps" | "index" | "run";

export type TaskStatus = "running" | "done" | "failed";

export interface TaskItem {
  id: string;
  category: TaskCategory;
  sourceApp: string;
  project?: string | null;
  title: string;
  detail?: string | null;
  url?: string | null;
  status: TaskStatus;
  progress: number | null;
  estimatedSecs?: number | null;
  startedAt: number;
  updatedAt: number;
  isDemo?: boolean;
}

export interface ConnectedIde {
  name: string;
  projects: string[];
  lastSeen: number;
}

export type CompletionAction =
  | "none"
  | "notify_only"
  | "webhook"
  | "sleep_after_countdown";

export type SoundStyle = "8bit" | "chime" | "marimba";

export interface PomodoroTickEvent {
  active: boolean;
  text: string;
}

export interface AppSettings {
  enabledCategories: Record<string, boolean>;
  enabledIdes: Record<string, boolean>;
  demoMode: boolean;
  demoAllDone: boolean;
  soundEnabled: boolean;
  soundVolume?: number;
  soundStyle?: SoundStyle;
  autoStart: boolean;
  completionAction: CompletionAction;
  webhookUrl: string;
  autoDismissSecs: number;
  minDurationSecs: number;
  autoCheckUpdate: boolean;
  updateUrl: string;
  categoryRunners?: Record<string, string>;
  githubRepo?: string;
  githubToken?: string;
  miniOpacity?: number;
  miniAutoHide?: boolean;
  timeTheme?: "auto_done" | "real_clock" | "day" | "night";
  weather?: "none" | "rain" | "snow" | "sakura";
  pomodoroMins?: number;
}

export type RunnerKey = "cat" | "bunny" | "bear" | "panda" | "fox";

export const RUNNER_OPTIONS: { key: RunnerKey; label: string }[] = [
  { key: "cat", label: "🐱 小猫" },
  { key: "bunny", label: "🐰 小白兔" },
  { key: "bear", label: "🐻 小熊" },
  { key: "panda", label: "🐼 熊猫" },
  { key: "fox", label: "🦊 小狐狸" },
];

export const DEFAULT_CATEGORY_RUNNER: Record<TaskCategory, RunnerKey> = {
  build: "cat",
  test: "bunny",
  deps: "bear",
  index: "panda",
  run: "fox",
};

export interface UpdateProgressEvent {
  percent: number | null;
  downloadedBytes: number;
  totalBytes: number;
  message: string;
}

export function getMilestoneBadge(completed: number): string | null {
  if (completed >= 25) return "👑 驿站传奇";
  if (completed >= 10) return "🔥 高产码农";
  if (completed >= 3) return "🌱 渐入佳境";
  return null;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseName: string;
  changelog: string;
  downloadUrl?: string | null;
  publishedAt?: string | null;
}

export interface SystemStats {
  cpuPercent: number;
  memPercent: number;
}

export interface TaskHistoryEntry {
  title: string;
  sourceApp: string;
  project?: string | null;
  category: TaskCategory;
  status: TaskStatus;
  durationSecs: number;
  finishedAt: string;
}

export interface TodayReport {
  completed: number;
  failed: number;
  totalDurationSecs: number;
  history: TaskHistoryEntry[];
}

export interface DailySummary {
  date: string;
  completed: number;
  failed: number;
  totalDurationSecs: number;
}

export interface WeeklyReport {
  days: DailySummary[];
  totalCompleted: number;
  totalFailed: number;
  totalDurationSecs: number;
}

export interface AppSnapshot {
  tasks: TaskItem[];
  settings: AppSettings;
  stats: SystemStats;
  completedToday: number;
  todayReport: TodayReport;
  weeklyReport: WeeklyReport;
  connectedIdes: ConnectedIde[];
  apiPort: number;
  version: string;
}

export interface TaskCompletedEvent {
  taskId: string;
  title: string;
  sourceApp: string;
  allDone: boolean;
  failed: boolean;
  action: CompletionAction;
}

export interface CategoryMeta {
  key: TaskCategory;
  label: string;
  runnerName: string;
  destinationName: string;
  color: string;
  colorLight: string;
  softBg: string;
  indeterminateText: string;
}

export const CATEGORIES: CategoryMeta[] = [
  {
    key: "build",
    label: "编译构建",
    runnerName: "小猫",
    destinationName: "科技实验室",
    color: "#3878c4",
    colorLight: "#6ba2e6",
    softBg: "#e8f2fd",
    indeterminateText: "构建中",
  },
  {
    key: "test",
    label: "运行测试",
    runnerName: "小白兔",
    destinationName: "测试影院",
    color: "#8e62c4",
    colorLight: "#b48ee0",
    softBg: "#f4ecfe",
    indeterminateText: "测试中",
  },
  {
    key: "deps",
    label: "依赖同步",
    runnerName: "小熊",
    destinationName: "依赖仓库",
    color: "#a86b3e",
    colorLight: "#cc9162",
    softBg: "#f9efe4",
    indeterminateText: "同步中",
  },
  {
    key: "index",
    label: "索引检查",
    runnerName: "熊猫",
    destinationName: "索引工地",
    color: "#c59310",
    colorLight: "#e5ba45",
    softBg: "#fdf6dc",
    indeterminateText: "索引中",
  },
  {
    key: "run",
    label: "终端长任务",
    runnerName: "小狐狸",
    destinationName: "街机厅",
    color: "#e87e24",
    colorLight: "#f6a64c",
    softBg: "#fff1de",
    indeterminateText: "运行中",
  },
];

export const CATEGORY_MAP: Record<TaskCategory, CategoryMeta> = Object.fromEntries(
  CATEGORIES.map((c) => [c.key, c])
) as Record<TaskCategory, CategoryMeta>;

export function getTaskAccent(
  category: TaskCategory,
  sourceApp?: string
): { color: string; colorLight: string; softBg: string } {
  if (category === "build" && sourceApp === "IntelliJ IDEA") {
    return {
      color: "#d63f6e",
      colorLight: "#ef739a",
      softBg: "#fdebf1",
    };
  }
  const meta = CATEGORY_MAP[category] ?? CATEGORY_MAP.build;
  return {
    color: meta.color,
    colorLight: meta.colorLight,
    softBg: meta.softBg,
  };
}

export function escapeHtml(str: string): string {
  return str
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function formatElapsed(startedAtSec: number, nowSec = Math.floor(Date.now() / 1000)): string {
  const diff = Math.max(0, nowSec - startedAtSec);
  const h = Math.floor(diff / 3600);
  const m = Math.floor((diff % 3600) / 60);
  const s = diff % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}

/** Smooth asymptotic progress (12% -> 86%) for indeterminate running tasks so the runner visibly advances */
export function calcIndeterminatePct(
  startedAtSec: number,
  nowSec = Math.floor(Date.now() / 1000)
): number {
  const elapsed = Math.max(0, nowSec - startedAtSec);
  return Math.min(86, Math.round(12 + 74 * (1 - Math.exp(-elapsed / 28))));
}

/** Smart ETA progress when historical average duration is known, falling back to asymptotic curve */
export function calcSmartProgress(
  startedAtSec: number,
  estimatedSecs?: number | null,
  nowSec = Math.floor(Date.now() / 1000)
): { pct: number; etaText: string | null } {
  if (estimatedSecs && estimatedSecs > 0) {
    const elapsed = Math.max(0, nowSec - startedAtSec);
    const pct = Math.max(5, Math.min(95, Math.round((elapsed / estimatedSecs) * 100)));
    const remaining = Math.max(0, estimatedSecs - elapsed);
    const etaText =
      remaining > 60
        ? `预计 ~${Math.floor(remaining / 60)}m${remaining % 60}s`
        : remaining > 0
        ? `预计 ~${remaining}s`
        : "即将完成";
    return { pct, etaText };
  }
  return { pct: calcIndeterminatePct(startedAtSec, nowSec), etaText: null };
}
