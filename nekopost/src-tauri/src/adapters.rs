use crate::models::{
    CompletionAction, HeartbeatInput, TaskCategory, TaskCompletedEvent, TaskInput, TaskStatus,
};
use crate::state::{AppState, API_PORT};
use chrono::Local;
use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const SUBPROCESS_DEBOUNCE_SECS: i64 = 3;

fn build_webhook_payload(title: &str, source_app: &str) -> String {
    let msg = format!("🎉 码猫驿站：{}（{}）已完成！", title, source_app);
    serde_json::json!({
        "msg_type": "text",
        "msgtype": "text",
        "content": { "text": msg },
        "text": { "content": msg },
        "title": "码猫驿站 · 任务完成",
        "desp": msg,
    })
    .to_string()
}

pub fn send_webhook_sync(url: &str, title: &str, source_app: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || (!trimmed.starts_with("http://") && !trimmed.starts_with("https://")) {
        return Err("请输入以 http:// 或 https:// 开头的有效 Webhook 地址".to_string());
    }
    let payload = build_webhook_payload(title, source_app);

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sS",
        "-m",
        "8",
        "-o",
        "NUL",
        "-w",
        "%{http_code}",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-d",
        &payload,
        trimmed,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    match cmd.output() {
        Ok(out) if out.status.success() => {
            let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if code.starts_with('2') {
                Ok(format!("推送成功（HTTP {}）", code))
            } else {
                Err(format!("Webhook 返回异常状态码：HTTP {}", code))
            }
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                "Webhook 请求失败".to_string()
            } else {
                format!("Webhook 请求失败：{}", err)
            })
        }
        Err(e) => Err(format!("无法调用 curl.exe：{}", e)),
    }
}

pub fn fire_webhook_async(url: String, title: String, source_app: String) {
    let trimmed = url.trim().to_string();
    if trimmed.is_empty() || (!trimmed.starts_with("http://") && !trimmed.starts_with("https://")) {
        return;
    }
    thread::spawn(move || {
        let _ = send_webhook_sync(&trimmed, &title, &source_app);
    });
}

pub fn send_windows_toast_async(title: String, body: String) {
    #[cfg(windows)]
    {
        thread::spawn(move || {
            use std::os::windows::process::CommandExt;
            let esc = |s: &str| {
                s.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
                    .replace('\'', "&apos;")
            };
            let t = esc(&title);
            let b = esc(&body);
            let script = format!(
                "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
                 [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] > $null; \
                 $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; \
                 $xml.LoadXml('<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>'); \
                 $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); \
                 [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('com.nekopost.desktop').Show($toast);",
                t, b
            );
            let _ = Command::new("powershell.exe")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        });
    }
}

pub fn handle_completion_event(app: &AppHandle, state: &AppState, ev: TaskCompletedEvent) {
    let _ = app.emit("task-completed", ev.clone());
    let (action, webhook_url) = state.webhook_config();

    // Show native Windows Toast when main window is hidden/minimized and action is not silent
    if action != CompletionAction::None {
        use tauri::Manager;
        let main_visible = app
            .get_webview_window("main")
            .and_then(|w| {
                let vis = w.is_visible().unwrap_or(false);
                let min = w.is_minimized().unwrap_or(false);
                Some(vis && !min)
            })
            .unwrap_or(false);
        if !main_visible {
            let toast_title = if ev.failed {
                format!("码猫驿站 · 任务失败（{}）", ev.source_app)
            } else {
                format!("码猫驿站 · 任务已完成（{}）", ev.source_app)
            };
            send_windows_toast_async(toast_title, ev.title.clone());
        }
    }

    if !ev.failed && action == CompletionAction::Webhook && !webhook_url.trim().is_empty() {
        fire_webhook_async(webhook_url, ev.title, ev.source_app);
    }
}

pub fn start_background_workers(app: AppHandle, state: Arc<AppState>) {
    start_system_and_ide_worker(app.clone(), state.clone());
    start_local_http_server(app, state);
}

