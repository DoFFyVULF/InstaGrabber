use std::path::PathBuf;
use std::sync::Arc;

use instagrabber_core::download::{DownloadEvent, DownloadItem, DownloadOptions, EventSink};
use instagrabber_core::media_url::validate_media_url;
use serde::Deserialize;
use tauri::ipc::Channel;
use tauri::State;
use tracing::{debug, info};
use uuid::Uuid;

use crate::error::CommandError;
use crate::jobs::ActiveDownload;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadBatchRequest {
    #[serde(default)]
    pub job_id: Option<String>,
    pub items: Vec<DownloadItem>,
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub shortcode: Option<String>,
    #[serde(default)]
    pub group_by_post: bool,
    #[serde(default)]
    pub concurrency: Option<usize>,
}

/// Starts a background download job and returns its id immediately. Progress is
/// streamed through the Tauri channel passed by the frontend.
#[tauri::command(rename_all = "camelCase")]
pub fn start_download(
    state: State<'_, AppState>,
    request: DownloadBatchRequest,
    on_event: Channel<DownloadEvent>,
) -> Result<String, CommandError> {
    if request.items.is_empty() {
        return Err(CommandError::invalid("no media selected for download"));
    }
    if request.items.len() > 2_000 {
        return Err(CommandError::invalid(
            "too many items in one download batch; split it into smaller batches",
        ));
    }

    for item in &request.items {
        validate_media_url(&item.url).map_err(CommandError::from)?;
    }

    let services = state.services.clone();
    let settings = services.settings.get();
    let job_id = request
        .job_id
        .map(|job_id| job_id.trim().to_string())
        .filter(|job_id| !job_id.is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    if job_id.len() > 128 {
        return Err(CommandError::invalid("job id is too long"));
    }

    let directory = request
        .directory
        .unwrap_or_else(|| services.settings.resolved_download_dir());
    if directory.as_os_str().is_empty() {
        return Err(CommandError::invalid("download directory is empty"));
    }

    let concurrency = request
        .concurrency
        .unwrap_or(settings.download_concurrency)
        .clamp(1, 12);
    let token = services.jobs.start(&job_id, request.items.len())?;

    let sink: EventSink = Arc::new(move |event: DownloadEvent| {
        if let Err(error) = on_event.send(event) {
            debug!(%error, "download event channel is closed");
        }
    });

    let task_services = services.clone();
    let task_job_id = job_id.clone();
    let options = DownloadOptions {
        directory,
        username: request.username,
        shortcode: request.shortcode,
        group_by_post: request.group_by_post,
        concurrency,
    };
    let items = request.items;

    tauri::async_runtime::spawn(async move {
        let report = task_services
            .downloads
            .run_batch(task_job_id.clone(), items, options, token, sink)
            .await;
        task_services.jobs.finish(&task_job_id);
        info!(
            job_id = %task_job_id,
            completed = report.completed,
            failed = report.failed,
            cancelled = report.cancelled,
            bytes = report.total_bytes,
            "download job finished"
        );
    });

    Ok(job_id)
}

#[tauri::command(rename_all = "camelCase")]
pub fn cancel_download(state: State<'_, AppState>, job_id: String) -> bool {
    state.services.jobs.cancel(&job_id)
}

#[tauri::command]
pub fn active_downloads(state: State<'_, AppState>) -> Vec<ActiveDownload> {
    state.services.jobs.active()
}
