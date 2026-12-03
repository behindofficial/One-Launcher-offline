mod cache;
mod config;
mod download;
mod download_control;
mod error;
mod request;
mod response;
mod service;

pub mod status;

pub use cache::{EtagPolicy, Fetched, commit_etag, fetch_cached};
pub use config::NetConfig;
pub use download::{download_verified, fetch_verified, matches_on_disk};
pub use download_control::{
    ControlHandle, DownloadControl, RegisteredDownload, begin_download_session, cancel, cancel_all,
    clear_global_cancel, clear_global_state, global as global_download_control, pause, pause_all,
    register_download, resume, resume_all,
};
pub use error::{NetworkFailure, RequestError, classify_network_failure, error_chain};
pub use request::*;
pub use response::*;
pub use service::RequestClient;
