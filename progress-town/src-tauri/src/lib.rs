mod adapters;
mod models;
mod state;
mod updater;

use models::{AppSettings, AppSnapshot, TaskInput, UpdateInfo};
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
async fn test_webhook(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        adapters::send_webhook_sync(&url, "测试推送通知", "码猫驿站")
    })
    .await
    .map_err(|e| format!("发送失败：{}", e))?
}

#[tauri::command]
async fn check_update(state: State<'_, Arc<AppState>>, custom_url: Option<String>) -> Result<UpdateInfo, String> {
    let url = custom_url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| state.snapshot().settings.update_url);
    tauri::async_runtime::spawn_blocking(move || updater::check_for_updates(&url))
        .await
        .map_err(|e| format!("检查更新失败：{}", e))?
}

#[tauri::command]
async fn install_update(app: AppHandle, download_url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        updater::download_and_install_update(app, &download_url)
    })
    .await
    .map_err(|e| format!("安装更新失败：{}", e))?
}

const VSCODE_EXT_PKG: &str = include_str!("../../vscode-extension/package.json");
const VSCODE_EXT_JS: &str = include_str!("../../vscode-extension/extension.js");
const VSCODE_EXT_README: &str = include_str!("../../vscode-extension/README.md");

#[tauri::command]
fn get_changelog() -> String {
    updater::EMBEDDED_CHANGELOG.to_string()
}

#[tauri::command]
fn install_vscode_extension() -> Result<String, String> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "无法定位用户主目录".to_string())?;
    let ext_dir = std::path::PathBuf::from(home)
        .join(".vscode")
        .join("extensions")
        .join(format!("progress-town-vscode-{}", state::APP_VERSION));
    std::fs::create_dir_all(&ext_dir).map_err(|e| format!("创建扩展目录失败：{}", e))?;
    std::fs::write(ext_dir.join("package.json"), VSCODE_EXT_PKG)
        .map_err(|e| format!("写入 package.json 失败：{}", e))?;
    std::fs::write(ext_dir.join("extension.js"), VSCODE_EXT_JS)
        .map_err(|e| format!("写入 extension.js 失败：{}", e))?;
    std::fs::write(ext_dir.join("README.md"), VSCODE_EXT_README)
        .map_err(|e| format!("写入 README.md 失败：{}", e))?;
    Ok("VS Code 增强扩展已安装，重启 VS Code 后即可享受精确百分比与终端捕获！".to_string())
}

#[tauri::command]
fn trigger_system_sleep() {
    #[cfg(windows)]
    {
        unsafe {
            windows_sys::Win32::System::Power::SetSuspendState(0, 0, 0);
        }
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

fn anchor_mini_position(app: &AppHandle, state: &AppState) {
    let Some(mini) = app.get_webview_window("mini") else {
        return;
    };

    // Restore user's previously dragged position if available and reasonable
    let (saved_x, saved_y) = state.mini_position();
    if let (Some(x), Some(y)) = (saved_x, saved_y) {
        if x > -4000 && x < 10000 && y > -2000 && y < 6000 {
            let _ = mini.set_position(PhysicalPosition::new(x, y));
            return;
        }
    }

    // Otherwise align precisely to Windows work area (excluding taskbar) via SPI_GETWORKAREA
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut rect as *mut RECT as *mut _,
                0,
            )
        };
        if ok != 0 && rect.right > rect.left && rect.bottom > rect.top {
            let scale = mini
                .current_monitor()
                .ok()
                .flatten()
                .map(|m| m.scale_factor())
                .unwrap_or(1.0);
            let win_w = (440.0 * scale) as i32;
            let win_h = (236.0 * scale) as i32;
            let margin = (14.0 * scale) as i32;
            let x = rect.right - win_w - margin;
            let y = rect.bottom - win_h - margin;
            let _ = mini.set_position(PhysicalPosition::new(x, y));
            return;
        }
    }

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

#[tauri::command]
fn switch_to_mini(app: AppHandle, state: State<'_, Arc<AppState>>) {
    anchor_mini_position(&app, &state);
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
            let show_i = MenuItem::with_id(app, "show_main", "打开码猫驿站", true, None::<&str>)?;
            let mini_i = MenuItem::with_id(app, "show_mini", "切换迷你模式", true, None::<&str>)?;
            let mute_i = MenuItem::with_id(app, "toggle_mute", "切换提示音（开/关）", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &mini_i, &mute_i, &quit_i])?;

            let tray_state = app_state.clone();
            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&menu)
                .tooltip("码猫驿站")
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show_main" => switch_to_main(app.clone()),
                    "show_mini" => {
                        anchor_mini_position(app, &tray_state);
                        if let Some(mini) = app.get_webview_window("mini") {
                            let _ = mini.show();
                            let _ = mini.set_focus();
                        }
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.hide();
                        }
                    }
                    "toggle_mute" => {
                        let _ = tray_state.toggle_sound();
                        let snap = tray_state.snapshot();
                        let _ = app.emit("state-updated", snap);
                    }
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

            // Remember mini window position when user drags it
            if let Some(mini_win) = app.get_webview_window("mini") {
                let pos_state = app_state.clone();
                let mini_handle = mini_win.clone();
                mini_win.on_window_event(move |ev| {
                    if let tauri::WindowEvent::Moved(pos) = ev {
                        if mini_handle.is_visible().unwrap_or(false) {
                            pos_state.save_mini_position(pos.x, pos.y);
                        }
                    }
                });
            }

            // Start background workers (CPU/RAM + IDE process detector + TTL + Local HTTP API)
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
            check_update,
            install_update,
            get_changelog,
            install_vscode_extension,
            trigger_system_sleep,
            switch_to_mini,
            switch_to_main,
            minimize_main,
            toggle_maximize_main,
            hide_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 进度小镇");
}
