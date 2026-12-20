pub mod archive;
pub mod config;
pub mod daily;
pub mod downloader;
pub mod extractor;
pub mod install;
pub mod os;
pub mod version;

use anyhow::{Context, Result};
use std::future::Future;

pub(crate) fn block_on<T, F>(future: F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("Failed to create async runtime")?
        .block_on(future)
}
