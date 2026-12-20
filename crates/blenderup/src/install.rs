use crate::{config, daily, downloader, extractor, os, version};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum InstallPhase {
    Downloading { downloaded: u64, total: Option<u64> },
    Verifying,
    Extracting,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstallOptions {
    pub daily: bool,
    pub set_default: bool,
    pub skip_checksum: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstallOutcome {
    pub version: String,
    pub install_dir: PathBuf,
    pub already_installed: bool,
}

pub async fn install(
    target_version: &str,
    options: InstallOptions,
    mut on_progress: impl FnMut(InstallPhase),
) -> Result<InstallOutcome> {
    version::validate_version_string(target_version)?;

    let client = Client::new();
    let platform = os::detect_platform()?;

    let (download_url, version_name, expected_checksum) = if options.daily {
        resolve_daily_version(&client, target_version, &platform).await?
    } else {
        resolve_stable_version(&client, target_version, &platform).await?
    };

    let settings = config::load().unwrap_or_default();
    if settings.links.contains_key(&version_name) {
        bail!(
            "Cannot install version '{}': a link with the same name already exists. Remove or rename the link first.",
            version_name
        );
    }

    let install_dir = config::get_app_root()?.join("versions").join(&version_name);

    if install_dir.exists() {
        if options.set_default {
            config::set_default(&version_name)?;
        }
        return Ok(InstallOutcome {
            version: version_name,
            install_dir,
            already_installed: true,
        });
    }

    download_verify_extract(
        &client,
        &download_url,
        &install_dir,
        options.skip_checksum,
        expected_checksum,
        &mut on_progress,
    )
    .await?;

    if options.set_default {
        config::set_default(&version_name)?;
    }

    Ok(InstallOutcome {
        version: version_name,
        install_dir,
        already_installed: false,
    })
}

pub fn install_blocking(
    target_version: &str,
    options: InstallOptions,
    on_progress: impl FnMut(InstallPhase),
) -> Result<InstallOutcome> {
    crate::block_on(install(target_version, options, on_progress))
}

async fn resolve_stable_version(
    client: &Client,
    target_version: &str,
    platform: &os::Platform,
) -> Result<(String, String, Option<String>)> {
    let download_url = version::build_url(version::OFFICIAL_URL, target_version, platform);
    let target_filename = version::extract_filename_from_url(&download_url).unwrap_or_default();

    let checksum_url = version::build_checksum_list_url(version::OFFICIAL_URL, target_version);

    let checksum = match client.get(&checksum_url).send().await {
        Ok(res) if res.status().is_success() => {
            let content = res.text().await.unwrap_or_default();
            if !target_filename.is_empty() {
                downloader::find_checksum_in_list(&content, &target_filename)
            } else {
                None
            }
        }
        _ => None,
    };

    Ok((download_url, target_version.to_string(), checksum))
}

async fn resolve_daily_version(
    client: &Client,
    target_version: &str,
    platform: &os::Platform,
) -> Result<(String, String, Option<String>)> {
    let builds = daily::fetch_daily_list(client).await?;
    let best_match = daily::find_match(&builds, target_version, platform)?;

    let folder_name = format!(
        "{}-{}-{}",
        best_match.version, best_match.risk_id, best_match.hash
    );

    Ok((best_match.url, folder_name, best_match.checksum))
}

async fn download_verify_extract(
    client: &Client,
    download_url: &str,
    install_dir: &Path,
    skip_checksum: bool,
    expected_checksum: Option<String>,
    on_progress: &mut impl FnMut(InstallPhase),
) -> Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let archive_name = version::extract_filename_from_url(download_url)?;
    let archive_path = temp_dir.path().join(archive_name);

    downloader::download_file(client, download_url, &archive_path, |downloaded, total| {
        on_progress(InstallPhase::Downloading { downloaded, total })
    })
    .await?;

    if !skip_checksum && let Some(checksum) = expected_checksum {
        on_progress(InstallPhase::Verifying);
        downloader::verify_checksum(&archive_path, &checksum).await?;
    }

    on_progress(InstallPhase::Extracting);
    fs::create_dir_all(install_dir)?;

    if let Err(e) = extractor::extract(&archive_path, install_dir) {
        let _ = fs::remove_dir_all(install_dir);
        return Err(e);
    }
    Ok(())
}