fn emit_snapshot(app: &AppHandle, state: &AppState) {
    let snap = state.snapshot();
    // Dynamic tray tooltip showing active count & today completed
    let running = snap
        .tasks
        .iter()
        .filter(|t| t.status == TaskStatus::Running)
        .count();
    let tip = if running > 0 {
        format!("码猫驿站 · {} 项进行中 · 今日完成 {} 项", running, snap.completed_today)
    } else {
        format!("码猫驿站 · 待命中 · 今日完成 {} 项", snap.completed_today)
    };
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(&tip));
    }
    let _ = app.emit("state-updated", snap);
}

/// Zero-config 2-second loop: CPU/RAM + VS Code / IntelliJ IDEA presence & build/test subprocess detector + TTL maintenance
fn start_system_and_ide_worker(app: AppHandle, state: Arc<AppState>) {
    thread::spawn(move || {
        let mut sys = System::new();
        let mut first_seen: HashMap<u32, i64> = HashMap::new();
        let mut tracked_ci_runs: HashSet<String> = HashSet::new();
        let mut tick_count: u64 = 0;
        let proc_refresh = ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet);

        loop {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            sys.refresh_processes_specifics(ProcessesToUpdate::All, true, proc_refresh);

            let cpu = sys.global_cpu_usage().round().clamp(0.0, 100.0) as u32;
            let total_mem = sys.total_memory().max(1);
            let used_mem = sys.used_memory();
            let mem = ((used_mem as f64 / total_mem as f64) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u32;
            state.update_stats(cpu, mem);

            // Detect VS Code online status + active build/test/deps subprocesses
            let detected = scan_ide_processes(&sys, &state, &mut first_seen);
            for ev in state.sync_proc_tasks(detected) {
                handle_completion_event(&app, &state, ev);
            }

            // Poll GitHub Actions every 16 seconds when one or more repositories are configured (comma/semicolon separated)
            if tick_count % 8 == 0 {
                let (repos_raw, token) = state.github_config();
                let repos: Vec<&str> = repos_raw
                    .split([',', '，', ';'])
                    .map(|s| s.trim())
                    .filter(|s| s.contains('/'))
                    .take(5)
                    .collect();
                if !repos.is_empty() {
                    for repo in repos {
                        poll_github_actions(&app, &state, repo, token.trim(), &mut tracked_ci_runs);
                    }
                } else {
                    tracked_ci_runs.clear();
                }
            }

            tick_count = tick_count.wrapping_add(1);
            state.maintenance_tick();
            emit_snapshot(&app, &state);
            thread::sleep(Duration::from_secs(2));
        }
    });
}

fn poll_github_actions(
    app: &AppHandle,
    state: &AppState,
    repo: &str,
    token: &str,
    tracked_runs: &mut HashSet<String>,
) {
    let url = format!(
        "https://api.github.com/repos/{}/actions/runs?per_page=3",
        repo
    );
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "-m",
        "8",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: NekoPost-CI",
    ]);
    if !token.is_empty() {
        cmd.args(["-H", &format!("Authorization: Bearer {}", token)]);
    }
    cmd.arg(&url);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let Ok(out) = cmd.output() else { return };
    if !out.status.success() {
        return;
    }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return;
    };
    let Some(runs) = json.get("workflow_runs").and_then(|v| v.as_array()) else {
        return;
    };

    for run in runs {
        let Some(run_id) = run.get("id").and_then(|v| v.as_u64()) else {
            continue;
        };
        let task_id = format!("ci:gh:{}", run_id);
        let status_str = run.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let conclusion = run
            .get("conclusion")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let wf_name = run
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("GitHub Actions");
        let branch = run
            .get("head_branch")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let html_url = run
            .get("html_url")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        if status_str == "queued" || status_str == "in_progress" {
            tracked_runs.insert(task_id.clone());
            let detail = if status_str == "queued" {
                format!("排队中 · {}", branch)
            } else {
                format!("云端构建中 · {}", branch)
            };
            let _ = state.upsert_real_task(TaskInput {
                id: task_id,
                category: TaskCategory::Build,
                source_app: "GitHub Actions".to_string(),
                project: Some(repo.split('/').last().unwrap_or(repo).to_string()),
                title: wf_name.to_string(),
                detail: Some(detail),
                url: html_url,
                status: TaskStatus::Running,
                progress: None,
                started_at: None,
            });
        } else if status_str == "completed" && tracked_runs.remove(&task_id) {
            let ok = conclusion == "success";
            let detail = if ok {
                format!("CI 通过 · {}", branch)
            } else {
                format!("CI {} · {}", conclusion, branch)
            };
            if let Some(ev) = state.upsert_real_task(TaskInput {
                id: task_id,
                category: TaskCategory::Build,
                source_app: "GitHub Actions".to_string(),
                project: Some(repo.split('/').last().unwrap_or(repo).to_string()),
                title: wf_name.to_string(),
                detail: Some(detail),
                url: html_url,
                status: if ok {
                    TaskStatus::Done
                } else {
                    TaskStatus::Failed
                },
                progress: if ok { Some(100.0) } else { None },
                started_at: None,
            }) {
                handle_completion_event(app, state, ev);
            }
        }
    }
}

