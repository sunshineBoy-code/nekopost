use crate::models::{
    AppSettings, AppSnapshot, CompletionAction, ConnectedIde, DailySummary, HeartbeatInput,
    PersistedData, SystemStats, TaskCategory, TaskCompletedEvent, TaskHistoryEntry, TaskInput,
    TaskItem, TaskStatus, TodayReport, WeeklyReport,
};
use chrono::{Duration, Local};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub const API_PORT: u16 = 47821;
pub const APP_VERSION: &str = "0.2.0";
const TASK_TTL_SECS: i64 = 30 * 60;
const IDE_HEARTBEAT_TTL_SECS: i64 = 90;
const MAX_HISTORY_ENTRIES: usize = 20;

struct IdeHeartbeatEntry {
    projects: HashMap<String, i64>,
    last_seen: i64,
}

struct InnerState {
    real_tasks: HashMap<String, TaskItem>,
    counted_terminal_ids: HashSet<String>,
    ide_heartbeats: HashMap<String, IdeHeartbeatEntry>,
    settings: AppSettings,
    stats: SystemStats,
    date: String,
    completed_today: u32,
    failed_today: u32,
    total_duration_secs: u64,
    history_today: Vec<TaskHistoryEntry>,
    daily_summaries: Vec<DailySummary>,
    task_avg_durations: HashMap<String, (u64, u32)>,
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

fn now_hm() -> String {
    Local::now().format("%H:%M").to_string()
}

fn default_storage_path() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(local_app_data);
        let dir = base.join("nekopost");
        let _ = fs::create_dir_all(&dir);
        let new_path = dir.join("state.json");
        // Seamless one-time migration from legacy progress-town data dir
        if !new_path.exists() {
            let legacy = base.join("progress-town").join("state.json");
            if legacy.exists() {
                let _ = fs::copy(&legacy, &new_path);
            }
        }
        return new_path;
    }
    PathBuf::from("nekopost-state.json")
}

impl AppState {
    pub fn new() -> Self {
        let storage_path = default_storage_path();
        let today = today_str();
        let mut settings = AppSettings::default();
        let mut completed_today = 0;
        let mut failed_today = 0;
        let mut total_duration_secs = 0;
        let mut history_today = Vec::new();
        let mut daily_summaries = Vec::new();
        let mut task_avg_durations = HashMap::new();

        if let Ok(raw) = fs::read_to_string(&storage_path) {
            if let Ok(saved) = serde_json::from_str::<PersistedData>(&raw) {
                settings = saved.settings;
                daily_summaries = saved.daily_summaries;
                task_avg_durations = saved.task_avg_durations;
                for key in ["build", "test", "deps", "index", "run"] {
                    settings
                        .enabled_categories
                        .entry(key.to_string())
                        .or_insert(true);
                }
                settings
                    .enabled_ides
                    .entry("VS Code".to_string())
                    .or_insert(true);
                if saved.date == today {
                    completed_today = saved.completed_today;
                    failed_today = saved.failed_today;
                    total_duration_secs = saved.total_duration_secs;
                    history_today = saved.history_today;
                } else if saved.completed_today > 0 || saved.failed_today > 0 {
                    // Preserve previous day into daily_summaries if not already recorded
                    if !daily_summaries.iter().any(|d| d.date == saved.date) {
                        daily_summaries.push(DailySummary {
                            date: saved.date,
                            completed: saved.completed_today,
                            failed: saved.failed_today,
                            total_duration_secs: saved.total_duration_secs,
                        });
                    }
                }
            }
        }

        Self {
            inner: Mutex::new(InnerState {
                real_tasks: HashMap::new(),
                counted_terminal_ids: HashSet::new(),
                ide_heartbeats: HashMap::new(),
                settings,
                stats: SystemStats {
                    cpu_percent: 12,
                    mem_percent: 45,
                },
                date: today,
                completed_today,
                failed_today,
                total_duration_secs,
                history_today,
                daily_summaries,
                task_avg_durations,
                storage_path,
            }),
        }
    }

    fn sync_today_summary_locked(state: &mut InnerState) {
        if let Some(entry) = state
            .daily_summaries
            .iter_mut()
            .find(|d| d.date == state.date)
        {
            entry.completed = state.completed_today;
            entry.failed = state.failed_today;
            entry.total_duration_secs = state.total_duration_secs;
        } else {
            state.daily_summaries.push(DailySummary {
                date: state.date.clone(),
                completed: state.completed_today,
                failed: state.failed_today,
                total_duration_secs: state.total_duration_secs,
            });
        }
        state.daily_summaries.sort_by(|a, b| a.date.cmp(&b.date));
        if state.daily_summaries.len() > 14 {
            let drain_count = state.daily_summaries.len() - 14;
            state.daily_summaries.drain(0..drain_count);
        }
    }

