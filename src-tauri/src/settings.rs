use std::path::PathBuf;
use std::sync::RwLock;

use instagrabber_core::{CoreError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `None` means "use the default ~/Downloads/InstaGrabber".
    pub download_dir: Option<PathBuf>,
    pub download_concurrency: usize,
    pub media_cache_max_mb: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: None,
            download_concurrency: 4,
            media_cache_max_mb: 2048,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub download_dir: String,
    pub default_download_dir: String,
    pub download_concurrency: usize,
    pub media_cache_max_mb: u64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SettingsPatch {
    pub download_dir: Option<PathBuf>,
    pub reset_download_dir: bool,
    pub download_concurrency: Option<usize>,
    pub media_cache_max_mb: Option<u64>,
}

pub struct SettingsStore {
    path: PathBuf,
    default_download_dir: PathBuf,
    inner: RwLock<Settings>,
}

impl SettingsStore {
    pub fn load(path: PathBuf, default_download_dir: PathBuf) -> Self {
        let settings = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .unwrap_or_default();
        let store = Self {
            path,
            default_download_dir,
            inner: RwLock::new(settings),
        };
        store.normalize();
        store
    }

    pub fn get(&self) -> Settings {
        self.inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn view(&self) -> SettingsView {
        let settings = self.get();
        SettingsView {
            download_dir: self
                .resolved_download_dir_for(&settings)
                .to_string_lossy()
                .into_owned(),
            default_download_dir: self.default_download_dir.to_string_lossy().into_owned(),
            download_concurrency: settings.download_concurrency,
            media_cache_max_mb: settings.media_cache_max_mb,
        }
    }

    pub fn resolved_download_dir(&self) -> PathBuf {
        self.resolved_download_dir_for(&self.get())
    }

    pub fn update(&self, patch: SettingsPatch) -> Result<SettingsView> {
        let mut settings = self
            .inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if patch.reset_download_dir {
            settings.download_dir = None;
        }
        if let Some(download_dir) = patch.download_dir {
            if download_dir.as_os_str().is_empty() {
                return Err(CoreError::InvalidInput(
                    "download directory cannot be empty".into(),
                ));
            }
            settings.download_dir = Some(download_dir);
        }
        if let Some(concurrency) = patch.download_concurrency {
            settings.download_concurrency = concurrency.clamp(1, 12);
        }
        if let Some(max_mb) = patch.media_cache_max_mb {
            settings.media_cache_max_mb = max_mb.clamp(128, 10 * 1024);
        }

        settings.download_concurrency = settings.download_concurrency.clamp(1, 12);
        settings.media_cache_max_mb = settings.media_cache_max_mb.clamp(128, 10 * 1024);
        let snapshot = settings.clone();
        drop(settings);

        self.save(&snapshot)?;
        Ok(self.view())
    }

    fn normalize(&self) {
        let mut settings = self
            .inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        settings.download_concurrency = settings.download_concurrency.clamp(1, 12);
        settings.media_cache_max_mb = settings.media_cache_max_mb.clamp(128, 10 * 1024);
        if settings
            .download_dir
            .as_ref()
            .is_some_and(|path| path.as_os_str().is_empty())
        {
            settings.download_dir = None;
        }
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let payload = serde_json::to_vec_pretty(settings)?;
        let temp = self.path.with_extension("json.tmp");
        std::fs::write(&temp, payload)?;
        match std::fs::rename(&temp, &self.path) {
            Ok(()) => Ok(()),
            Err(_) => {
                // Windows cannot atomically replace an existing file with rename.
                std::fs::write(&self.path, serde_json::to_vec_pretty(settings)?)?;
                let _ = std::fs::remove_file(&temp);
                Ok(())
            }
        }
    }

    fn resolved_download_dir_for(&self, settings: &Settings) -> PathBuf {
        settings
            .download_dir
            .clone()
            .unwrap_or_else(|| self.default_download_dir.clone())
    }
}
