use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tracing::{debug, warn};
use uuid::Uuid;

use crate::error::{CoreError, Result};
use crate::http::HttpClient;
use crate::media_url::{extension_from_content_type, extension_from_url, validate_media_url};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedMedia {
    pub path: String,
    pub content_type: String,
    pub bytes: u64,
    pub from_cache: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStats {
    pub files: u64,
    pub bytes: u64,
    pub removed_files: u64,
    pub removed_bytes: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheMeta {
    url: String,
    content_type: String,
    file: String,
    fetched_at: i64,
    size: u64,
}

/// Disk-backed image/video cache used for avatars, grid thumbnails and post
/// previews. Frontend code receives a local path and can display it through
/// Tauri's asset protocol, avoiding base64 over IPC.
pub struct MediaCache {
    http: HttpClient,
    root: PathBuf,
    ttl: Duration,
    max_bytes: u64,
    locks: moka::future::Cache<String, Arc<Mutex<()>>>,
}

impl MediaCache {
    pub fn new(
        http: HttpClient,
        root: impl Into<PathBuf>,
        ttl: Duration,
        max_bytes: u64,
    ) -> Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;
        Ok(Self {
            http,
            root,
            ttl,
            max_bytes,
            locks: moka::future::Cache::builder()
                .max_capacity(1024)
                .time_to_live(Duration::from_secs(60))
                .build(),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub async fn get_or_fetch(&self, url: &str) -> Result<CachedMedia> {
        let parsed = validate_media_url(url)?;
        let hash = cache_key(parsed.as_str());

        let lock = self
            .locks
            .get_with(hash.clone(), async { Arc::new(Mutex::new(())) })
            .await;
        let _guard = lock.lock().await;

        if let Some(cached) = self.read_cached(&hash).await? {
            if !is_expired(cached.1.fetched_at, self.ttl) {
                return Ok(CachedMedia {
                    path: cached.0.to_string_lossy().into_owned(),
                    content_type: cached.1.content_type,
                    bytes: cached.1.size,
                    from_cache: true,
                });
            }
        }

        let media_response = self
            .http
            .get_media_response(parsed.as_str(), Some("https://www.instagram.com/"))
            .await?;

        let content_type = media_response.content_type().ok_or_else(|| {
            CoreError::UnsupportedMedia("media response has no content type".into())
        })?;
        let mime = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();

        if !mime.starts_with("image/")
            && !mime.starts_with("video/")
            && mime != "application/octet-stream"
        {
            return Err(CoreError::UnsupportedMedia(format!(
                "Instagram returned {mime} instead of media"
            )));
        }

        let max_file_bytes = self.http.config().max_media_bytes;
        if let Some(length) = media_response.content_length() {
            if length > max_file_bytes {
                return Err(CoreError::UnsupportedMedia(format!(
                    "media file is too large ({length} bytes)"
                )));
            }
        }

        let extension = choose_extension(&content_type, parsed.as_str());
        let file_name = format!("{hash}.{extension}");
        let final_path = self.root.join(&file_name);
        let temp_path = self
            .root
            .join(format!(".{hash}.{}.part", Uuid::new_v4().simple()));
        let mut temp_guard = TempFile::new(temp_path.clone());

        let mut stream = media_response.response.bytes_stream();
        let mut file = tokio::fs::File::create(&temp_path).await?;
        let mut written = 0u64;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            written += chunk.len() as u64;
            if written > max_file_bytes {
                return Err(CoreError::UnsupportedMedia(format!(
                    "media file exceeded the {max_file_bytes} byte limit"
                )));
            }
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        drop(file);

        tokio::fs::rename(&temp_path, &final_path).await?;
        temp_guard.commit();

        let meta = CacheMeta {
            url: parsed.to_string(),
            content_type: content_type.clone(),
            file: file_name,
            fetched_at: chrono::Utc::now().timestamp(),
            size: written,
        };
        if let Err(error) = self.write_meta(&hash, &meta).await {
            // Do not leave an orphaned media file without metadata.
            let _ = tokio::fs::remove_file(&final_path).await;
            return Err(error);
        }

        debug!(url = %parsed, bytes = written, "cached Instagram media");

        Ok(CachedMedia {
            path: final_path.to_string_lossy().into_owned(),
            content_type,
            bytes: written,
            from_cache: false,
        })
    }

    async fn read_cached(&self, hash: &str) -> Result<Option<(PathBuf, CacheMeta)>> {
        let meta_path = self.root.join(format!("{hash}.json"));
        let bytes = match tokio::fs::read(&meta_path).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };

        let meta: CacheMeta = match serde_json::from_slice(&bytes) {
            Ok(meta) => meta,
            Err(error) => {
                warn!(path = %meta_path.display(), %error, "ignoring corrupt media cache metadata");
                let _ = tokio::fs::remove_file(&meta_path).await;
                return Ok(None);
            }
        };

        let path = self.root.join(&meta.file);
        if tokio::fs::metadata(&path).await.is_ok() {
            Ok(Some((path, meta)))
        } else {
            // The media file was removed outside the app; drop the metadata so
            // the next prune does not keep reporting a phantom entry.
            let _ = tokio::fs::remove_file(&meta_path).await;
            Ok(None)
        }
    }

    async fn write_meta(&self, hash: &str, meta: &CacheMeta) -> Result<()> {
        let path = self.root.join(format!("{hash}.json"));
        let temp = self
            .root
            .join(format!(".{hash}.{}.json.part", Uuid::new_v4().simple()));
        let payload = serde_json::to_vec(meta)?;
        tokio::fs::write(&temp, payload).await?;
        tokio::fs::rename(&temp, &path).await?;
        Ok(())
    }

    pub async fn prune(&self) -> Result<CacheStats> {
        let mut stats = CacheStats::default();
        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(&self.root).await?;

        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
                continue;
            };
            if extension != "json" {
                continue;
            }
            let Ok(bytes) = tokio::fs::read(&path).await else {
                continue;
            };
            let Ok(meta) = serde_json::from_slice::<CacheMeta>(&bytes) else {
                let _ = tokio::fs::remove_file(&path).await;
                continue;
            };
            let media_path = self.root.join(&meta.file);
            let size = tokio::fs::metadata(&media_path)
                .await
                .map(|metadata| metadata.len())
                .unwrap_or(meta.size);

            if is_expired(meta.fetched_at, self.ttl) {
                let _ = tokio::fs::remove_file(&media_path).await;
                let _ = tokio::fs::remove_file(&path).await;
                stats.removed_files += 1;
                stats.removed_bytes += size;
                continue;
            }

            stats.files += 1;
            stats.bytes += size;
            entries.push((path, media_path, meta.fetched_at, size));
        }

        // Remove stale partial files left behind by interrupted downloads.
        let mut dir = tokio::fs::read_dir(&self.root).await?;
        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            if path
                .file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.ends_with(".part"))
            {
                if let Ok(metadata) = entry.metadata().await {
                    if metadata
                        .modified()
                        .ok()
                        .and_then(|modified| modified.elapsed().ok())
                        .is_some_and(|elapsed| elapsed > Duration::from_secs(60 * 60))
                    {
                        let _ = tokio::fs::remove_file(path).await;
                    }
                }
            }
        }

        entries.sort_by_key(|(_, _, fetched_at, _)| *fetched_at);
        for (meta_path, media_path, _, size) in entries {
            if stats.bytes <= self.max_bytes {
                break;
            }
            let _ = tokio::fs::remove_file(&media_path).await;
            let _ = tokio::fs::remove_file(&meta_path).await;
            stats.bytes = stats.bytes.saturating_sub(size);
            stats.removed_files += 1;
            stats.removed_bytes += size;
        }

        Ok(stats)
    }

    pub async fn clear(&self) -> Result<CacheStats> {
        let mut stats = CacheStats::default();
        let mut dir = tokio::fs::read_dir(&self.root).await?;
        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            if path.is_file() {
                let size = entry
                    .metadata()
                    .await
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                if tokio::fs::remove_file(&path).await.is_ok() {
                    stats.removed_files += 1;
                    stats.removed_bytes += size;
                }
            }
        }
        Ok(stats)
    }
}

