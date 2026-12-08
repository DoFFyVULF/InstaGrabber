mod manager;
pub mod naming;

pub use manager::{
    BatchReport, DownloadEvent, DownloadFailure, DownloadItem, DownloadManager, DownloadOptions,
    EventSink,
};
