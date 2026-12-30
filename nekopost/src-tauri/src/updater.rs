use crate::models::UpdateInfo;
use crate::state::APP_VERSION;
use serde_json::Value;
use std::process::Command;
use std::thread;
use std::time::Duration;
use tauri::AppHandle;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const DEFAULT_UPDATE_URL: &str =
    "https://api.github.com/repos/sunshineBoy-code/nekopost/releases/latest";

pub const EMBEDDED_CHANGELOG: &str = include_str!("../../CHANGELOG.md");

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
        &format!("User-Agent: ProgressTown/{}", APP_VERSION),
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

    // GitHub API error (e.g. private repo or no release published yet)
    if let Some(msg) = json.get("message").and_then(|v| v.as_str()) {
        if json.get("tag_name").is_none() && json.get("version").is_none() {
            return Err(format!(
                "暂未获取到公开的新版本（{}）。如仓库为私有，请在设置中配置自定义更新源 JSON 地址。",
                msg
            ));
        }
    }

    // Format 1: GitHub Releases API (`tag_name`, `body`, `assets`)
    // Format 2: Custom latest.json (`version`, `changelog` / `notes`, `downloadUrl` / `url`)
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
    // 1. Custom latest.json explicit downloadUrl
    if let Some(url) = json.get("downloadUrl").and_then(|v| v.as_str()) {
        if !url.trim().is_empty() {
            return Some(url.to_string());
        }
    }

    // 2. GitHub Releases API assets (prefer NSIS setup .exe, then any .exe, then .msi)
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

    // 3. Custom latest.json `url` ONLY if this is NOT a GitHub Releases API payload
    if json.get("tag_name").is_none() {
        if let Some(url) = json.get("url").and_then(|v| v.as_str()) {
            if !url.trim().is_empty() {
                return Some(url.to_string());
            }
        }
    }

    // 4. Fallback to GitHub Release web page (never the raw api.github.com JSON url)
    json.get("html_url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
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
    let target = std::env::temp_dir().join(format!("ProgressTown-Update-Setup.{}", ext));
    let target_str = target.to_string_lossy().to_string();

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "--fail",
        "-m",
        "180",
        "-o",
        &target_str,
        url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("下载安装包失败：{}", e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "下载安装包失败，请检查网络连接".to_string()
        } else {
            format!("下载安装包失败：{}", err)
        });
    }

    if ext == "msi" {
        Command::new("msiexec.exe")
            .args(["/i", &target_str])
            .spawn()
            .map_err(|e| format!("无法启动安装程序：{}", e))?;
    } else {
        Command::new(&target)
            .spawn()
            .map_err(|e| format!("无法启动安装程序：{}", e))?;
    }

    // Exit current instance briefly after launching installer so files can be replaced cleanly
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(600));
        app.exit(0);
    });

    Ok("安装包已下载并启动，软件将自动退出以完成更新".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("0.0.1", "0.0.2"));
        assert!(is_newer_version("0.0.1", "v0.1.0"));
        assert!(is_newer_version("0.9.9", "1.0.0"));
        assert!(!is_newer_version("0.0.2", "0.0.2"));
        assert!(!is_newer_version("0.0.2", "0.0.1"));
        assert!(!is_newer_version("1.0.0", "0.9.9"));
    }

    #[test]
    fn test_github_release_picks_setup_asset_not_api_url() {
        let gh_json: Value = serde_json::json!({
            "url": "https://api.github.com/repos/sunshineBoy-code/nekopost/releases/503492845",
            "html_url": "https://github.com/sunshineBoy-code/nekopost/releases/tag/v0.0.2",
            "tag_name": "v0.0.2",
            "assets": [
                {
                    "name": "NekoPost_v0.0.2_portable.exe",
                    "browser_download_url": "https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.2/NekoPost_v0.0.2_portable.exe"
                },
                {
                    "name": "NekoPost_v0.0.2_x64-setup.exe",
                    "browser_download_url": "https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.2/NekoPost_v0.0.2_x64-setup.exe"
                }
            ]
        });
        assert_eq!(
            extract_download_url(&gh_json).as_deref(),
            Some("https://github.com/sunshineBoy-code/nekopost/releases/download/v0.0.2/NekoPost_v0.0.2_x64-setup.exe")
        );
    }
}
