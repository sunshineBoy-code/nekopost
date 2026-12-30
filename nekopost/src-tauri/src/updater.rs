use crate::models::{UpdateInfo, UpdateProgressEvent};
use crate::state::APP_VERSION;
use serde_json::Value;
use std::fs;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const DEFAULT_UPDATE_URL: &str =
    "https://api.github.com/repos/sunshineBoy-code/nekopost/releases/latest";

pub const EMBEDDED_CHANGELOG: &str = include_str!("../../CHANGELOG.md");

const CN_MIRROR_PREFIXES: &[&str] = &["https://ghfast.top/", "https://gh-proxy.com/"];

fn parse_semver(ver: &str) -> (u32, u32, u32) {
    let clean = ver.trim().trim_start_matches(['v', 'V']);
    let base = clean.split('-').next().unwrap_or(clean);
    let mut parts = base.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

pub fn check_for_updates(custom_url: &str) -> Result<UpdateInfo, String> {
    let url = if custom_url.trim().is_empty() {
        DEFAULT_UPDATE_URL
    } else {
        custom_url.trim()
    };

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("更新源地址需以 http:// 或 https:// 开头".to_string());
    }

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "-m",
        "12",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        &format!("User-Agent: NekoPost/{}", APP_VERSION),
        url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("无法发起更新检查请求：{}", e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "连接更新服务器失败，请检查网络".to_string()
        } else {
            format!("连接更新服务器失败：{}", err)
        });
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let json: Value = serde_json::from_str(&raw)
        .map_err(|_| "更新源返回的不是有效的 JSON 格式".to_string())?;

    if let Some(msg) = json.get("message").and_then(|v| v.as_str()) {
        if json.get("tag_name").is_none() && json.get("version").is_none() {
            return Err(format!("暂未获取到公开的新版本（{}）", msg));
        }
    }

    let latest_raw = json
        .get("tag_name")
        .or_else(|| json.get("version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| "更新源 JSON 中缺少版本号字段（tag_name / version）".to_string())?;

    let latest_version = latest_raw.trim().trim_start_matches(['v', 'V']).to_string();
    let has_update = is_newer_version(APP_VERSION, &latest_version);

    let release_name = json
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("v{}", latest_version));

    let changelog = json
        .get("changelog")
        .or_else(|| json.get("notes"))
        .or_else(|| json.get("body"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "本次更新包含功能优化与问题修复。".to_string());

    let published_at = json
        .get("published_at")
        .or_else(|| json.get("publishedAt"))
        .or_else(|| json.get("date"))
        .and_then(|v| v.as_str())
        .map(|s| s.chars().take(10).collect::<String>());

    let download_url = extract_download_url(&json);

    Ok(UpdateInfo {
        current_version: APP_VERSION.to_string(),
        latest_version,
        has_update,
        release_name,
        changelog,
        download_url,
        published_at,
    })
}

fn extract_download_url(json: &Value) -> Option<String> {
    if let Some(url) = json.get("downloadUrl").and_then(|v| v.as_str()) {
        if !url.trim().is_empty() {
            return Some(url.to_string());
        }
    }

    if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
        let find_asset = |predicate: &dyn Fn(&str) -> bool| -> Option<String> {
            assets.iter().find_map(|a| {
                let name = a.get("name")?.as_str()?.to_lowercase();
                let label = a
                    .get("label")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                if predicate(&name) || predicate(&label) {
                    a.get("browser_download_url")?
                        .as_str()
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        };
        if let Some(u) = find_asset(&|n| n.ends_with(".exe") && n.contains("setup"))
            .or_else(|| find_asset(&|n| n.ends_with(".exe")))
            .or_else(|| find_asset(&|n| n.ends_with(".msi")))
        {
            return Some(u);
        }
    }

    if json.get("tag_name").is_none() {
        if let Some(url) = json.get("url").and_then(|v| v.as_str()) {
            if !url.trim().is_empty() {
                return Some(url.to_string());
            }
        }
    }

    json.get("html_url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn build_candidate_urls(primary: &str) -> Vec<(String, &'static str)> {
    let mut candidates = vec![(primary.to_string(), "正在从 GitHub 下载安装包...")];
    if primary.starts_with("https://github.com/") {
        for (idx, prefix) in CN_MIRROR_PREFIXES.iter().enumerate() {
            let label = if idx == 0 {
                "直连较慢，正在切换国内加速通道 1..."
            } else {
                "正在切换国内加速通道 2..."
            };
            candidates.push((format!("{}{}", prefix, primary), label));
        }
    }
    candidates
}

fn probe_content_length(url: &str) -> u64 {
    let mut cmd = Command::new("curl.exe");
    cmd.args(["-sSLI", "--connect-timeout", "6", "-m", "10", url]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(out) = cmd.output() else { return 0 };
    if !out.status.success() {
        return 0;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut last_len = 0u64;
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("content-length:") {
            if let Ok(n) = rest.trim().parse::<u64>() {
                if n > 0 {
                    last_len = n;
                }
            }
        }
    }
    last_len
}

fn download_with_progress(
    app: &AppHandle,
    url: &str,
    target_path: &std::path::Path,
    status_label: &str,
) -> Result<(), String> {
    let _ = fs::remove_file(target_path);
    let total_bytes = probe_content_length(url);

    let _ = app.emit(
        "update-download-progress",
        UpdateProgressEvent {
            percent: if total_bytes > 0 { Some(0) } else { None },
            downloaded_bytes: 0,
            total_bytes,
            message: status_label.to_string(),
        },
    );

    let target_str = target_path.to_string_lossy().to_string();
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "--fail",
        "--connect-timeout",
        "10",
        "--max-time",
        "180",
        "-o",
        &target_str,
        url,
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("无法启动下载进程：{}", e))?;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    let final_size = fs::metadata(target_path).map(|m| m.len()).unwrap_or(0);
                    if final_size < 100_000 {
                        let _ = fs::remove_file(target_path);
                        return Err("下载文件不完整".to_string());
                    }
                    let _ = app.emit(
                        "update-download-progress",
                        UpdateProgressEvent {
                            percent: Some(100),
                            downloaded_bytes: final_size,
                            total_bytes: total_bytes.max(final_size),
                            message: "下载完成，正在静默安装并重启...".to_string(),
                        },
                    );
                    return Ok(());
                } else {
                    let _ = fs::remove_file(target_path);
                    return Err("下载通道连接失败".to_string());
                }
            }
            Ok(None) => {
                let cur = fs::metadata(target_path).map(|m| m.len()).unwrap_or(0);
                let pct = if total_bytes > 0 {
                    Some(((cur as f64 / total_bytes as f64) * 100.0).min(99.0) as u32)
                } else {
                    None
                };
                let _ = app.emit(
                    "update-download-progress",
                    UpdateProgressEvent {
                        percent: pct,
                        downloaded_bytes: cur,
                        total_bytes,
                        message: status_label.to_string(),
                    },
                );
                thread::sleep(Duration::from_millis(220));
            }
            Err(e) => {
                let _ = fs::remove_file(target_path);
                return Err(format!("监控下载进程失败：{}", e));
            }
        }
    }
}