fn cache_key(url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hex::encode(hasher.finalize())
}

fn is_expired(fetched_at: i64, ttl: Duration) -> bool {
    let age = chrono::Utc::now().timestamp().saturating_sub(fetched_at);
    age < 0 || age as u64 > ttl.as_secs()
}

fn choose_extension(content_type: &str, url: &str) -> &'static str {
    let extension = extension_from_content_type(content_type);
    if extension != "bin" {
        return extension;
    }
    if let Some(extension) = extension_from_url(url) {
        return extension;
    }
    let mime = content_type.to_ascii_lowercase();
    if mime.starts_with("video/") {
        "mp4"
    } else {
        "jpg"
    }
}

struct TempFile {
    path: PathBuf,
    committed: bool,
}

impl TempFile {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            committed: false,
        }
    }

    fn commit(&mut self) {
        self.committed = true;
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.committed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_is_stable() {
        assert_eq!(
            cache_key("https://scontent.cdninstagram.com/a.jpg"),
            cache_key("https://scontent.cdninstagram.com/a.jpg")
        );
        assert_ne!(
            cache_key("https://scontent.cdninstagram.com/a.jpg"),
            cache_key("https://scontent.cdninstagram.com/b.jpg")
        );
    }

    #[test]
    fn chooser_falls_back_to_url_extension() {
        assert_eq!(
            choose_extension(
                "application/octet-stream",
                "https://x.cdninstagram.com/a.mp4"
            ),
            "mp4"
        );
        assert_eq!(
            choose_extension("image/jpeg", "https://x.cdninstagram.com/a.jpg"),
            "jpg"
        );
    }
}
