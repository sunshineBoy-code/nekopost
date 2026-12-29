use crate::models::{
    AppSettings, AppSnapshot, CompletionAction, PersistedData, SystemStats, TaskCategory,
    TaskCompletedEvent, TaskInput, TaskItem, TaskStatus,
};
use chrono::Local;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub const API_PORT: u16 = 47821;
pub const APP_VERSION: &str = "0.2.0";

struct InnerState {
    real_tasks: HashMap<String, TaskItem>,
    counted_completed_ids: HashSet<String>,
    settings: AppSettings,
    stats: SystemStats,
    date: String,
    completed_today: u32,
    storage_path: PathBuf,
}

pub struct AppState {
    inner: Mutex<InnerState>,
}

fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn now_ts() -> i64 {
    Local::now().timestamp()
}

fn default_storage_path() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(local_app_data).join("progress-town");
        let _ = fs::create_dir_all(&dir);
        return dir.join("state.json");
    }
    PathBuf::from("progress-town-state.json")
}

impl AppState {
    pub fn new() -> Self {
        let storage_path = default_storage_path();
        let today = today_str();
        let mut settings = AppSettings::default();
        let mut completed_today = 7;

        if let Ok(raw) = fs::read_to_string(&storage_path) {
            if let Ok(saved) = serde_json::from_str::<PersistedData>(&raw) {
                settings = saved.settings;
                if saved.date == today {
                    completed_today = saved.completed_today;
                } else {
                    completed_today = 0;
                }
            }
        }

        Self {
            inner: Mutex::new(InnerState {
                real_tasks: HashMap::new(),
                counted_completed_ids: HashSet::new(),
                settings,
                stats: SystemStats {
                    cpu_percent: 12,
                    mem_percent: 45,
                },
                date: today,
                completed_today,
                storage_path,
            }),
        }
    }

