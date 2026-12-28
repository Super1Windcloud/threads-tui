use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("{message}")]
    Api { message: String },

    #[error("{user_message}")]
    MetaApi {
        code: u32,
        subcode: Option<u32>,
        message: String,
        user_message: String,
    },

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Draft error: {0}")]
    Draft(String),

    #[error("IO error: {0}")]
    Io(String),

    #[error("Update error: {0}")]
    Update(String),
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::Api { message: e.to_string() }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Config(e.to_string())
    }
}

impl From<serde_yaml_ng::Error> for AppError {
    fn from(e: serde_yaml_ng::Error) -> Self {
        AppError::Draft(e.to_string())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Config(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
