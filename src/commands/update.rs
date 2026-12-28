use crate::display;
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::cmp::Ordering;

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

pub async fn run() -> Result<()> {
    if cfg!(target_os = "windows") {
        display::print_error("Self-update is not supported on Windows.");
        println!("  Re-run the install script.");
        return Ok(());
    }

    let current = env!("CARGO_PKG_VERSION");
    let latest_release = fetch_latest_release().await?;
    let latest = latest_release.tag_name.trim_start_matches('v');

    if compare_versions(current, latest) != Ordering::Less {
        display::print_update_up_to_date(&format!("v{}", current));
        return Ok(());
    }

    display::print_update_check(current, latest);

    let confirm = dialoguer::Confirm::new()
        .with_prompt(format!("Upgrade to v{}?", latest))
        .default(false)
        .interact()
        .map_err(|e| AppError::Update(format!("Failed to read input: {}", e)))?;

    if !confirm {
        println!("Update cancelled.");
        return Ok(());
    }

    let artifact = target_artifact()?;
    let asset = latest_release
        .assets
        .iter()
        .find(|a| a.name == artifact)
        .ok_or_else(|| {
            AppError::Update(format!(
                "No binary available for {}. Open an issue at https://github.com/Super1Windcloud/threads-tui/issues",
                artifact
            ))
        })?;

    let install = install_path()?;
    download_and_replace(&asset.browser_download_url, &install).await?;

    display::print_update_success(&format!("v{}", current), &format!("v{}", latest));

    Ok(())
}

async fn fetch_latest_release() -> Result<GithubRelease> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://api.github.com/repos/Super1Windcloud/threads-tui/releases/latest")
        .header(
            "User-Agent",
            format!("threads-cli/{}", env!("CARGO_PKG_VERSION")),
        )
        .send()
        .await
        .map_err(|e| AppError::Update(format!("Network error: {}", e)))?;

    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Err(AppError::Update(
            "GitHub API rate limit exceeded. Try again in a few minutes.".into(),
        ));
    }

    if !response.status().is_success() {
        return Err(AppError::Update(format!(
            "GitHub API returned status {}",
            response.status()
        )));
    }

    response
        .json::<GithubRelease>()
        .await
        .map_err(|e| AppError::Update(format!("Failed to parse release info: {}", e)))
}

fn compare_versions(current: &str, latest: &str) -> Ordering {
    let parse = |v: &str| -> Vec<u32> {
        v.split('.')
            .filter_map(|s| s.parse().ok())
            .collect()
    };

    let cur = parse(current);
    let lat = parse(latest);
    let max_len = cur.len().max(lat.len());

    for i in 0..max_len {
        let c = cur.get(i).copied().unwrap_or(0);
        let l = lat.get(i).copied().unwrap_or(0);
        match c.cmp(&l) {
            Ordering::Equal => continue,
            other => return other,
        }
    }

    Ordering::Equal
}

fn target_artifact() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Ok("threads-cli-linux-amd64"),
        ("linux", "aarch64") => Ok("threads-cli-linux-arm64"),
        ("macos", "x86_64") => Ok("threads-cli-macos-amd64"),
        ("macos", "aarch64") => Ok("threads-cli-macos-arm64"),
        _ => Err(AppError::Update(format!(
            "Unsupported platform: {}-{}. Re-run the install script.",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))),
    }
}

fn install_path() -> Result<std::path::PathBuf> {
    std::env::current_exe()
        .map_err(|e| AppError::Update(format!("Cannot detect current binary path: {}", e)))
}

async fn download_and_replace(url: &str, install_path: &std::path::Path) -> Result<()> {
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .header(
            "User-Agent",
            format!("threads-cli/{}", env!("CARGO_PKG_VERSION")),
        )
        .send()
        .await
        .map_err(|e| AppError::Update(format!("Download failed: {}", e)))?;

    if !response.status().is_success() {
        return Err(AppError::Update(format!(
            "Download failed with status {}",
            response.status()
        )));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| AppError::Update(format!("Failed to read download: {}", e)))?;

    if bytes.is_empty() {
        return Err(AppError::Update("Downloaded file is empty.".into()));
    }

    let tmp = std::env::temp_dir().join("threads-cli-update");
    std::fs::write(&tmp, &bytes)
        .map_err(|e| AppError::Update(format!("Failed to write temp file: {}", e)))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| AppError::Update(format!("Failed to set permissions: {}", e)))?;
    }

    // Atomic rename; fall back to copy + delete for cross-filesystem
    if let Err(e) = std::fs::rename(&tmp, install_path) {
        std::fs::copy(&tmp, install_path).map_err(|e2| {
            AppError::Update(format!("Failed to replace binary: {} (rename: {})", e2, e))
        })?;
        let _ = std::fs::remove_file(&tmp);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    #[test]
    fn test_version_compare_newer() {
        assert_eq!(compare_versions("0.1.0", "0.1.5"), Ordering::Less);
    }

    #[test]
    fn test_version_compare_equal() {
        assert_eq!(compare_versions("0.1.5", "0.1.5"), Ordering::Equal);
    }

    #[test]
    fn test_version_compare_major() {
        assert_eq!(compare_versions("0.9.9", "1.0.0"), Ordering::Less);
    }

    #[test]
    fn test_version_compare_older() {
        assert_eq!(compare_versions("0.2.0", "0.1.5"), Ordering::Greater);
    }

    #[test]
    fn test_version_compare_shorter() {
        assert_eq!(compare_versions("1.0", "1.0.0"), Ordering::Equal);
    }
}
