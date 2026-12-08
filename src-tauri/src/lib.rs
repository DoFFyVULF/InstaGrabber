mod commands;
mod error;
mod jobs;
mod settings;
mod state;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,instagrabber=debug,instagrabber_core=debug"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = state::AppState::init(app.handle())
                .map_err(|error| -> Box<dyn std::error::Error> { Box::new(error) })?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            fetch_profile,
            fetch_profile_posts,
            fetch_post,
            fetch_target,
            resolve_input,
            cache_image,
            get_cache_stats,
            clear_cache,
            start_download,
            cancel_download,
            active_downloads,
            get_settings,
            update_settings,
            get_default_download_dir,
            pick_download_directory,
            set_instagram_session,
            session_status,
            app_info,
        ])
        .build(tauri::generate_context!())
        .expect("error while building the Tauri application");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<state::AppState>() {
                state.services.jobs.cancel_all();
            }
        }
    });
}