pub fn download_and_install_update(app: AppHandle, download_url: &str) -> Result<String, String> {
    let url = download_url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("无效的下载地址".to_string());
    }

    let lower = url.to_lowercase();
    let is_installer = lower.contains(".exe") || lower.contains(".msi");

    if !is_installer {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = Command::new("cmd.exe")
                .args(["/C", "start", "", url])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        return Ok("已在浏览器中打开下载页面".to_string());
    }

    let ext = if lower.contains(".msi") { "msi" } else { "exe" };
    let target = std::env::temp_dir().join(format!("NekoPost-Update-Setup.{}", ext));

    let candidates = build_candidate_urls(url);
    let mut last_err = "下载安装包失败，请检查网络连接".to_string();
    let mut downloaded = false;

    for (cand_url, label) in candidates {
        match download_with_progress(&app, &cand_url, &target, label) {
            Ok(()) => {
                downloaded = true;
                break;
            }
            Err(e) => {
                last_err = e;
            }
        }
    }

    if !downloaded {
        return Err(last_err);
    }

    let target_str = target.to_string_lossy().to_string();
    let current_exe = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().to_string());

    if ext == "msi" {
        Command::new("msiexec.exe")
            .args(["/i", &target_str, "/passive"])
            .spawn()
            .map_err(|e| format!("无法启动安装程序：{}", e))?;
    } else if lower.contains("setup") {
        // Silent NSIS upgrade (/S) followed by automatic relaunch of the newly installed exe
        // (resolved from Start Menu shortcut so updating from a portable exe still launches the installed new version)
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let esc_ps = |s: &str| s.replace('\'', "''");
            let fallback = current_exe.as_deref().unwrap_or("");
            let ps_script = format!(
                "Start-Sleep -Milliseconds 1200; \
                 Start-Process -FilePath '{}' -ArgumentList '/S' -Wait; \
                 $target = '{}'; \
                 $lnk = Join-Path $env:APPDATA 'Microsoft\\Windows\\Start Menu\\Programs\\码猫驿站.lnk'; \
                 if (Test-Path $lnk) {{ try {{ $t = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk).TargetPath; if ($t -and (Test-Path $t)) {{ $target = $t }} }} catch {{}} }}; \
                 if ($target -and (Test-Path $target)) {{ Start-Process -FilePath $target }}",
                esc_ps(&target_str),
                esc_ps(fallback)
            );
            Command::new("powershell.exe")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| format!("无法启动静默更新：{}", e))?;
        }
    } else {
        Command::new(&target)
            .spawn()
            .map_err(|e| format!("无法启动安装程序：{}", e))?;
    }

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(450));
        app.exit(0);
    });

    Ok("更新包已下载，正在静默安装并自动重启新版...".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("0.0.1", "0.0.2"));
        assert!(is_newer_version("0.0.2", "v0.0.3"));
        assert!(is_newer_version("0.9.9", "1.0.0"));
        assert!(!is_newer_version("0.0.3", "0.0.3"));
        assert!(!is_newer_version("0.0.3", "0.0.2"));
        assert!(!is_newer_version("1.0.0", "0.9.9"));
    }

    #[test]
    fn test_github_release_picks_setup_asset_not_api_url() {
        let gh_json: Value = serde_json::json!({
            "url": "https://api.github.com/repos/sunshineBoy-code/nekopost/releases/503492845",
            "html_url": "https://github.com/sunshineBoy-code/nekopost/releases/tag/v0.0.3",
            "tag_name": "v0.0.3",
            "assets": [
                {
                    "name": "NekoPost_v0.0.3_portable.exe",
                    "browser_download_url": "https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.3/NekoPost_v0.0.3_portable.exe"
                },
                {
                    "name": "NekoPost_v0.0.3_x64-setup.exe",
                    "browser_download_url": "https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.3/NekoPost_v0.0.3_x64-setup.exe"
                }
            ]
        });
        assert_eq!(
            extract_download_url(&gh_json).as_deref(),
            Some("https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.3/NekoPost_v0.0.3_x64-setup.exe")
        );
    }

    #[test]
    fn test_cn_mirror_fallback_urls() {
        let cands = build_candidate_urls("https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.3/NekoPost_v0.0.3_x64-setup.exe");
        assert_eq!(cands.len(), 3);
        assert!(cands[1].0.starts_with("https://ghfast.top/https://github.com/"));
    }
}
