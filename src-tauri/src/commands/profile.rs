use instagrabber_core::model::{PostsPage, Profile};
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_profile(
    state: State<'_, AppState>,
    input: String,
    refresh: Option<bool>,
) -> Result<Profile, CommandError> {
    let services = state.services.clone();
    services
        .instagram
        .fetch_profile(&input, refresh.unwrap_or(false))
        .await
        .map_err(CommandError::from)
}

#[tauri::command(rename_all = "camelCase")]
pub async fn fetch_profile_posts(
    state: State<'_, AppState>,
    input: String,
    cursor: Option<String>,
    refresh: Option<bool>,
) -> Result<PostsPage, CommandError> {
    let services = state.services.clone();
    services
        .instagram
        .fetch_profile_posts(&input, cursor.as_deref(), refresh.unwrap_or(false))
        .await
        .map_err(CommandError::from)
}
