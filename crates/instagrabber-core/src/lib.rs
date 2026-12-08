//! InstaGrabber core.
//!
//! This crate is deliberately independent from Tauri. It contains the domain
//! models, the Instagram client, the media cache and the download engine. The
//! Tauri layer is a thin adapter that exposes these services to the frontend.
//!
//! Keeping the core independent makes it possible to add a CLI, a second UI
//! (for example a second visual theme/desktop shell) or a test harness without
//! touching the networking and download code.

pub mod cache;
pub mod config;
pub mod download;
pub mod error;
pub mod http;
pub mod instagram;
pub mod media_url;
pub mod model;
pub mod service;

pub use config::{CacheConfig, CoreConfig, HttpConfig};
pub use error::{CoreError, Result};
pub use service::InstagramService;

pub const APP_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/139.0.0.0 Safari/537.36";
