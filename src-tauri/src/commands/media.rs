use instagrabber_core::cache::{CacheStats, CachedMedia};
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

#[tauri::command(rename_all = "camelCase")]
pub async fn cache_image(
    state: State<'_, AppState>,
    url: String,
) -> Result<CachedMedia, CommandError> {
    let services = state.services.clone();
    services
        .images
        .get_or_fetch(&url)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_cache_stats(state: State<'_, AppState>) -> Result<CacheStats, CommandError> {
    let services = state.services.clone();
    services.images.prune().await.map_err(CommandError::from)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClearCacheResult {
    pub media: CacheStats,
    pub metadata_cleared: bool,
}

#[tauri::command]
pub async fn clear_cache(state: State<'_, AppState>) -> Result<ClearCacheResult, CommandError> {
    let services = state.services.clone();
    let media = services.images.clear().await.map_err(CommandError::from)?;
    services.instagram.clear_cache().await;
    Ok(ClearCacheResult {
        media,
        metadata_cleared: true,
    })
}
