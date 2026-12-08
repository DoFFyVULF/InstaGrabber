use std::time::Duration;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, CoreError>;

/// Domain-level error. It is serialized as a stable `CommandError` by the
/// Tauri adapter, so the frontend never has to parse human-readable strings.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("unsupported Instagram URL: {0}")]
    UnsupportedUrl(String),

    #[error("Instagram resource not found")]
    NotFound,

    #[error("Instagram profile not found: {0}")]
    ProfileNotFound(String),

    #[error("Instagram post not found: {0}")]
    PostNotFound(String),

    #[error("Instagram requires authentication. Add a session cookie in settings or set INSTAGRAM_SESSION_ID.")]
    AuthRequired,

    #[error("Instagram rate limit reached")]
    RateLimited { retry_after: Option<Duration> },

    #[error("Instagram returned HTTP {status}: {message}")]
    HttpStatus { status: u16, message: String },

    #[error("network request failed: {0}")]
    Network(#[from] reqwest::Error),

    #[error("unexpected Instagram response: {0}")]
    Parse(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("operation cancelled")]
    Cancelled,

    #[error("unsupported media type: {0}")]
    UnsupportedMedia(String),

    #[error("media cache error: {0}")]
    Cache(String),

    #[error("failed to decode JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl CoreError {
    /// Stable machine-readable code for the frontend.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidInput(_) => "invalid_input",
            Self::UnsupportedUrl(_) => "unsupported_url",
            Self::NotFound => "not_found",
            Self::ProfileNotFound(_) => "profile_not_found",
            Self::PostNotFound(_) => "post_not_found",
            Self::AuthRequired => "auth_required",
            Self::RateLimited { .. } => "rate_limited",
            Self::HttpStatus { .. } => "http_status",
            Self::Network(_) => "network",
            Self::Parse(_) => "parse",
            Self::Io(_) => "io",
            Self::Cancelled => "cancelled",
            Self::UnsupportedMedia(_) => "unsupported_media",
            Self::Cache(_) => "cache",
            Self::Json(_) => "json",
        }
    }

    pub fn retryable(&self) -> bool {
        match self {
            Self::RateLimited { .. } | Self::Network(_) => true,
            Self::HttpStatus { status, .. } => *status >= 500,
            _ => false,
        }
    }

    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::RateLimited { retry_after } => *retry_after,
            _ => None,
        }
    }

    pub fn is_auth(&self) -> bool {
        matches!(self, Self::AuthRequired)
    }

    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::NotFound)
    }
}
