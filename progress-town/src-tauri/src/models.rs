use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskCategory {
    DownloadGame,
    ExportVideo,
    BackupPhoto,
    ExtractFile,
    InstallApp,
    CompileCode,
}

impl TaskCategory {
    pub fn as_key(&self) -> &'static str {
        match self {
            TaskCategory::DownloadGame => "download_game",
            TaskCategory::ExportVideo => "export_video",
            TaskCategory::BackupPhoto => "backup_photo",
            TaskCategory::ExtractFile => "extract_file",
            TaskCategory::InstallApp => "install_app",
            TaskCategory::CompileCode => "compile_code",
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
    pub title: String,
    pub status: TaskStatus,
    pub progress: Option<f32>,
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
    pub title: String,
    pub status: TaskStatus,
    pub progress: Option<f32>,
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
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut enabled_categories = HashMap::new();
        for key in [
            "download_game",
            "export_video",
            "backup_photo",
            "extract_file",
            "install_app",
            "compile_code",
        ] {
            enabled_categories.insert(key.to_string(), true);
        }

        let mut enabled_ides = HashMap::new();
        enabled_ides.insert("VS Code".to_string(), true);
        enabled_ides.insert("IntelliJ IDEA".to_string(), true);

        Self {
            enabled_categories,
            enabled_ides,
            demo_mode: true,
            demo_all_done: false,
            sound_enabled: true,
            auto_start: false,
            completion_action: CompletionAction::NotifyOnly,
            webhook_url: String::new(),
        }
    }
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
    pub api_port: u16,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedData {
    pub settings: AppSettings,
    pub date: String,
    pub completed_today: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskCompletedEvent {
    pub task_id: String,
    pub title: String,
    pub source_app: String,
    pub all_done: bool,
    pub action: CompletionAction,
}