fn identify_ide_exe(exe_lower: &str) -> Option<&'static str> {
    match exe_lower {
        "code.exe" | "code - insiders.exe" => Some("VS Code"),
        _ => None,
    }
}

fn classify_ide_subprocess(
    exe_lower: &str,
    cmd_joined: &str,
) -> Option<(TaskCategory, String, String)> {
    // Ignore shell wrappers, IDE helpers, and long-lived dev servers
    if matches!(
        exe_lower,
        "code.exe"
            | "code - insiders.exe"
            | "conhost.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "bash.exe"
            | "sh.exe"
            | "git.exe"
            | "rg.exe"
            | "winpty-agent.exe"
            | "openconsole.exe"
    ) {
        return None;
    }

    let cmd_lower = cmd_joined.to_lowercase();
    // Skip long-lived dev/watch/language servers
    if cmd_lower.contains("tsserver")
        || cmd_lower.contains("eslint_d")
        || cmd_lower.contains("language-server")
        || cmd_lower.contains("lsp")
        || cmd_lower.contains(" --watch")
        || cmd_lower.contains(" vite dev")
        || cmd_lower.contains(" run dev")
        || cmd_lower.contains("tauri dev")
    {
        return None;
    }

    // 1. IDEA built-in JPS compiler / Maven / Gradle / JUnit
    if exe_lower == "java.exe" || exe_lower == "javaw.exe" {
        if cmd_lower.contains("jps.cmdline.buildmain") || cmd_lower.contains("jps-launcher") {
            return Some((
                TaskCategory::Build,
                "IDEA 编译项目".to_string(),
                "JPS Compiler".to_string(),
            ));
        }
        if cmd_lower.contains("org.codehaus.plexus.classworlds.launcher")
            || cmd_lower.contains("maven")
        {
            let cat = if cmd_lower.contains(" test") {
                TaskCategory::Test
            } else if cmd_lower.contains("dependency") || cmd_lower.contains("resolve") {
                TaskCategory::Deps
            } else {
                TaskCategory::Build
            };
            let title = match cat {
                TaskCategory::Test => "Maven 单元测试",
                TaskCategory::Deps => "Maven 依赖同步",
                _ => "Maven 打包构建",
            };
            return Some((cat, title.to_string(), "Maven".to_string()));
        }
        if cmd_lower.contains("gradle") {
            if cmd_lower.contains("gradledaemon") {
                return None; // Idle Gradle daemon stays alive in background
            }
            let cat = if cmd_lower.contains("test") {
                TaskCategory::Test
            } else {
                TaskCategory::Build
            };
            let title = if cat == TaskCategory::Test {
                "Gradle 运行测试"
            } else {
                "Gradle 构建"
            };
            return Some((cat, title.to_string(), "Gradle".to_string()));
        }
        if cmd_lower.contains("junit") || cmd_lower.contains("testng") {
            return Some((
                TaskCategory::Test,
                "运行单元测试".to_string(),
                "JUnit / TestNG".to_string(),
            ));
        }
        return None;
    }

    if exe_lower == "javac.exe" {
        return Some((
            TaskCategory::Build,
            "编译 Java 代码".to_string(),
            "javac".to_string(),
        ));
    }

    // 2. Rust / Cargo
    if exe_lower == "cargo.exe" {
        if cmd_lower.contains(" test") {
            return Some((
                TaskCategory::Test,
                "Cargo 运行测试".to_string(),
                "cargo test".to_string(),
            ));
        }
        if cmd_lower.contains(" build") || cmd_lower.contains(" check") || cmd_lower.contains(" clippy") {
            return Some((
                TaskCategory::Build,
                "Cargo 编译构建".to_string(),
                "cargo build".to_string(),
            ));
        }
        if cmd_lower.contains(" fetch") || cmd_lower.contains(" update") {
            return Some((
                TaskCategory::Deps,
                "Cargo 依赖同步".to_string(),
                "cargo fetch".to_string(),
            ));
        }
        return None;
    }

    // 3. Node / pnpm / npm / tsc / vite / vitest / jest
    if matches!(exe_lower, "node.exe" | "pnpm.exe" | "npm.exe" | "yarn.exe") {
        if cmd_lower.contains("vitest")
            || cmd_lower.contains("jest")
            || cmd_lower.contains("playwright")
            || cmd_lower.contains(" test")
        {
            return Some((
                TaskCategory::Test,
                "前端测试运行".to_string(),
                exe_lower.trim_end_matches(".exe").to_string(),
            ));
        }
        if cmd_lower.contains(" install") || cmd_lower.contains(" add ") {
            return Some((
                TaskCategory::Deps,
                "安装项目依赖".to_string(),
                exe_lower.trim_end_matches(".exe").to_string(),
            ));
        }
        if cmd_lower.contains("vite build")
            || cmd_lower.contains("webpack")
            || cmd_lower.contains("rollup")
            || cmd_lower.contains("tsc")
            || cmd_lower.contains(" build")
        {
            return Some((
                TaskCategory::Build,
                "前端编译打包".to_string(),
                exe_lower.trim_end_matches(".exe").to_string(),
            ));
        }
        return None;
    }

    // 4. Python / Go / .NET / CMake
    if exe_lower == "pytest.exe" || (exe_lower == "python.exe" && cmd_lower.contains("pytest")) {
        return Some((
            TaskCategory::Test,
            "Pytest 单元测试".to_string(),
            "pytest".to_string(),
        ));
    }
    if exe_lower == "pip.exe" || (exe_lower == "python.exe" && cmd_lower.contains("pip install")) {
        return Some((
            TaskCategory::Deps,
            "安装 Python 依赖".to_string(),
            "pip".to_string(),
        ));
    }
    if exe_lower == "go.exe" && (cmd_lower.contains(" build") || cmd_lower.contains(" test")) {
        let is_test = cmd_lower.contains(" test");
        return Some((
            if is_test {
                TaskCategory::Test
            } else {
                TaskCategory::Build
            },
            if is_test {
                "Go 运行测试".to_string()
            } else {
                "Go 编译构建".to_string()
            },
            "go".to_string(),
        ));
    }
    if matches!(exe_lower, "cmake.exe" | "msbuild.exe" | "dotnet.exe") {
        return Some((
            TaskCategory::Build,
            format!("{} 编译构建", exe_lower.trim_end_matches(".exe")),
            exe_lower.to_string(),
        ));
    }

    None
}

