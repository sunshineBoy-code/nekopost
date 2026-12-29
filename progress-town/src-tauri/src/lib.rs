mod adapters;
mod models;
mod state;

use models::{AppSettings, AppSnapshot, TaskInput};
use state::AppState;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};

#[tauri::command]
fn get_snapshot(state: State<'_, Arc<AppState>>) -> AppSnapshot {
    state.snapshot()
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: AppSettings,
) -> AppSnapshot {
    apply_windows_autostart(settings.auto_start);
    state.update_settings(settings);
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

#[tauri::command]
fn upsert_task(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    task: TaskInput,
) -> AppSnapshot {
    if let Some(ev) = state.upsert_real_task(task) {
        adapters::handle_completion_event(&app, &state, ev);
    }
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

#[tauri::command]
fn test_webhook(url: String) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || (!trimmed.starts_with("http://") && !trimmed.starts_with("https://")) {
        return Err("请输入以 http:// 或 https:// 开头的有效 Webhook 地址".to_string());
    }
    adapters::fire_webhook_async(
        trimmed.to_string(),
        "测试推送通知".to_string(),
        "进度小镇".to_string(),
    );
    Ok("已发送测试通知".to_string())
}

#[tauri::command]
fn trigger_system_sleep() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32.exe")
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .creation_flags(0x08000000)
            .spawn();
    }
}

fn apply_windows_autostart(enabled: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        const VALUE_NAME: &str = "ProgressTown";
        if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let exe_str = format!("\"{}\"", exe.display());
                let _ = std::process::Command::new("reg.exe")
                    .args(["add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", &exe_str, "/f"])
                    .creation_flags(0x08000000)
                    .output();
            }
        } else {
            let _ = std::process::Command::new("reg.exe")
                .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
                .creation_flags(0x08000000)
                .output();
        }
    }
}

#[tauri::command]
fn remove_task(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
) -> AppSnapshot {
    state.remove_real_task(&id);
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

#[tauri::command]
fn clear_completed_tasks(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppSnapshot {
    state.clear_completed_tasks();
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

#[tauri::command]
fn set_demo_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    enabled: bool,
) -> AppSnapshot {
    state.set_demo_mode(enabled);
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

#[tauri::command]
fn set_demo_all_done(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    all_done: bool,
) -> AppSnapshot {
    state.set_demo_all_done(all_done);
    let snap = state.snapshot();
    let _ = app.emit("state-updated", snap.clone());
    snap
}

fn anchor_mini_bottom_right(app: &AppHandle) {
    if let Some(mini) = app.get_webview_window("mini") {
        if let Ok(Some(monitor)) = mini.current_monitor() {
            let scale = monitor.scale_factor();
            let mon_pos = monitor.position();
            let mon_size = monitor.size();
            let win_w = (440.0 * scale) as i32;
            let win_h = (236.0 * scale) as i32;
            let margin_x = (16.0 * scale) as i32;
            let taskbar_h = (56.0 * scale) as i32;
            let x = mon_pos.x + mon_size.width as i32 - win_w - margin_x;
            let y = mon_pos.y + mon_size.height as i32 - win_h - taskbar_h;
            let _ = mini.set_position(PhysicalPosition::new(x, y));
        }
    }
}

#[tauri::command]
fn switch_to_mini(app: AppHandle) {
    anchor_mini_bottom_right(&app);
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.show();
        let _ = mini.set_focus();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
}

#[tauri::command]
fn switch_to_main(app: AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.hide();
    }
}

#[tauri::command]
fn minimize_main(app: AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.minimize();
    }
}

#[tauri::command]
fn toggle_maximize_main(app: AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        if main.is_maximized().unwrap_or(false) {
            let _ = main.unmaximize();
        } else {
            let _ = main.maximize();
        }
    }
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
}

fn check_and_wake_existing_instance() -> bool {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    let addr: SocketAddr = ([127, 0, 0, 1], state::API_PORT).into();
    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) {
        let _ = stream.write_all(
            b"POST /api/show HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        return true;
    }
    false
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if check_and_wake_existing_instance() {
        return;
    }

    let app_state = Arc::new(AppState::new());

    tauri::Builder::default()
        .manage(app_state.clone())
        .setup(move |app| {
            // System tray setup
            let show_i = MenuItem::with_id(app, "show_main", "打开进度小镇", true, None::<&str>)?;
            let mini_i = MenuItem::with_id(app, "show_mini", "切换迷你模式", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &mini_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("进度小镇")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show_main" => switch_to_main(app.clone()),
                    "show_mini" => switch_to_mini(app.clone()),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        switch_to_main(tray.app_handle().clone());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;

            // Start background workers (CPU/RAM + Steam + Win32 + Local HTTP API)
            adapters::start_background_workers(app.handle().clone(), app_state.clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            update_settings,
            upsert_task,
            remove_task,
            clear_completed_tasks,
            test_webhook,
            trigger_system_sleep,
            set_demo_mode,
            set_demo_all_done,
            switch_to_mini,
            switch_to_main,
            minimize_main,
            toggle_maximize_main,
            hide_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 进度小镇");
}
