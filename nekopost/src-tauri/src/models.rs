use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskCategory {
    #[serde(alias = "compile_code")]
    Build,
    Test,
    #[serde(alias = "extract_file")]
    Deps,
    #[serde(alias = "install_app")]
    Index,
    #[serde(alias = "download_game", alias = "export_video", alias = "backup_photo")]
    Run,
}

impl TaskCategory {
    pub fn as_key(&self) -> &'static str {
        match self {
            TaskCategory::Build => "build",
            TaskCategory::Test => "test",
            TaskCategory::Deps => "deps",
            TaskCategory::Index => "index",
            TaskCategory::Run => "run",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Running,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: String,
    pub category: TaskCategory,
    pub source_app: String,
    #[serde(default)]
    pub project: Option<String>,
    pub title: String,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    pub status: TaskStatus,
    pub progress: Option<f32>,
    #[serde(default)]
    pub estimated_secs: Option<u64>,
    pub started_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub is_demo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub id: String,
    pub category: TaskCategory,
    pub source_app: String,
    #[serde(default)]
    pub project: Option<String>,
    pub title: String,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    pub status: TaskStatus,
    pub progress: Option<f32>,
    #[serde(default)]
    pub started_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeartbeatInput {
    pub source_app: String,
    #[serde(default)]
    pub project: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedIde {
    pub name: String,
    pub projects: Vec<String>,
    pub last_seen: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompletionAction {
    None,
    NotifyOnly,
    Webhook,
    SleepAfterCountdown,
}

impl Default for CompletionAction {
    fn default() -> Self {
        CompletionAction::NotifyOnly
    }
}

fn default_true() -> bool {
    true
}

fn default_auto_dismiss_secs() -> u64 {
    0
}

fn default_min_duration_secs() -> u64 {
    5
}

fn default_update_url() -> String {
    "https://api.github.com/repos/sunshineBoy-code/nekopost/releases/latest".to_string()
}

fn default_mini_opacity() -> u8 {
    100
}

fn default_time_theme() -> String {
    "auto_done".to_string()
}

fn default_weather() -> String {
    "none".to_string()
}

fn default_pomodoro_mins() -> u32 {
    25
}

fn default_sound_volume() -> u8 {
    80
}

fn default_sound_style() -> String {
    "8bit".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub enabled_categories: HashMap<String, bool>,
    pub enabled_ides: HashMap<String, bool>,
    pub demo_mode: bool,
    pub demo_all_done: bool,
    #[serde(default = "default_true")]
    pub sound_enabled: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub completion_action: CompletionAction,
    #[serde(default)]
    pub webhook_url: String,
    #[serde(default = "default_auto_dismiss_secs")]
    pub auto_dismiss_secs: u64,
    #[serde(default = "default_min_duration_secs")]
    pub min_duration_secs: u64,
    #[serde(default = "default_true")]
    pub auto_check_update: bool,
    #[serde(default = "default_update_url")]
    pub update_url: String,
    #[serde(default)]
    pub mini_x: Option<i32>,
    #[serde(default)]
    pub mini_y: Option<i32>,
    #[serde(default)]
    pub category_runners: HashMap<String, String>,
    #[serde(default)]
    pub github_repo: String,
    #[serde(default)]
    pub github_token: String,
    #[serde(default = "default_mini_opacity")]
    pub mini_opacity: u8,
    #[serde(default)]
    pub mini_auto_hide: bool,
    #[serde(default = "default_time_theme")]
    pub time_theme: String,
    #[serde(default = "default_weather")]
    pub weather: String,
    #[serde(default = "default_pomodoro_mins")]
    pub pomodoro_mins: u32,
    #[serde(default = "default_sound_volume")]
    pub sound_volume: u8,
    #[serde(default = "default_sound_style")]
    pub sound_style: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut enabled_categories = HashMap::new();
        for key in ["build", "test", "deps", "index", "run"] {
            enabled_categories.insert(key.to_string(), true);
        }

        let mut enabled_ides = HashMap::new();
        enabled_ides.insert("VS Code".to_string(), true);

        Self {
            enabled_categories,
            enabled_ides,
            demo_mode: false,
            demo_all_done: false,
            sound_enabled: true,
            auto_start: false,
            completion_action: CompletionAction::NotifyOnly,
            webhook_url: String::new(),
            auto_dismiss_secs: default_auto_dismiss_secs(),
            min_duration_secs: default_min_duration_secs(),
            auto_check_update: true,
            update_url: default_update_url(),
            mini_x: None,
            mini_y: None,
            category_runners: HashMap::new(),
            github_repo: String::new(),
            github_token: String::new(),
            mini_opacity: default_mini_opacity(),
            mini_auto_hide: false,
            time_theme: default_time_theme(),
            weather: default_weather(),
            pomodoro_mins: default_pomodoro_mins(),
            sound_volume: default_sound_volume(),
            sound_style: default_sound_style(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskHistoryEntry {
    pub title: String,
    pub source_app: String,
    #[serde(default)]
    pub project: Option<String>,
    pub category: TaskCategory,
    pub status: TaskStatus,
    pub duration_secs: u64,
    pub finished_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TodayReport {
    pub completed: u32,
    pub failed: u32,
    pub total_duration_secs: u64,
    pub history: Vec<TaskHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DailySummary {
    pub date: String,
    pub completed: u32,
    pub failed: u32,
    pub total_duration_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyReport {
    pub days: Vec<DailySummary>,
    pub total_completed: u32,
    pub total_failed: u32,
    pub total_duration_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu_percent: u32,
    pub mem_percent: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub tasks: Vec<TaskItem>,
    pub settings: AppSettings,
    pub stats: SystemStats,
    pub completed_today: u32,
    pub today_report: TodayReport,
    pub weekly_report: WeeklyReport,
    pub connected_ides: Vec<ConnectedIde>,
    pub api_port: u16,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedData {
    pub settings: AppSettings,
    pub date: String,
    pub completed_today: u32,
    #[serde(default)]
    pub failed_today: u32,
    #[serde(default)]
    pub total_duration_secs: u64,
    #[serde(default)]
    pub history_today: Vec<TaskHistoryEntry>,
    #[serde(default)]
    pub daily_summaries: Vec<DailySummary>,
    #[serde(default)]
    pub task_avg_durations: HashMap<String, (u64, u32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskCompletedEvent {
    pub task_id: String,
    pub title: String,
    pub source_app: String,
    pub all_done: bool,
    pub failed: bool,
    pub action: CompletionAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_name: String,
    pub changelog: String,
    pub download_url: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressEvent {
    pub percent: Option<u32>,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub message: String,
}