fn scan_ide_processes(
    sys: &System,
    state: &AppState,
    first_seen: &mut HashMap<u32, i64>,
) -> Vec<TaskInput> {
    let now = Local::now().timestamp();
    let mut ide_pids: HashMap<Pid, &'static str> = HashMap::new();
    let mut detected_ides: HashSet<&'static str> = HashSet::new();

    for (pid, proc_) in sys.processes() {
        let exe_lower = proc_.name().to_string_lossy().to_lowercase();
        if let Some(ide_name) = identify_ide_exe(&exe_lower) {
            ide_pids.insert(*pid, ide_name);
            detected_ides.insert(ide_name);
        }
    }

    // Automatically mark running IDEs as online (zero-config!)
    for ide in &detected_ides {
        state.record_heartbeat(HeartbeatInput {
            source_app: (*ide).to_string(),
            project: None,
        });
    }

    if ide_pids.is_empty() {
        first_seen.clear();
        return Vec::new();
    }

    let mut active_pids_now: HashSet<u32> = HashSet::new();
    let mut tasks = Vec::new();

    for (pid, proc_) in sys.processes() {
        // Walk up to 6 parent hops to check if this process belongs to VS Code or IntelliJ IDEA
        let mut owner_ide: Option<&'static str> = None;
        let mut cur_parent = proc_.parent();
        for _ in 0..6 {
            let Some(p) = cur_parent else { break };
            if let Some(&ide) = ide_pids.get(&p) {
                owner_ide = Some(ide);
                break;
            }
            cur_parent = sys.process(p).and_then(|parent_proc| parent_proc.parent());
        }

        let Some(ide_name) = owner_ide else {
            continue;
        };

        let exe_lower = proc_.name().to_string_lossy().to_lowercase();
        let cmd_joined = proc_
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");

        let Some((category, title, detail)) = classify_ide_subprocess(&exe_lower, &cmd_joined) else {
            continue;
        };

        let pid_u32 = pid.as_u32();
        active_pids_now.insert(pid_u32);
        let seen_at = *first_seen.entry(pid_u32).or_insert(now);

        if now - seen_at >= SUBPROCESS_DEBOUNCE_SECS {
            tasks.push(TaskInput {
                id: format!("proc:{}:{}", ide_name, pid_u32),
                category,
                source_app: ide_name.to_string(),
                project: None,
                title,
                detail: Some(detail),
                url: None,
                status: TaskStatus::Running,
                progress: None,
                started_at: Some(seen_at),
            });
        }
    }

    first_seen.retain(|pid, _| active_pids_now.contains(pid));
    tasks
}

