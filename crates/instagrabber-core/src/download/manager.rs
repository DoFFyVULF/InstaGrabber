use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::download::naming;
use crate::error::{CoreError, Result};
use crate::http::HttpClient;
use crate::media_url::{extension_from_content_type, extension_from_url};
use crate::model::MediaKind;

pub type EventSink = Arc<dyn Fn(DownloadEvent) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    #[serde(default)]
    pub media_id: String,
    pub url: String,
    pub kind: MediaKind,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    /// Zero-based position inside the post/carousel.
    #[serde(default)]
    pub index: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DownloadOptions {
    pub directory: PathBuf,
    pub username: Option<String>,
    pub shortcode: Option<String>,
    pub group_by_post: bool,
    pub concurrency: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFailure {
    pub media_id: String,
    pub code: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchReport {
    pub job_id: String,
    pub total: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub total_bytes: u64,
    pub directory: String,
    pub was_cancelled: bool,
    pub errors: Vec<DownloadFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DownloadEvent {
    BatchStarted {
        job_id: String,
        total_items: usize,
    },
    ItemStarted {
        job_id: String,
        task_id: String,
        media_id: String,
        file_name: String,
        total_bytes: Option<u64>,
    },
    ItemProgress {
        job_id: String,
        task_id: String,
        media_id: String,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
        percent: Option<f64>,
    },
    ItemCompleted {
        job_id: String,
        task_id: String,
        media_id: String,
        path: String,
        bytes: u64,
    },
    ItemFailed {
        job_id: String,
        task_id: String,
        media_id: String,
        code: String,
        error: String,
    },
    ItemCancelled {
        job_id: String,
        task_id: String,
        media_id: String,
    },
    BatchCompleted {
        job_id: String,
        total: usize,
        completed: usize,
        failed: usize,
        cancelled: usize,
        total_bytes: u64,
        directory: String,
        was_cancelled: bool,
        errors: Vec<DownloadFailure>,
    },
}

pub struct DownloadManager {
    http: HttpClient,
}

impl DownloadManager {
    pub fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// Run a download batch. The caller owns the job id and cancellation token;
    /// the Tauri layer registers it so a second command can cancel it.
    pub async fn run_batch(
        &self,
        job_id: String,
        items: Vec<DownloadItem>,
        options: DownloadOptions,
        cancel: CancellationToken,
        sink: EventSink,
    ) -> BatchReport {
        let total = items.len();
        let base_directory = options.directory.clone();
        sink(DownloadEvent::BatchStarted {
            job_id: job_id.clone(),
            total_items: total,
        });

        let mut counts: HashMap<Option<String>, usize> = HashMap::new();
        for item in &items {
            let key = item.shortcode.clone().or_else(|| options.shortcode.clone());
            *counts.entry(key).or_default() += 1;
        }

        let concurrency = options.concurrency.clamp(1, 12);
        let mut stream = futures_util::stream::iter(items.into_iter().map(|item| {
            let job_id = job_id.clone();
            let options = options.clone();
            let cancel = cancel.clone();
            let sink = sink.clone();
            let key = item.shortcode.clone().or_else(|| options.shortcode.clone());
            let total_in_post = counts.get(&key).copied().unwrap_or(1);

            async move {
                self.download_item(
                    &job_id,
                    &item,
                    &options,
                    total_in_post,
                    &cancel,
                    sink.as_ref(),
                )
                .await
            }
        }))
        .buffer_unordered(concurrency);

        let mut completed = 0usize;
        let mut failed = 0usize;
        let mut cancelled = 0usize;
        let mut total_bytes = 0u64;
        let mut errors = Vec::new();
        let mut was_cancelled = false;

        loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => {
                    was_cancelled = true;
                    break;
                }
                next = stream.next() => next,
            };

            let Some(outcome) = next else {
                break;
            };
            match outcome {
                ItemOutcome::Completed { bytes } => {
                    completed += 1;
                    total_bytes += bytes;
                }
                ItemOutcome::Failed(failure) => {
                    failed += 1;
                    errors.push(failure);
                }
                ItemOutcome::Cancelled => cancelled += 1,
            }
        }

        // Dropping the stream cancels in-flight item futures; their TempFile
        // guards remove partial files synchronously.
        drop(stream);

        if was_cancelled {
            cancelled = total.saturating_sub(completed + failed);
        }

        let report = BatchReport {
            job_id: job_id.clone(),
            total,
            completed,
            failed,
            cancelled,
            total_bytes,
            directory: base_directory.to_string_lossy().into_owned(),
            was_cancelled,
            errors,
        };

        sink(DownloadEvent::BatchCompleted {
            job_id,
            total,
            completed,
            failed,
            cancelled,
            total_bytes,
            directory: report.directory.clone(),
            was_cancelled,
            errors: report.errors.clone(),
        });

        report
    }

    async fn download_item(
        &self,
        job_id: &str,
        item: &DownloadItem,
        options: &DownloadOptions,
        total_in_post: usize,
        cancel: &CancellationToken,
        sink: &(dyn Fn(DownloadEvent) + Send + Sync),
    ) -> ItemOutcome {
        let task_id = Uuid::new_v4().to_string();
        let media_id = if item.media_id.is_empty() {
            format!("{}:{}", item.url, item.index)
        } else {
            item.media_id.clone()
        };

        let mut item = item.clone();
        item.media_id = media_id.clone();

        if cancel.is_cancelled() {
            sink(DownloadEvent::ItemCancelled {
                job_id: job_id.to_string(),
                task_id,
                media_id,
            });
            return ItemOutcome::Cancelled;
        }

        match self
            .download_one(
                job_id,
                &task_id,
                &item,
                options,
                total_in_post,
                cancel,
                sink,
            )
            .await
        {
            Ok(file) => {
                sink(DownloadEvent::ItemCompleted {
                    job_id: job_id.to_string(),
                    task_id,
                    media_id,
                    path: file.path.to_string_lossy().into_owned(),
                    bytes: file.bytes,
                });
                ItemOutcome::Completed { bytes: file.bytes }
            }
            Err(CoreError::Cancelled) => {
                sink(DownloadEvent::ItemCancelled {
                    job_id: job_id.to_string(),
                    task_id,
                    media_id,
                });
                ItemOutcome::Cancelled
            }
            Err(error) => {
                let failure = DownloadFailure {
                    media_id,
                    code: error.code().to_string(),
                    error: error.to_string(),
                };
                sink(DownloadEvent::ItemFailed {
                    job_id: job_id.to_string(),
                    task_id,
                    media_id: failure.media_id.clone(),
                    code: failure.code.clone(),
                    error: failure.error.clone(),
                });
                ItemOutcome::Failed(failure)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn download_one(
        &self,
        job_id: &str,
        task_id: &str,
        item: &DownloadItem,
        options: &DownloadOptions,
        total_in_post: usize,
        cancel: &CancellationToken,
        sink: &(dyn Fn(DownloadEvent) + Send + Sync),
    ) -> Result<DownloadedFile> {
        let shortcode = item.shortcode.as_deref().or(options.shortcode.as_deref());
        let username = item.username.as_deref().or(options.username.as_deref());

        let base_directory = options.directory.clone();
        let directory = if options.group_by_post {
            match shortcode {
                Some(shortcode) if !shortcode.is_empty() => {
                    base_directory.join(naming::sanitize_component(shortcode))
                }
                _ => base_directory,
            }
        } else {
            base_directory
        };
        tokio::fs::create_dir_all(&directory).await?;

        let referer = match shortcode.filter(|value| !value.is_empty()) {
            Some(shortcode) => format!("https://www.instagram.com/p/{shortcode}/"),
            None => "https://www.instagram.com/".to_string(),
        };
        let media_response = self
            .http
            .get_media_response(&item.url, Some(&referer))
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

        if mime.starts_with("text/") || mime.contains("json") || mime.contains("html") {
            return Err(CoreError::UnsupportedMedia(format!(
                "Instagram returned {mime} instead of media"
            )));
        }
        if item.kind == MediaKind::Image && mime.starts_with("video/") {
            return Err(CoreError::UnsupportedMedia(
                "expected an image but the URL returned a video".into(),
            ));
        }
        if item.kind == MediaKind::Video && mime.starts_with("image/") {
            return Err(CoreError::UnsupportedMedia(
                "expected a video but the URL returned an image".into(),
            ));
        }

        let max_file_bytes = self.http.config().max_media_bytes;
        let total_bytes = media_response.content_length();
        if let Some(length) = total_bytes {
            if length > max_file_bytes {
                return Err(CoreError::UnsupportedMedia(format!(
                    "media file is too large ({length} bytes)"
                )));
            }
        }

        let extension = choose_extension(&mime, &content_type, &item.url);
        let stem = naming::file_stem(username, shortcode, item.index, total_in_post);
        let final_path = naming::unique_path(&directory, &stem, extension).await;
        let file_name = final_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(&stem)
            .to_string();
        let temp_path = directory.join(format!(".{stem}.{}.part", Uuid::new_v4().simple()));
        let mut temp_guard = TempFile::new(temp_path.clone());

        sink(DownloadEvent::ItemStarted {
            job_id: job_id.to_string(),
            task_id: task_id.to_string(),
            media_id: item.media_id.clone(),
            file_name,
            total_bytes,
        });

        let mut stream = media_response.response.bytes_stream();
        let mut file = tokio::fs::File::create(&temp_path).await?;
        let mut written = 0u64;
        let mut last_emit = Instant::now();
        let mut last_bytes = 0u64;

        loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => return Err(CoreError::Cancelled),
                next = stream.next() => next,
            };
            let Some(chunk) = next else {
                break;
            };
            let chunk = chunk?;
            written += chunk.len() as u64;
            if written > max_file_bytes {
                return Err(CoreError::UnsupportedMedia(format!(
                    "media file exceeded the {max_file_bytes} byte limit"
                )));
            }
            file.write_all(&chunk).await?;

            let finished = total_bytes.is_some_and(|total| written >= total);
            if last_emit.elapsed() >= Duration::from_millis(120)
                || finished
                || written.saturating_sub(last_bytes) >= 512 * 1024
            {
                last_emit = Instant::now();
                last_bytes = written;
                sink(DownloadEvent::ItemProgress {
                    job_id: job_id.to_string(),
                    task_id: task_id.to_string(),
                    media_id: item.media_id.clone(),
                    downloaded_bytes: written,
                    total_bytes,
                    percent: total_bytes
                        .filter(|total| *total > 0)
                        .map(|total| (written as f64 / total as f64 * 100.0).min(100.0)),
                });
            }
        }

        file.flush().await?;
        drop(file);
        tokio::fs::rename(&temp_path, &final_path).await?;
        temp_guard.commit();

        tracing::debug!(
            path = %final_path.display(),
            bytes = written,
            "downloaded Instagram media"
        );

        Ok(DownloadedFile {
            path: final_path,
            bytes: written,
        })
    }
}

fn choose_extension(mime: &str, content_type: &str, url: &str) -> &'static str {
    let extension = extension_from_content_type(content_type);
    if extension != "bin" {
        return extension;
    }
    if let Some(extension) = extension_from_url(url) {
        return extension;
    }
    if mime.starts_with("video/") {
        "mp4"
    } else {
        "jpg"
    }
}

struct DownloadedFile {
    path: PathBuf,
    bytes: u64,
}

enum ItemOutcome {
    Completed { bytes: u64 },
    Failed(DownloadFailure),
    Cancelled,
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
