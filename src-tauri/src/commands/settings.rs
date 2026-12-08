use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::CommandError;
use crate::settings::{SettingsPatch, SettingsView};
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> SettingsView {
    state.services.settings.view()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsUpdateResult {
    pub settings: SettingsView,
    /// The media cache ceiling is read at startup; changing it requires a restart.
    pub restart_required: bool,
}

#[tauri::command(rename_all = "camelCase")]
pub fn update_settings(
    state: State<'_, AppState>,
    patch: SettingsPatch,
) -> Result<SettingsUpdateResult, CommandError> {
    let previous_cache_limit = state.services.settings.get().media_cache_max_mb;
    let settings = state
        .services
        .settings
        .update(patch)
        .map_err(CommandError::from)?;
    Ok(SettingsUpdateResult {
        restart_required: settings.media_cache_max_mb != previous_cache_limit,
        settings,
    })
}

#[tauri::command]
pub fn get_default_download_dir(state: State<'_, AppState>) -> String {
    state.services.settings.view().default_download_dir
}

#[tauri::command]
pub async fn pick_download_directory(app: AppHandle) -> Result<Option<String>, CommandError> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = sender.send(folder);
    });

    let selected = receiver
        .await
        .map_err(|_| CommandError::internal("folder dialog was closed unexpectedly"))?;
    Ok(selected
        .and_then(|folder| folder.into_path().ok())
        .map(|path| path.to_string_lossy().into_owned()))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStatus {
    pub configured: bool,
}

#[tauri::command(rename_all = "camelCase")]
pub async fn set_instagram_session(
    state: State<'_, AppState>,
    session_id: Option<String>,
) -> Result<SessionStatus, CommandError> {
    let services = state.services.clone();
    let session = session_id
        .map(|session| session.trim().to_string())
        .filter(|session| !session.is_empty());
    services
        .instagram
        .set_session_id(session)
        .map_err(CommandError::from)?;
    services.instagram.clear_cache().await;

    Ok(SessionStatus {
        configured: services.instagram.has_session(),
    })
}

#[tauri::command]
pub fn session_status(state: State<'_, AppState>) -> SessionStatus {
    SessionStatus {
        configured: state.services.instagram.has_session(),
    }
}
