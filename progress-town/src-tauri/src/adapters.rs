use crate::models::{CompletionAction, TaskCategory, TaskCompletedEvent, TaskInput, TaskStatus};
use crate::state::{AppState, API_PORT};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use sysinfo::System;
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn fire_webhook_async(url: String, title: String, source_app: String) {
    let trimmed = url.trim().to_string();
    if trimmed.is_empty() || (!trimmed.starts_with("http://") && !trimmed.starts_with("https://")) {
        return;
    }
    thread::spawn(move || {
        // Universal JSON body compatible with Feishu / DingTalk / WeCom / custom webhooks
        let msg = format!("🎉 进度小镇：{}（{}）已完成！", title, source_app);
        let payload = serde_json::json!({
            "msg_type": "text",
            "msgtype": "text",
            "content": { "text": msg },
            "text": { "content": msg },
            "title": "进度小镇 · 任务完成",
            "desp": msg,
        })
        .to_string();

        let mut cmd = Command::new("curl.exe");
        cmd.args([
            "-sS",
            "-m",
            "8",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload,
            &trimmed,
        ]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let _ = cmd.output();
    });
}

pub fn handle_completion_event(app: &AppHandle, state: &AppState, ev: TaskCompletedEvent) {
    let _ = app.emit("task-completed", ev.clone());
    let (action, webhook_url) = state.webhook_config();
    if action == CompletionAction::Webhook && !webhook_url.trim().is_empty() {
        fire_webhook_async(webhook_url, ev.title, ev.source_app);
    }
}

pub fn start_background_workers(app: AppHandle, state: Arc<AppState>) {
    start_system_and_adapters_worker(app.clone(), state.clone());
    start_local_http_server(app, state);
}

fn emit_snapshot(app: &AppHandle, state: &AppState) {
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap);
}

/// Lightweight 2-second loop for CPU/RAM + Steam ACF + Whitelisted Win32 windows
fn start_system_and_adapters_worker(app: AppHandle, state: Arc<AppState>) {
    thread::spawn(move || {
        let mut sys = System::new();
        loop {
            sys.refresh_cpu_usage();
            sys.refresh_memory();

            let cpu = sys.global_cpu_usage().round().clamp(0.0, 100.0) as u32;
            let total_mem = sys.total_memory().max(1);
            let used_mem = sys.used_memory();
            let mem = ((used_mem as f64 / total_mem as f64) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u32;
            state.update_stats(cpu, mem);

            // 1. Steam download adapter
            let steam_tasks = scan_steam_downloads();
            for ev in state.sync_adapter_tasks("steam:", steam_tasks) {
                handle_completion_event(&app, &state, ev);
            }

            // 2. Whitelisted Windows window adapter (7-Zip / WinRAR / Explorer Copy / MSI)
            let win_tasks = scan_whitelisted_windows();
            for ev in state.sync_adapter_tasks("win:", win_tasks) {
                handle_completion_event(&app, &state, ev);
            }

            emit_snapshot(&app, &state);
            thread::sleep(Duration::from_secs(2));
        }
    });
}

/// Local HTTP server on 127.0.0.1:47821 for IDE plugins (VS Code / IDEA) and CLI scripts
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
                ("GET", "/health") => (200, r#"{"ok":true,"app":"progress-town"}"#.to_string()),
                ("GET", "/api/snapshot") => {
                    let snap = state.snapshot();
                    (
                        200,
                        serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string()),
                    )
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
                ("DELETE", path) if path.starts_with("/api/task/") => {
                    let id = path.trim_start_matches("/api/task/");
                    state.remove_real_task(id);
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

// ============================================================================
// Adapter 1: Steam Download Progress (reads steamapps/appmanifest_*.acf)
// ============================================================================

fn collect_steam_library_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let candidates = [
        PathBuf::from(r"C:\Program Files (x86)\Steam"),
        PathBuf::from(r"C:\Program Files\Steam"),
        PathBuf::from(r"D:\Steam"),
        PathBuf::from(r"D:\SteamLibrary"),
        PathBuf::from(r"E:\SteamLibrary"),
    ];

    for base in &candidates {
        let steamapps = base.join("steamapps");
        if steamapps.is_dir() {
            if !dirs.contains(&steamapps) {
                dirs.push(steamapps.clone());
            }
            let vdf = steamapps.join("libraryfolders.vdf");
            if let Ok(content) = fs::read_to_string(&vdf) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("\"path\"") {
                        let parts: Vec<&str> = trimmed.split('"').collect();
                        if parts.len() >= 4 {
                            let lib_path = parts[3].replace("\\\\", "\\");
                            let lib_steamapps = PathBuf::from(lib_path).join("steamapps");
                            if lib_steamapps.is_dir() && !dirs.contains(&lib_steamapps) {
                                dirs.push(lib_steamapps);
                            }
                        }
                    }
                }
            }
        }
    }
    dirs
}

