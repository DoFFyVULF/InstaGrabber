use instagrabber_core::model::ResolvedInput;
use serde::Serialize;

use crate::error::CommandError;

#[tauri::command]
pub fn resolve_input(input: String) -> Result<ResolvedInput, CommandError> {
    instagrabber_core::InstagramService::resolve(&input).map_err(CommandError::from)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub tauri_version: String,
    pub platform: String,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "InstaGrabber".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        tauri_version: tauri::VERSION.to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}