    fn persist_locked(state: &InnerState) {
        let payload = PersistedData {
            settings: state.settings.clone(),
            date: state.date.clone(),
            completed_today: state.completed_today,
            failed_today: state.failed_today,
            total_duration_secs: state.total_duration_secs,
            history_today: state.history_today.clone(),
            daily_summaries: state.daily_summaries.clone(),
            task_avg_durations: state.task_avg_durations.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(&state.storage_path, json);
        }
    }

    fn roll_date_if_needed(state: &mut InnerState) {
        let today = today_str();
        if state.date != today {
            Self::sync_today_summary_locked(state);
            state.date = today;
            state.completed_today = 0;
            state.failed_today = 0;
            state.total_duration_secs = 0;
            state.history_today.clear();
            state.counted_terminal_ids.clear();
            Self::persist_locked(state);
        }
    }

    fn duration_key(project: &Option<String>, title: &str) -> String {
        format!("{}|{}", project.as_deref().unwrap_or(""), title)
    }

    fn push_history_locked(
        state: &mut InnerState,
        title: String,
        source_app: String,
        project: Option<String>,
        category: TaskCategory,
        status: TaskStatus,
        duration_secs: u64,
    ) {
        if status == TaskStatus::Done {
            state.completed_today += 1;
            if duration_secs >= 3 {
                let key = Self::duration_key(&project, &title);
                let entry = state.task_avg_durations.entry(key).or_insert((0, 0));
                entry.0 = entry.0.saturating_add(duration_secs);
                entry.1 = entry.1.saturating_add(1);
                if state.task_avg_durations.len() > 120 {
                    if let Some(first_key) = state.task_avg_durations.keys().next().cloned() {
                        state.task_avg_durations.remove(&first_key);
                    }
                }
            }
        } else if status == TaskStatus::Failed {
            state.failed_today += 1;
        }
        state.total_duration_secs = state.total_duration_secs.saturating_add(duration_secs);
        state.history_today.insert(
            0,
            TaskHistoryEntry {
                title,
                source_app,
                project,
                category,
                status,
                duration_secs,
                finished_at: now_hm(),
            },
        );
        if state.history_today.len() > MAX_HISTORY_ENTRIES {
            state.history_today.truncate(MAX_HISTORY_ENTRIES);
        }
        Self::sync_today_summary_locked(state);
        Self::persist_locked(state);
    }

    pub fn update_stats(&self, cpu_percent: u32, mem_percent: u32) {
        if let Ok(mut state) = self.inner.lock() {
            state.stats.cpu_percent = cpu_percent;
            state.stats.mem_percent = mem_percent;
        }
    }

    pub fn record_heartbeat(&self, input: HeartbeatInput) {
        if let Ok(mut state) = self.inner.lock() {
            let now = now_ts();
            let entry = state
                .ide_heartbeats
                .entry(input.source_app)
                .or_insert_with(|| IdeHeartbeatEntry {
                    projects: HashMap::new(),
                    last_seen: now,
                });
            entry.last_seen = now;
            if let Some(proj) = input.project.filter(|p| !p.trim().is_empty()) {
                entry.projects.insert(proj, now);
            }
        }
    }

    pub fn save_mini_position(&self, x: i32, y: i32) {
        if let Ok(mut state) = self.inner.lock() {
            state.settings.mini_x = Some(x);
            state.settings.mini_y = Some(y);
            Self::persist_locked(&state);
        }
    }