    fn persist_locked(state: &InnerState) {
        let payload = PersistedData {
            settings: state.settings.clone(),
            date: state.date.clone(),
            completed_today: state.completed_today,
        };
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(&state.storage_path, json);
        }
    }

    fn roll_date_if_needed(state: &mut InnerState) {
        let today = today_str();
        if state.date != today {
            state.date = today;
            state.completed_today = 0;
            state.counted_completed_ids.clear();
            Self::persist_locked(state);
        }
    }

    pub fn update_stats(&self, cpu_percent: u32, mem_percent: u32) {
        if let Ok(mut state) = self.inner.lock() {
            state.stats.cpu_percent = cpu_percent;
            state.stats.mem_percent = mem_percent;
        }
    }

    pub fn upsert_real_task(&self, input: TaskInput) -> Option<TaskCompletedEvent> {
        let mut state = self.inner.lock().ok()?;
        Self::roll_date_if_needed(&mut state);
        let clamped = input.progress.map(|p| p.clamp(0.0, 100.0));
        let is_done = input.status == TaskStatus::Done;
        let mut newly_completed = false;

        if is_done && !state.counted_completed_ids.contains(&input.id) {
            state.counted_completed_ids.insert(input.id.clone());
            state.completed_today += 1;
            newly_completed = true;
            Self::persist_locked(&state);
        }

        let item = TaskItem {
            id: input.id.clone(),
            category: input.category,
            source_app: input.source_app.clone(),
            title: input.title.clone(),
            status: input.status,
            progress: if is_done { Some(100.0) } else { clamped },
            updated_at: now_ts(),
            is_demo: false,
        };

        state.real_tasks.insert(input.id.clone(), item);

        if newly_completed {
            let all_done = !state.real_tasks.is_empty()
                && state
                    .real_tasks
                    .values()
                    .all(|t| t.status == TaskStatus::Done);
            return Some(TaskCompletedEvent {
                task_id: input.id,
                title: input.title,
                source_app: input.source_app,
                all_done,
                action: state.settings.completion_action.clone(),
            });
        }
        None
    }

    pub fn remove_real_task(&self, id: &str) {
        if let Ok(mut state) = self.inner.lock() {
            state.real_tasks.remove(id);
        }
    }

    pub fn clear_completed_tasks(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.real_tasks.retain(|_, t| t.status != TaskStatus::Done);
            state.settings.demo_all_done = false;
            Self::persist_locked(&state);
        }
    }

    /// Replace all tasks matching a given prefix (used by polling adapters like Steam / Win32)
    pub fn sync_adapter_tasks(&self, prefix: &str, active: Vec<TaskInput>) -> Vec<TaskCompletedEvent> {
        let mut completed_events = Vec::new();
        if let Ok(mut state) = self.inner.lock() {
            Self::roll_date_if_needed(&mut state);
            let active_ids: HashSet<String> = active.iter().map(|t| t.id.clone()).collect();
            let now = now_ts();

            let existing_keys: Vec<String> = state
                .real_tasks
                .keys()
                .filter(|k| k.starts_with(prefix))
                .cloned()
                .collect();

            for key in existing_keys {
                if !active_ids.contains(&key) {
                    let mut should_remove = false;
                    let mut mark_done = false;
                    let mut done_title = String::new();
                    let mut done_source = String::new();
                    if let Some(t) = state.real_tasks.get(&key) {
                        if t.status == TaskStatus::Running {
                            mark_done = true;
                            done_title = t.title.clone();
                            done_source = t.source_app.clone();
                        } else if now - t.updated_at > 60 {
                            should_remove = true;
                        }
                    }
                    if mark_done {
                        if let Some(t) = state.real_tasks.get_mut(&key) {
                            t.status = TaskStatus::Done;
                            t.progress = Some(100.0);
                            t.updated_at = now;
                        }
                        if !state.counted_completed_ids.contains(&key) {
                            state.counted_completed_ids.insert(key.clone());
                            state.completed_today += 1;
                            Self::persist_locked(&state);
                            let all_done = state
                                .real_tasks
                                .values()
                                .all(|t| t.status == TaskStatus::Done);
                            completed_events.push(TaskCompletedEvent {
                                task_id: key,
                                title: done_title,
                                source_app: done_source,
                                all_done,
                                action: state.settings.completion_action.clone(),
                            });
                        }
                    } else if should_remove {
                        state.real_tasks.remove(&key);
                    }
                }
            }

            for input in active {
                let clamped = input.progress.map(|p| p.clamp(0.0, 100.0));
                let is_done = input.status == TaskStatus::Done;
                if is_done && !state.counted_completed_ids.contains(&input.id) {
                    state.counted_completed_ids.insert(input.id.clone());
                    state.completed_today += 1;
                    Self::persist_locked(&state);
                    completed_events.push(TaskCompletedEvent {
                        task_id: input.id.clone(),
                        title: input.title.clone(),
                        source_app: input.source_app.clone(),
                        all_done: false,
                        action: state.settings.completion_action.clone(),
                    });
                }
                state.real_tasks.insert(
                    input.id.clone(),
                    TaskItem {
                        id: input.id,
                        category: input.category,
                        source_app: input.source_app,
                        title: input.title,
                        status: input.status,
                        progress: if is_done { Some(100.0) } else { clamped },
                        updated_at: now,
                        is_demo: false,
                    },
                );
            }
        }
        completed_events
    }

    pub fn update_settings(&self, new_settings: AppSettings) {
        if let Ok(mut state) = self.inner.lock() {
            state.settings = new_settings;
            Self::persist_locked(&state);
        }
    }

    pub fn webhook_config(&self) -> (CompletionAction, String) {
        if let Ok(state) = self.inner.lock() {
            return (
                state.settings.completion_action.clone(),
                state.settings.webhook_url.clone(),
            );
        }
        (CompletionAction::None, String::new())
    }

    pub fn set_demo_mode(&self, enabled: bool) {
        if let Ok(mut state) = self.inner.lock() {
            state.settings.demo_mode = enabled;
            if !enabled {
                state.settings.demo_all_done = false;
            }
            Self::persist_locked(&state);
        }
    }

    pub fn set_demo_all_done(&self, all_done: bool) {
        if let Ok(mut state) = self.inner.lock() {
            state.settings.demo_all_done = all_done;
            Self::persist_locked(&state);
        }
    }

    fn build_demo_tasks(all_done: bool) -> Vec<TaskItem> {
        let now = now_ts();
        let status = if all_done {
            TaskStatus::Done
        } else {
            TaskStatus::Running
        };

        vec![
            TaskItem {
                id: "demo:download_game".to_string(),
                category: TaskCategory::DownloadGame,
                source_app: "Steam".to_string(),
                title: "下载游戏".to_string(),
                status: status.clone(),
                progress: Some(if all_done { 100.0 } else { 78.0 }),
                updated_at: now,
                is_demo: true,
            },
            TaskItem {
                id: "demo:export_video".to_string(),
                category: TaskCategory::ExportVideo,
                source_app: "剪映 / Premiere".to_string(),
                title: "导出视频".to_string(),
                status: status.clone(),
                progress: Some(if all_done { 100.0 } else { 46.0 }),
                updated_at: now,
                is_demo: true,
            },
            TaskItem {
                id: "demo:backup_photo".to_string(),
                category: TaskCategory::BackupPhoto,
                source_app: "资源管理器".to_string(),
                title: "备份照片".to_string(),
                status,
                progress: Some(if all_done { 100.0 } else { 62.0 }),
                updated_at: now,
                is_demo: true,
            },
        ]
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let mut state = self.inner.lock().unwrap();
        Self::roll_date_if_needed(&mut state);

        let mut tasks: Vec<TaskItem> = state.real_tasks.values().cloned().collect();

        if tasks.is_empty() && state.settings.demo_mode {
            tasks = Self::build_demo_tasks(state.settings.demo_all_done);
        }

        let enabled_cats = &state.settings.enabled_categories;
        let enabled_ides = &state.settings.enabled_ides;

        tasks.retain(|t| {
            let cat_ok = *enabled_cats.get(t.category.as_key()).unwrap_or(&true);
            if !cat_ok {
                return false;
            }
            if t.category == TaskCategory::CompileCode {
                if let Some(ide_ok) = enabled_ides.get(&t.source_app) {
                    return *ide_ok;
                }
                return enabled_ides.values().any(|&v| v);
            }
            true
        });

        tasks.sort_by_key(|t| match t.category {
            TaskCategory::DownloadGame => 0,
            TaskCategory::ExportVideo => 1,
            TaskCategory::BackupPhoto => 2,
            TaskCategory::ExtractFile => 3,
            TaskCategory::InstallApp => 4,
            TaskCategory::CompileCode => 5,
        });

        let completed_today = if state.real_tasks.is_empty()
            && state.settings.demo_mode
            && state.settings.demo_all_done
        {
            state.completed_today + tasks.len() as u32
        } else {
            state.completed_today
        };

        AppSnapshot {
            tasks,
            settings: state.settings.clone(),
            stats: state.stats.clone(),
            completed_today,
            api_port: API_PORT,
            version: APP_VERSION.to_string(),
        }
    }
}
