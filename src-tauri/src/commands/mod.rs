mod download;
mod media;
mod post;
mod profile;
mod settings;
mod system;

// Command functions are re-exported for the Tauri handler. Some of the data
// types in these modules are only used inside the command bodies; allow the
// intentionally broad re-exports to keep the adapter surface flat.
#[allow(unused_imports)]
pub use download::{active_downloads, cancel_download, start_download, DownloadBatchRequest};
#[allow(unused_imports)]
pub use media::{cache_image, clear_cache, get_cache_stats, ClearCacheResult};
pub use post::{fetch_post, fetch_target};
pub use profile::{fetch_profile, fetch_profile_posts};
#[allow(unused_imports)]
pub use settings::{
    get_default_download_dir, get_settings, pick_download_directory, session_status,
    set_instagram_session, update_settings, SessionStatus, SettingsUpdateResult,
};
#[allow(unused_imports)]
pub use system::{app_info, resolve_input, AppInfo};
