use std::time::Duration;

/// HTTP behaviour for metadata and media requests.
#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub user_agent: String,
    pub request_timeout: Duration,
    pub connect_timeout: Duration,
    pub max_retries: u32,
    /// Maximum number of concurrent metadata requests.
    pub metadata_concurrency: usize,
    /// Maximum number of concurrent media downloads.
    pub download_concurrency: usize,
    /// Minimum delay between two requests in the same rate-limit bucket.
    pub metadata_min_interval: Duration,
    pub download_min_interval: Duration,
    /// Hard cap for a single cached or downloaded media file.
    pub max_media_bytes: u64,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            user_agent: crate::APP_USER_AGENT.to_string(),
            request_timeout: Duration::from_secs(25),
            connect_timeout: Duration::from_secs(10),
            max_retries: 3,
            metadata_concurrency: 4,
            download_concurrency: 6,
            metadata_min_interval: Duration::from_millis(180),
            download_min_interval: Duration::from_millis(40),
            max_media_bytes: 256 * 1024 * 1024,
        }
    }
}

/// Persistent media cache configuration.
#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub metadata_ttl: Duration,
    pub media_ttl: Duration,
    pub media_max_bytes: u64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            metadata_ttl: Duration::from_secs(5 * 60),
            media_ttl: Duration::from_secs(14 * 24 * 60 * 60),
            media_max_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}

/// Everything the core needs. The Tauri layer supplies paths from the app
/// directories, which keeps the core portable.
#[derive(Debug, Clone, Default)]
pub struct CoreConfig {
    pub http: HttpConfig,
    pub cache: CacheConfig,
    pub session_id: Option<String>,
}
