use instagrabber_core::model::{FetchedTarget, Post};
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_post(
    state: State<'_, AppState>,
    input: String,
    refresh: Option<bool>,
) -> Result<Post, CommandError> {
    let services = state.services.clone();
    services
        .instagram
        .fetch_post(&input, refresh.unwrap_or(false))
        .await
        .map_err(CommandError::from)
}

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_target(
    state: State<'_, AppState>,
    input: String,
    refresh: Option<bool>,
) -> Result<FetchedTarget, CommandError> {
    let services = state.services.clone();
    services
        .instagram
        .fetch_target(&input, refresh.unwrap_or(false))
        .await
        .map_err(CommandError::from)
}
