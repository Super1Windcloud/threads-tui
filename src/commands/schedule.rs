use crate::config::Config;
use crate::display;
use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScheduledPost {
    id: u64,
    file: String,
    scheduled_at: String,
    created_at: String,
}

fn scheduled_path() -> std::path::PathBuf {
    Config::config_path()
        .parent()
        .unwrap()
        .join("scheduled.json")
}

fn load_scheduled() -> Result<Vec<ScheduledPost>> {
    let path = scheduled_path();
    if !path.exists() {
        return Ok(vec![]);
    }
    let data = fs::read_to_string(&path)?;
    let posts: Vec<ScheduledPost> = serde_json::from_str(&data)?;
    Ok(posts)
}

fn save_scheduled(posts: &[ScheduledPost]) -> Result<()> {
    let path = scheduled_path();
    let data = serde_json::to_string_pretty(posts)?;
    fs::write(&path, data)?;
    Ok(())
}

pub async fn schedule(_config: &Config, file: &str, datetime: &str) -> Result<()> {
    let path = Path::new(file);
    if !path.exists() {
        return Err(AppError::Draft(format!("File not found: {}", file)));
    }

    // Parse the datetime
    let scheduled_time = chrono::NaiveDateTime::parse_from_str(datetime, "%Y-%m-%d %H:%M:%S")
        .map_err(|e| AppError::Draft(format!("Invalid datetime format (use YYYY-MM-DD HH:MM:SS): {}", e)))?;

    let scheduled_utc = scheduled_time.and_utc();
    if scheduled_utc <= chrono::Utc::now() {
        return Err(AppError::Draft("Scheduled time must be in the future".into()));
    }

    let mut posts = load_scheduled()?;
    let next_id = posts.last().map(|p| p.id + 1).unwrap_or(1);

    posts.push(ScheduledPost {
        id: next_id,
        file: file.to_string(),
        scheduled_at: scheduled_utc.to_rfc3339(),
        created_at: chrono::Utc::now().to_rfc3339(),
    });

    save_scheduled(&posts)?;

    let delay = scheduled_utc - chrono::Utc::now();
    display::print_success(&format!(
        "Post scheduled for {} (in {} hours {} minutes)",
        datetime,
        delay.num_hours(),
        delay.num_minutes() % 60
    ));

    Ok(())
}
