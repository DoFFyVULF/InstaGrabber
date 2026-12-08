use std::sync::Arc;

use instagrabber_core::cache::MediaCache;
use instagrabber_core::download::DownloadManager;
use instagrabber_core::http::normalize_session_id;
use instagrabber_core::{CacheConfig, CoreConfig, HttpConfig, InstagramService};
use tauri::{AppHandle, Manager};
use tracing::{info, warn};

use crate::error::InitError;
use crate::jobs::JobRegistry;
use crate::settings::SettingsStore;

pub struct AppServices {
    pub instagram: InstagramService,
    pub images: Arc<MediaCache>,
    pub downloads: Arc<DownloadManager>,
    pub settings: SettingsStore,
    pub jobs: JobRegistry,
}

#[derive(Clone)]
pub struct AppState {
    pub services: Arc<AppServices>,
}

impl AppState {
    pub fn init(app: &AppHandle) -> Result<Self, InitError> {
        let default_download_dir = app.path().download_dir()?.join("InstaGrabber");
        let cache_dir = app.path().app_cache_dir()?.join("media");
        let config_dir = app.path().app_config_dir()?;
        std::fs::create_dir_all(&config_dir)?;
        std::fs::create_dir_all(&cache_dir)?;

        let settings = SettingsStore::load(config_dir.join("settings.json"), default_download_dir);
        let snapshot = settings.get();

        let session = std::env::var("INSTAGRAM_SESSION_ID")
            .ok()
            .or_else(|| std::env::var("IG_SESSIONID").ok())
            .filter(|value| !value.trim().is_empty())
            .and_then(|raw| match normalize_session_id(&raw) {
                Ok(session) => Some(session),
                Err(error) => {
                    warn!(%error, "ignoring invalid Instagram session in environment");
                    None
                }
            });

        let http_config = HttpConfig {
            download_concurrency: snapshot.download_concurrency,
            ..Default::default()
        };
        let cache_config = CacheConfig {
            media_max_bytes: snapshot.media_cache_max_mb.saturating_mul(1024 * 1024),
            ..Default::default()
        };

        let core_config = CoreConfig {
            http: http_config,
            cache: cache_config.clone(),
            session_id: session,
        };

        let instagram = InstagramService::new(core_config)?;
        let http = instagram.http().clone();
        let images = Arc::new(MediaCache::new(
            http.clone(),
            cache_dir,
            cache_config.media_ttl,
            cache_config.media_max_bytes,
        )?);
        let downloads = Arc::new(DownloadManager::new(http));

        let images_for_prune = images.clone();
        tauri::async_runtime::spawn(async move {
            match images_for_prune.prune().await {
                Ok(stats) => info!(
                    files = stats.files,
                    bytes = stats.bytes,
                    removed_files = stats.removed_files,
                    "media cache pruned"
                ),
                Err(error) => warn!(%error, "failed to prune media cache"),
            }
        });

        info!(
            session = instagram.has_session(),
            "Instagram services initialized"
        );

        Ok(Self {
            services: Arc::new(AppServices {
                instagram,
                images,
                downloads,
                settings,
                jobs: JobRegistry::default(),
            }),
        })
    }
}
