use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

static CONFIG_DIR_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

pub fn set_config_dir(dir: PathBuf) -> Result<()> {
    CONFIG_DIR_OVERRIDE
        .set(dir)
        .map_err(|_| anyhow::anyhow!("Config directory already set"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub user_id: Option<String>,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at: Option<String>,
    pub app_id: Option<String>,
    pub app_secret: Option<String>,
    pub drafts_dir: Option<String>,
    pub archive_dir: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        let base = config_dir();
        let drafts = base.join("drafts");
        let archive = base.join("archive");
        Self {
            user_id: None,
            access_token: None,
            refresh_token: None,
            expires_at: None,
            app_id: None,
            app_secret: None,
            drafts_dir: Some(drafts.to_string_lossy().into()),
            archive_dir: Some(archive.to_string_lossy().into()),
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        config_dir().join("config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read_to_string(&path)?;
        let mut config: Config = serde_json::from_str(&data)?;
        if config.drafts_dir.is_none() {
            config.drafts_dir = Self::default().drafts_dir;
        }
        if config.archive_dir.is_none() {
            config.archive_dir = Self::default().archive_dir;
        }
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let path = Self::config_path();
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&path, &data)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        }

        Ok(())
    }

    pub fn clear_tokens(&mut self) {
        self.user_id = None;
        self.access_token = None;
        self.refresh_token = None;
        self.expires_at = None;
    }

    pub fn is_authenticated(&self) -> bool {
        self.access_token.is_some() && self.user_id.is_some()
    }

    pub fn drafts_dir(&self) -> PathBuf {
        self.drafts_dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| config_dir().join("drafts"))
    }

    pub fn archive_dir(&self) -> PathBuf {
        self.archive_dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| config_dir().join("archive"))
    }

    /// Returns (user_id, access_token) or a clear error if not authenticated.
    pub fn require_auth(&self) -> crate::error::Result<(&str, &str)> {
        match (&self.user_id, &self.access_token) {
            (Some(uid), Some(token)) => Ok((uid, token)),
            _ => Err(crate::error::AppError::Auth(
                "Not authenticated. Run: threads-cli auth login".into(),
            )),
        }
    }
}

fn config_dir() -> PathBuf {
    if let Some(dir) = CONFIG_DIR_OVERRIDE.get() {
        return dir.clone();
    }
    std::env::var("THREADS_CLI_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            dirs::home_dir()
                .expect("Could not find home directory")
                .join(".threads-cli")
        })
}
