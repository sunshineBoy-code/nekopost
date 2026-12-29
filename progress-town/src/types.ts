export type TaskCategory =
  | "download_game"
  | "export_video"
  | "backup_photo"
  | "extract_file"
  | "install_app"
  | "compile_code";

export type TaskStatus = "running" | "done" | "failed";

export interface TaskItem {
  id: string;
  category: TaskCategory;
  sourceApp: string;
  title: string;
  status: TaskStatus;
  progress: number | null;
  updatedAt: number;
  isDemo?: boolean;
}

export type CompletionAction =
  | "none"
  | "notify_only"
  | "webhook"
  | "sleep_after_countdown";

export interface AppSettings {
  enabledCategories: Record<string, boolean>;
  enabledIdes: Record<string, boolean>;
  demoMode: boolean;
  demoAllDone: boolean;
  soundEnabled: boolean;
  autoStart: boolean;
  completionAction: CompletionAction;
  webhookUrl: string;
}

export interface SystemStats {
  cpuPercent: number;
  memPercent: number;
}

export interface AppSnapshot {
  tasks: TaskItem[];
  settings: AppSettings;
  stats: SystemStats;
  completedToday: number;
  apiPort: number;
  version: string;
}

export interface TaskCompletedEvent {
  taskId: string;
  title: string;
  sourceApp: string;
  allDone: boolean;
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
    key: "download_game",
    label: "下载游戏",
    runnerName: "小狐狸",
    destinationName: "街机厅",
    color: "#e87e24",
    colorLight: "#f6a64c",
    softBg: "#fff1de",
    indeterminateText: "下载中",
  },
  {
    key: "export_video",
    label: "导出视频",
    runnerName: "小白兔",
    destinationName: "电影院",
    color: "#8e62c4",
    colorLight: "#b48ee0",
    softBg: "#f4ecfe",
    indeterminateText: "导出中",
  },
  {
    key: "backup_photo",
    label: "备份照片",
    runnerName: "小黄鸭",
    destinationName: "照片花园",
    color: "#1b8e85",
    colorLight: "#44b3a9",
    softBg: "#e4f6f3",
    indeterminateText: "传输中",
  },
  {
    key: "extract_file",
    label: "解压文件",
    runnerName: "小熊",
    destinationName: "仓库",
    color: "#a86b3e",
    colorLight: "#cc9162",
    softBg: "#f9efe4",
    indeterminateText: "解压中",
  },
  {
    key: "install_app",
    label: "安装软件",
    runnerName: "熊猫",
    destinationName: "建筑工地",
    color: "#c59310",
    colorLight: "#e5ba45",
    softBg: "#fdf6dc",
    indeterminateText: "安装中",
  },
  {
    key: "compile_code",
    label: "编译代码",
    runnerName: "小猫",
    destinationName: "科技实验室",
    color: "#3878c4",
    colorLight: "#6ba2e6",
    softBg: "#e8f2fd",
    indeterminateText: "构建中",
  },
];

export const CATEGORY_MAP: Record<TaskCategory, CategoryMeta> = Object.fromEntries(
  CATEGORIES.map((c) => [c.key, c])
) as Record<TaskCategory, CategoryMeta>;