fn parse_acf_value(content: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(&needle) {
            let parts: Vec<&str> = trimmed.split('"').collect();
            if parts.len() >= 4 {
                return Some(parts[3].to_string());
            }
        }
    }
    None
}

fn scan_steam_downloads() -> Vec<TaskInput> {
    let mut out = Vec::new();
    for dir in collect_steam_library_dirs() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };

            let state_flags: u32 = parse_acf_value(&content, "StateFlags")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let bytes_total: u64 = parse_acf_value(&content, "BytesToDownload")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let bytes_done: u64 = parse_acf_value(&content, "BytesDownloaded")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);

            // StateFlags bit 1024 = UpdateRunning, 2 = UpdateRequired, 16 = UpdatePaused
            let is_downloading = (state_flags & 1024) != 0 && bytes_total > 0 && bytes_done < bytes_total;
            if is_downloading {
                let appid = parse_acf_value(&content, "appid").unwrap_or_else(|| fname.to_string());
                let name = parse_acf_value(&content, "name").unwrap_or_else(|| "下载游戏".to_string());
                let pct = ((bytes_done as f64 / bytes_total as f64) * 100.0).clamp(0.0, 99.9) as f32;
                out.push(TaskInput {
                    id: format!("steam:{}", appid),
                    category: TaskCategory::DownloadGame,
                    source_app: "Steam".to_string(),
                    title: format!("下载 {}", name),
                    status: TaskStatus::Running,
                    progress: Some(pct),
                });
            }
        }
    }
    out
}

// ============================================================================
// Adapter 2: Whitelisted Win32 Window Scanner (Zero Deep UIA Traversal)
// ============================================================================

fn extract_percent(title: &str) -> Option<f32> {
    let bytes = title.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'%' && i > 0 {
            let mut start = i;
            while start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b'.') {
                start -= 1;
            }
            if start < i {
                if let Ok(val) = title[start..i].parse::<f32>() {
                    if (0.0..=100.0).contains(&val) {
                        return Some(val);
                    }
                }
            }
        }
    }
    None
}

#[cfg(windows)]
fn scan_whitelisted_windows() -> Vec<TaskInput> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
        IsWindowVisible,
    };

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 || len > 512 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if copied <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..copied as usize]);

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }

        let proc_handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_handle.is_null() {
            return 1;
        }
        let mut path_buf = vec![0u16; 512];
        let mut path_len = path_buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_handle, 0, path_buf.as_mut_ptr(), &mut path_len);
        windows_sys::Win32::Foundation::CloseHandle(proc_handle);
        if ok == 0 {
            return 1;
        }

        let exe_path = String::from_utf16_lossy(&path_buf[..path_len as usize]);
        let exe_name = Path::new(&exe_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let results = &mut *(lparam as *mut Vec<TaskInput>);

        match exe_name.as_str() {
            "7zg.exe" | "winrar.exe" | "bandizip.exe" => {
                if let Some(pct) = extract_percent(&title) {
                    results.push(TaskInput {
                        id: format!("win:extract:{}", pid),
                        category: TaskCategory::ExtractFile,
                        source_app: exe_name.trim_end_matches(".exe").to_string(),
                        title: "解压文件".to_string(),
                        status: TaskStatus::Running,
                        progress: Some(pct),
                    });
                }
            }
            "explorer.exe" => {
                if (title.contains("已完成") || title.contains("complete"))
                    && extract_percent(&title).is_some()
                {
                    results.push(TaskInput {
                        id: format!("win:copy:{}", hwnd as usize),
                        category: TaskCategory::BackupPhoto,
                        source_app: "资源管理器".to_string(),
                        title: "文件传输".to_string(),
                        status: TaskStatus::Running,
                        progress: extract_percent(&title),
                    });
                }
            }
            "msiexec.exe" => {
                results.push(TaskInput {
                    id: format!("win:install:{}", pid),
                    category: TaskCategory::InstallApp,
                    source_app: "Windows Installer".to_string(),
                    title: "安装软件".to_string(),
                    status: TaskStatus::Running,
                    progress: None,
                });
            }
            _ => {}
        }

        1
    }

    let mut results: Vec<TaskInput> = Vec::new();
    unsafe {
        EnumWindows(Some(enum_cb), (&mut results as *mut Vec<TaskInput>) as LPARAM);
    }
    results
}

#[cfg(not(windows))]
fn scan_whitelisted_windows() -> Vec<TaskInput> {
    Vec::new()
}