    pub fn clear_mini_position(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.settings.mini_x = None;
            state.settings.mini_y = None;
            Self::persist_locked(&state);
        }
    }

    pub fn mini_position(&self) -> (Option<i32>, Option<i32>) {
        if let Ok(state) = self.inner.lock() {
            return (state.settings.mini_x, state.settings.mini_y);
        }
        (None, None)
    }

    pub fn toggle_sound(&self) -> bool {
        if let Ok(mut state) = self.inner.lock() {
            state.settings.sound_enabled = !state.settings.sound_enabled;
            Self::persist_locked(&state);
            return state.settings.sound_enabled;
        }
        true
    }

    pub fn maintenance_tick(&self) {
        if let Ok(mut state) = self.inner.lock() {
            Self::roll_date_if_needed(&mut state);
            let now = now_ts();
            let dismiss_secs = state.settings.auto_dismiss_secs as i64;

            state.real_tasks.retain(|_, task| match task.status {
                TaskStatus::Running => now - task.updated_at <= TASK_TTL_SECS,
                TaskStatus::Done => dismiss_secs == 0 || (now - task.updated_at) < dismiss_secs,
                TaskStatus::Failed => true,
            });

            state.ide_heartbeats.retain(|_, entry| {
                entry
                    .projects
                    .retain(|_, seen| now - *seen <= IDE_HEARTBEAT_TTL_SECS);
                now - entry.last_seen <= IDE_HEARTBEAT_TTL_SECS
            });
        }
    }

    pub fn upsert_real_task(&self, input: TaskInput) -> Option<TaskCompletedEvent> {
        let mut state = self.inner.lock().ok()?;
        Self::roll_date_if_needed(&mut state);
        let now = now_ts();
        let clamped = input.progress.map(|p| p.clamp(0.0, 100.0));
        let is_done = input.status == TaskStatus::Done;
        let is_failed = input.status == TaskStatus::Failed;
        let mut newly_finished = false;

        if input.source_app == "VS Code" {
            let entry = state
                .ide_heartbeats
                .entry(input.source_app.clone())
                .or_insert_with(|| IdeHeartbeatEntry {
                    projects: HashMap::new(),
                    last_seen: now,
                });
            entry.last_seen = now;
            if let Some(ref proj) = input.project {
                if !proj.trim().is_empty() {
                    entry.projects.insert(proj.clone(), now);
                }
            }
        }

        let started_at = if let Some(explicit) = input.started_at {
            explicit
        } else if let Some(prev) = state.real_tasks.get(&input.id) {
            if prev.status == TaskStatus::Running || input.status != TaskStatus::Running {
                prev.started_at
            } else {
                now
            }
        } else {
            now
        };

        if input.status == TaskStatus::Running {
            state.counted_terminal_ids.remove(&input.id);
            if state.settings.auto_dismiss_secs == 0 {
                state
                    .real_tasks
                    .retain(|k, t| k == &input.id || t.status != TaskStatus::Done);
            }
        } else if (is_done || is_failed) && !state.counted_terminal_ids.contains(&input.id) {
            state.counted_terminal_ids.insert(input.id.clone());
            let duration = (now - started_at).max(1) as u64;
            Self::push_history_locked(
                &mut state,
                input.title.clone(),
                input.source_app.clone(),
                input.project.clone(),
                input.category.clone(),
                input.status.clone(),
                duration,
            );
            newly_finished = true;
        }

        let item = TaskItem {
            id: input.id.clone(),
            category: input.category,
            source_app: input.source_app.clone(),
            project: input.project,
            title: input.title.clone(),
            detail: input.detail,
            url: input.url,
            status: input.status,
            progress: if is_done { Some(100.0) } else { clamped },
            estimated_secs: None,
            started_at,
            updated_at: now,
            is_demo: false,
        };

        state.real_tasks.insert(input.id.clone(), item);

        if newly_finished {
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
                failed: is_failed,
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

    pub fn sync_proc_tasks(&self, active: Vec<TaskInput>) -> Vec<TaskCompletedEvent> {
        let mut completed_events = Vec::new();
        if let Ok(mut state) = self.inner.lock() {
            Self::roll_date_if_needed(&mut state);
            let now = now_ts();
            let active_ids: HashSet<String> = active.iter().map(|t| t.id.clone()).collect();

            let existing_keys: Vec<String> = state
                .real_tasks
                .keys()
                .filter(|k| k.starts_with("proc:"))
                .cloned()
                .collect();

            for key in existing_keys {
                if !active_ids.contains(&key) {
                    let finish_info = state.real_tasks.get(&key).and_then(|t| {
                        if t.status == TaskStatus::Running {
                            Some((
                                t.title.clone(),
                                t.source_app.clone(),
                                t.project.clone(),
                                t.category.clone(),
                                t.started_at,
                            ))
                        } else {
                            None
                        }
                    });
                    if let Some((done_title, done_source, done_project, done_cat, started_at)) =
                        finish_info
                    {
                        if let Some(t) = state.real_tasks.get_mut(&key) {
                            t.status = TaskStatus::Done;
                            t.progress = Some(100.0);
                            t.detail = Some("已完成".to_string());
                            t.updated_at = now;
                        }
                        if !state.counted_terminal_ids.contains(&key) {
                            state.counted_terminal_ids.insert(key.clone());
                            let duration = (now - started_at).max(1) as u64;
                            Self::push_history_locked(
                                &mut state,
                                done_title.clone(),
                                done_source.clone(),
                                done_project,
                                done_cat,
                                TaskStatus::Done,
                                duration,
                            );
                            let all_done = state
                                .real_tasks
                                .values()
                                .all(|t| t.status == TaskStatus::Done);
                            completed_events.push(TaskCompletedEvent {
                                task_id: key,
                                title: done_title,
                                source_app: done_source,
                                all_done,
                                failed: false,
                                action: state.settings.completion_action.clone(),
                            });
                        }
                    }
                }
            }

            for input in active {
                let has_plugin_task = state.real_tasks.values().any(|t| {
                    !t.id.starts_with("proc:")
                        && t.status == TaskStatus::Running
                        && t.source_app == input.source_app
                        && t.category == input.category
                });
                if has_plugin_task {
                    continue;
                }

                if input.status == TaskStatus::Running {
                    state.counted_terminal_ids.remove(&input.id);
                    if state.settings.auto_dismiss_secs == 0 {
                        state
                            .real_tasks
                            .retain(|k, t| k == &input.id || t.status != TaskStatus::Done);
                    }
                }

                let started_at = if let Some(explicit) = input.started_at {
                    explicit
                } else if let Some(prev) = state.real_tasks.get(&input.id) {
                    prev.started_at
                } else {
                    now
                };

                state.real_tasks.insert(
                    input.id.clone(),
                    TaskItem {
                        id: input.id,
                        category: input.category,
                        source_app: input.source_app,
                        project: input.project,
                        title: input.title,
                        detail: input.detail,
                        url: input.url,
                        status: input.status,
                        progress: input.progress.map(|p| p.clamp(0.0, 100.0)),
                        estimated_secs: None,
                        started_at,
                        updated_at: now,
                        is_demo: false,
                    },
                );
            }
        }
        completed_events
    }

    pub fn clear_completed_tasks(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.real_tasks.retain(|_, t| t.status != TaskStatus::Done);
            Self::persist_locked(&state);
        }
    }

    pub fn update_settings(&self, new_settings: AppSettings) {
        if let Ok(mut state) = self.inner.lock() {
            let saved_x = state.settings.mini_x;
            let saved_y = state.settings.mini_y;
            state.settings = new_settings;
            if state.settings.mini_x.is_none() {
                state.settings.mini_x = saved_x;
            }
            if state.settings.mini_y.is_none() {
                state.settings.mini_y = saved_y;
            }
            Self::persist_locked(&state);
        }
    }

    pub fn github_config(&self) -> (String, String) {
        if let Ok(state) = self.inner.lock() {
            return (
                state.settings.github_repo.clone(),
                state.settings.github_token.clone(),
            );
        }
        (String::new(), String::new())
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

    pub fn snapshot(&self) -> AppSnapshot {
        let mut state = self.inner.lock().unwrap();
        Self::roll_date_if_needed(&mut state);

        let mut tasks: Vec<TaskItem> = state
            .real_tasks
            .values()
            .cloned()
            .map(|mut t| {
                if t.status == TaskStatus::Running && t.progress.is_none() {
                    let key = Self::duration_key(&t.project, &t.title);
                    if let Some(&(sum, cnt)) = state.task_avg_durations.get(&key) {
                        if cnt > 0 {
                            t.estimated_secs = Some((sum / cnt as u64).max(3));
                        }
                    }
                }
                t
            })
            .collect();

        let enabled_cats = &state.settings.enabled_categories;
        let enabled_ides = &state.settings.enabled_ides;

        tasks.retain(|t| {
            let cat_ok = *enabled_cats.get(t.category.as_key()).unwrap_or(&true);
            if !cat_ok {
                return false;
            }
            if let Some(ide_ok) = enabled_ides.get(&t.source_app) {
                return *ide_ok;
            }
            true
        });

        tasks.sort_by_key(|t| {
            let cat_order = match t.category {
                TaskCategory::Build => 0,
                TaskCategory::Test => 1,
                TaskCategory::Deps => 2,
                TaskCategory::Index => 3,
                TaskCategory::Run => 4,
            };
            (cat_order, t.started_at)
        });

        let mut connected_ides: Vec<ConnectedIde> = state
            .ide_heartbeats
            .iter()
            .map(|(name, entry)| {
                let mut projects: Vec<String> = entry.projects.keys().cloned().collect();
                projects.sort();
                ConnectedIde {
                    name: name.clone(),
                    projects,
                    last_seen: entry.last_seen,
                }
            })
            .collect();
        connected_ides.sort_by(|a, b| a.name.cmp(&b.name));

        let mut summary_map: HashMap<String, DailySummary> = state
            .daily_summaries
            .iter()
            .map(|d| (d.date.clone(), d.clone()))
            .collect();
        summary_map.insert(
            state.date.clone(),
            DailySummary {
                date: state.date.clone(),
                completed: state.completed_today,
                failed: state.failed_today,
                total_duration_secs: state.total_duration_secs,
            },
        );

        let mut week_days = Vec::with_capacity(7);
        let mut total_completed = 0u32;
        let mut total_failed = 0u32;
        let mut total_duration_secs = 0u64;
        let today_dt = Local::now().date_naive();
        for offset in (0..7).rev() {
            let d = (today_dt - Duration::days(offset))
                .format("%Y-%m-%d")
                .to_string();
            let entry = summary_map.remove(&d).unwrap_or(DailySummary {
                date: d,
                completed: 0,
                failed: 0,
                total_duration_secs: 0,
            });
            total_completed += entry.completed;
            total_failed += entry.failed;
            total_duration_secs += entry.total_duration_secs;
            week_days.push(entry);
        }

        AppSnapshot {
            tasks,
            settings: state.settings.clone(),
            stats: state.stats.clone(),
            completed_today: state.completed_today,
            today_report: TodayReport {
                completed: state.completed_today,
                failed: state.failed_today,
                total_duration_secs: state.total_duration_secs,
                history: state.history_today.clone(),
            },
            weekly_report: WeeklyReport {
                days: week_days,
                total_completed,
                total_failed,
                total_duration_secs,
            },
            connected_ides,
            api_port: API_PORT,
            version: APP_VERSION.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_temp_state() -> AppState {
        let storage_path = std::env::temp_dir().join(format!(
            "nekopost-test-{}.json",
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        AppState {
            inner: Mutex::new(InnerState {
                real_tasks: HashMap::new(),
                counted_terminal_ids: HashSet::new(),
                ide_heartbeats: HashMap::new(),
                settings: AppSettings::default(),
                stats: SystemStats::default(),
                date: today_str(),
                completed_today: 0,
                failed_today: 0,
                total_duration_secs: 0,
                history_today: Vec::new(),
                daily_summaries: Vec::new(),
                task_avg_durations: HashMap::new(),
                storage_path,
            }),
        }
    }

    #[test]
    fn test_repeat_task_completion_counts_twice() {
        let st = new_temp_state();
        let make = |status: TaskStatus| TaskInput {
            id: "vscode:task:build".to_string(),
            category: TaskCategory::Build,
            source_app: "VS Code".to_string(),
            project: Some("demo".to_string()),
            title: "pnpm build".to_string(),
            detail: None,
            url: None,
            status,
            progress: None,
            started_at: None,
        };

        assert!(st.upsert_real_task(make(TaskStatus::Running)).is_none());
        let ev1 = st.upsert_real_task(make(TaskStatus::Done)).expect("first done");
        assert!(!ev1.failed);
        assert_eq!(st.snapshot().completed_today, 1);

        // Re-running the same task ID should clear counted flag and count a second completion
        assert!(st.upsert_real_task(make(TaskStatus::Running)).is_none());
        let ev2 = st.upsert_real_task(make(TaskStatus::Done)).expect("second done");
        assert!(!ev2.failed);
        assert_eq!(st.snapshot().completed_today, 2);
        assert_eq!(st.snapshot().today_report.history.len(), 2);
    }

    #[test]
    fn test_new_running_task_clears_previous_done_when_auto_dismiss_zero() {
        let st = new_temp_state();
        let done_task = TaskInput {
            id: "vscode:task:1".to_string(),
            category: TaskCategory::Build,
            source_app: "VS Code".to_string(),
            project: None,
            title: "build 1".to_string(),
            detail: None,
            url: None,
            status: TaskStatus::Done,
            progress: Some(100.0),
            started_at: None,
        };
        st.upsert_real_task(done_task);
        assert_eq!(st.snapshot().tasks.len(), 1);

        let new_running = TaskInput {
            id: "vscode:task:2".to_string(),
            category: TaskCategory::Test,
            source_app: "VS Code".to_string(),
            project: None,
            title: "test 2".to_string(),
            detail: None,
            url: None,
            status: TaskStatus::Running,
            progress: None,
            started_at: None,
        };
        st.upsert_real_task(new_running);
        let snap = st.snapshot();
        assert_eq!(snap.tasks.len(), 1);
        assert_eq!(snap.tasks[0].id, "vscode:task:2");
    }
}