/// Local HTTP server on 127.0.0.1:47821 for VS Code & IntelliJ IDEA companion plugins
fn start_local_http_server(app: AppHandle, state: Arc<AppState>) {
    thread::spawn(move || {
        let addr = format!("127.0.0.1:{}", API_PORT);
        let Ok(server) = tiny_http::Server::http(&addr) else {
            return;
        };

        for mut req in server.incoming_requests() {
            let method = req.method().as_str().to_uppercase();
            let url = req.url().to_string();

            let (status, body) = match (method.as_str(), url.as_str()) {
                ("GET", "/health") => (
                    200,
                    r#"{"ok":true,"app":"nekopost","mode":"vscode"}"#.to_string(),
                ),
                ("GET", "/api/snapshot") => {
                    let snap = state.snapshot();
                    (
                        200,
                        serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string()),
                    )
                }
                ("GET", path) if path.starts_with("/api/start") => {
                    let q = parse_query(path);
                    let id = q
                        .get("id")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "cli:hook".to_string());
                    let title = q
                        .get("title")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "AI / 终端任务".to_string());
                    let source_app = q
                        .get("source")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "AI / CLI".to_string());
                    let project = q.get("project").cloned().filter(|s| !s.is_empty());
                    let detail = q.get("detail").cloned().filter(|s| !s.is_empty());
                    let category = match q.get("category").map(|s| s.as_str()) {
                        Some("build") => TaskCategory::Build,
                        Some("test") => TaskCategory::Test,
                        Some("deps") => TaskCategory::Deps,
                        Some("index") => TaskCategory::Index,
                        _ => TaskCategory::Run,
                    };
                    let _ = state.upsert_real_task(TaskInput {
                        id,
                        category,
                        source_app,
                        project,
                        title,
                        detail,
                        url: q.get("url").cloned().filter(|s| !s.is_empty()),
                        status: TaskStatus::Running,
                        progress: None,
                        started_at: None,
                    });
                    emit_snapshot(&app, &state);
                    (200, r#"{"ok":true}"#.to_string())
                }
                ("GET", path) if path.starts_with("/api/done") => {
                    let q = parse_query(path);
                    let id = q
                        .get("id")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "cli:hook".to_string());
                    let failed = q.get("status").map(|s| s == "failed").unwrap_or(false);
                    let title = q
                        .get("title")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "AI / 终端任务".to_string());
                    let source_app = q
                        .get("source")
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "AI / CLI".to_string());
                    let detail = q.get("detail").cloned().filter(|s| !s.is_empty());
                    if let Some(ev) = state.upsert_real_task(TaskInput {
                        id,
                        category: TaskCategory::Run,
                        source_app,
                        project: q.get("project").cloned().filter(|s| !s.is_empty()),
                        title,
                        detail,
                        url: q.get("url").cloned().filter(|s| !s.is_empty()),
                        status: if failed {
                            TaskStatus::Failed
                        } else {
                            TaskStatus::Done
                        },
                        progress: if failed { None } else { Some(100.0) },
                        started_at: None,
                    }) {
                        handle_completion_event(&app, &state, ev);
                    }
                    emit_snapshot(&app, &state);
                    (200, r#"{"ok":true}"#.to_string())
                }
                ("POST", "/api/task") => {
                    let mut raw = String::new();
                    let _ = req.as_reader().read_to_string(&mut raw);
                    match serde_json::from_str::<TaskInput>(&raw) {
                        Ok(input) => {
                            if let Some(ev) = state.upsert_real_task(input) {
                                handle_completion_event(&app, &state, ev);
                            }
                            emit_snapshot(&app, &state);
                            (200, r#"{"ok":true}"#.to_string())
                        }
                        Err(e) => (400, format!(r#"{{"ok":false,"error":"{}"}}"#, e)),
                    }
                }
                ("POST", "/api/heartbeat") => {
                    let mut raw = String::new();
                    let _ = req.as_reader().read_to_string(&mut raw);
                    match serde_json::from_str::<HeartbeatInput>(&raw) {
                        Ok(input) => {
                            state.record_heartbeat(input);
                            emit_snapshot(&app, &state);
                            (200, r#"{"ok":true}"#.to_string())
                        }
                        Err(e) => (400, format!(r#"{{"ok":false,"error":"{}"}}"#, e)),
                    }
                }
                ("DELETE", path) if path.starts_with("/api/task/") => {
                    let raw_id = path
                        .trim_start_matches("/api/task/")
                        .split('?')
                        .next()
                        .unwrap_or("");
                    let id = percent_decode(raw_id);
                    state.remove_real_task(&id);
                    emit_snapshot(&app, &state);
                    (200, r#"{"ok":true}"#.to_string())
                }
                ("POST", "/api/clear-completed") => {
                    state.clear_completed_tasks();
                    emit_snapshot(&app, &state);
                    (200, r#"{"ok":true}"#.to_string())
                }
                ("POST", "/api/show") => {
                    use tauri::Manager;
                    if let Some(main) = app.get_webview_window("main") {
                        let _ = main.unminimize();
                        let _ = main.show();
                        let _ = main.set_focus();
                    }
                    (200, r#"{"ok":true}"#.to_string())
                }
                _ => (404, r#"{"ok":false,"error":"not found"}"#.to_string()),
            };

            let header = tiny_http::Header::from_bytes(
                &b"Content-Type"[..],
                &b"application/json; charset=utf-8"[..],
            )
            .unwrap();
            let resp = tiny_http::Response::from_string(body)
                .with_status_code(status)
                .with_header(header);
            let _ = req.respond(resp);
        }
    });
}

fn parse_query(url: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some((_, qs)) = url.split_once('?') else {
        return map;
    };
    for pair in qs.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = (bytes[i + 1] as char).to_digit(16);
            let h2 = (bytes[i + 2] as char).to_digit(16);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push((a * 16 + b) as u8);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
