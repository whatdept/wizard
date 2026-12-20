use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use blenderup::install::{InstallOptions, InstallOutcome, InstallPhase};

const MAX_DAILY_ROWS: usize = 8;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum BlenderAction {
    #[default]
    Open,
    MakeDefault,
    Remove,
    Install,
}

#[derive(Component, Clone, Default)]
pub struct BlenderActionButton {
    pub version: String,
    pub daily: bool,
    pub action: BlenderAction,
}

#[derive(Component, Clone, Default)]
pub struct BlenderRefreshButton;

#[derive(Component, Clone, Default)]
pub struct BlenderCleanupButton;

#[derive(Clone, Debug, PartialEq)]
pub struct InstalledBlender {
    pub name: String,
    pub is_default: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailableBlender {
    pub install_name: String,
    pub display_name: String,
    pub tag: String,
    pub daily: bool,
    pub is_installed: bool,
}

enum BlenderJobUpdate {
    Progress(InstallPhase),
    Finished(Result<InstallOutcome, String>),
}

#[derive(Resource, Default)]
pub struct BlenderState {
    pub installed: Vec<InstalledBlender>,
    pub available: Vec<AvailableBlender>,
    pub status: String,
    pub progress: Option<InstallPhase>,
    pub last_checked: Option<u64>,
    installed_dirty: bool,
    available_dirty: bool,
    remote_rx: Mutex<Option<Receiver<Result<Vec<AvailableBlender>, String>>>>,
    install_rx: Mutex<Option<Receiver<BlenderJobUpdate>>>,
    autoupdate_rx: Mutex<Option<Receiver<BlenderAutoUpdateMessage>>>,
    cleanup_rx: Mutex<Option<Receiver<Result<CleanupReport, String>>>>,
}

#[derive(Resource, Default)]
pub struct BlenderAutoUpdateState {
    last_check: Option<u64>,
}

const AUTO_UPDATE_INTERVAL_SECS: u64 = 6 * 60 * 60;

pub enum BlenderAutoUpdateMessage {
    Checking,
    UpdateStart { from: String },
    UpdatePhase { phase: InstallPhase },
    UpdateDone { from: String, to: String },
    UpdateFailed { from: String, error: String },
    Finished { summary: String },
}

struct UpdateTarget {
    old_name: String,
    new_install_name: String,
    daily: bool,
}

pub fn refresh_installed(state: &mut BlenderState) {
    let default_version = blenderup::config::default_version().ok().flatten();

    let mut versions: Vec<InstalledBlender> = blenderup::config::installed_versions()
        .unwrap_or_default()
        .into_iter()
        .map(|name| {
            let is_default = default_version.as_deref() == Some(name.as_str());
            InstalledBlender { name, is_default }
        })
        .collect();

    versions.sort_by(|left, right| blenderup::daily::human_sort_version(&right.name, &left.name));

    state.installed = versions;
    state.installed_dirty = true;
}

#[derive(Resource)]
pub struct BlendFileArgument(pub PathBuf);

pub fn blend_file_argument(args: impl Iterator<Item = String>) -> Option<PathBuf> {
    args.skip(1)
        .map(PathBuf::from)
        .find(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("blend"))
        })
}

pub fn open_startup_blend_file(
    argument: Option<Res<BlendFileArgument>>,
    mut state: ResMut<BlenderState>,
) {
    let Some(argument) = argument else {
        return;
    };

    open_blend_file_with_default(&argument.0, &mut state);
}

pub fn open_blend_file_with_default(path: &Path, state: &mut BlenderState) {
    match blenderup::config::resolve_executable(None) {
        Ok((executable, is_link)) => {
            let file = path.to_string_lossy().to_string();
            let version = blenderup::config::default_version()
                .ok()
                .flatten()
                .unwrap_or_else(|| "default".to_string());

            match blenderup::os::launch(&executable, &[file], None) {
                Ok(_) => {
                    let suffix = if is_link { " (linked)" } else { "" };
                    set_status(
                        state,
                        format!(
                            "Opening {} with Blender {version}{suffix}...",
                            display_name(path)
                        ),
                    );
                    info!(
                        "Opened {} with Blender {version}",
                        path.display()
                    );
                }
                Err(error) => {
                    set_status(
                        state,
                        format!("Failed to open {}: {error:#}", display_name(path)),
                    );
                    error!("Failed to open {}: {error:#}", path.display());
                }
            }
        }
        Err(error) => {
            set_status(state, format!("{error:#}"));
            warn!("Could not resolve default Blender: {error:#}");
        }
    }
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn request_remote_versions(state: &mut BlenderState) {
    let installed: HashSet<String> = state.installed.iter().map(|v| v.name.clone()).collect();

    let (sender, receiver) = channel();
    *remote_rx_lock(state) = Some(receiver);
    set_status(state, "Fetching available versions...".to_string());

    thread::spawn(move || {
        let now = unix_timestamp_now();
        let result = blenderup::daily::fetch_remote_section_blocking()
            .map(|section| map_remote_section(&section, &installed, now))
            .map_err(|error| format!("{:#}", error));

        let _ = sender.send(result);
    });
}

fn map_remote_section(
    section: &blenderup::daily::RemoteSection,
    installed: &HashSet<String>,
    now: u64,
) -> Vec<AvailableBlender> {
    let mut versions = Vec::new();

    for build in &section.stable {
        let tag = if blenderup::daily::is_lts(&build.version) {
            "LTS"
        } else {
            "Stable"
        };

        versions.push(AvailableBlender {
            install_name: build.version.clone(),
            display_name: build.version.clone(),
            tag: tag.to_string(),
            daily: false,
            is_installed: installed.contains(&build.version),
        });
    }

    for build in latest_daily_builds(&section.daily)
        .into_iter()
        .take(MAX_DAILY_ROWS)
    {
        let install_name = format!("{}-{}-{}", build.version, build.risk_id, build.hash);

        versions.push(AvailableBlender {
            install_name: install_name.clone(),
            display_name: format!("{}-{}", build.version, build.risk_id),
            tag: daily_tag(build, now),
            daily: true,
            is_installed: installed.contains(&install_name),
        });
    }

    versions
}

fn latest_daily_builds(
    builds: &[blenderup::daily::DailyBuild],
) -> Vec<&blenderup::daily::DailyBuild> {
    let mut seen = HashSet::new();
    let mut latest = Vec::new();

    for build in builds {
        let key = (build.version.as_str(), build.risk_id.as_str());
        if seen.insert(key) {
            latest.push(build);
        }
    }

    latest
}

fn daily_tag(build: &blenderup::daily::DailyBuild, now: u64) -> String {
    if build.file_mtime == 0 {
        return format!("{} - {}", build.branch, short_hash(&build.hash));
    }

    format!(
        "{} - {} - {}",
        relative_age(build.file_mtime, now),
        build.branch,
        short_hash(&build.hash)
    )
}

fn short_hash(hash: &str) -> &str {
    hash.get(0..7).unwrap_or(hash)
}

fn relative_age(mtime: u64, now: u64) -> String {
    let minutes = now.saturating_sub(mtime) / 60;

    if minutes < 1 {
        "just now".to_string()
    } else if minutes < 60 {
        format!("{}m ago", minutes)
    } else if minutes < 60 * 24 {
        format!("{}h ago", minutes / 60)
    } else {
        format!("{}d ago", minutes / (60 * 24))
    }
}

fn unix_timestamp_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

pub fn request_install(state: &mut BlenderState, version: String, daily: bool) {
    if install_rx_lock(state).is_some() {
        set_status(state, "An install is already running.".to_string());
        return;
    }

    let (sender, receiver) = channel();
    *install_rx_lock(state) = Some(receiver);
    state.progress = None;
    set_status(state, format!("Installing Blender {}...", version));

    let options = InstallOptions {
        daily,
        set_default: false,
        skip_checksum: false,
    };

    thread::spawn(move || {
        let result = blenderup::install::install_blocking(&version, options, |phase| {
            let _ = sender.send(BlenderJobUpdate::Progress(phase));
        });

        let _ = sender.send(BlenderJobUpdate::Finished(
            result.map_err(|error| format!("{:#}", error)),
        ));
    });
}

pub fn handle_blender_actions(
    buttons: Query<&BlenderActionButton, (With<Button>, Added<Pressed>)>,
    refresh_buttons: Query<(), (With<BlenderRefreshButton>, Added<Pressed>)>,
    cleanup_buttons: Query<(), (With<BlenderCleanupButton>, Added<Pressed>)>,
    mut state: ResMut<BlenderState>,
) {
    for _ in &refresh_buttons {
        request_remote_versions(&mut state);
    }

    for _ in &cleanup_buttons {
        request_cleanup(&mut state);
    }

    for button in &buttons {
        let version = button.version.clone();

        match button.action {
            BlenderAction::Open => open_blender(&mut state, &version),
            BlenderAction::MakeDefault => make_default_blender(&mut state, &version),
            BlenderAction::Remove => remove_blender(&mut state, &version),
            BlenderAction::Install => request_install(&mut state, version, button.daily),
        }
    }
}

fn open_blender(state: &mut BlenderState, version: &str) {
    match blenderup::config::resolve_executable(Some(version)) {
        Ok((executable, is_link)) => match blenderup::os::launch(&executable, &[], None) {
            Ok(_) => {
                let suffix = if is_link { " (linked)" } else { "" };
                set_status(state, format!("Launched Blender {}{}", version, suffix));
                info!("Launched Blender {} from {:?}", version, executable);
            }
            Err(error) => {
                set_status(
                    state,
                    format!("Failed to launch Blender {}: {:#}", version, error),
                );
                error!("Failed to launch Blender {}: {:#}", version, error);
            }
        },
        Err(error) => {
            set_status(state, format!("{:#}", error));
            error!("Failed to resolve Blender {}: {:#}", version, error);
        }
    }
}

fn make_default_blender(state: &mut BlenderState, version: &str) {
    match blenderup::config::set_default(version) {
        Ok(()) => {
            set_status(state, format!("Default Blender version set to {}", version));
            refresh_installed(state);
        }
        Err(error) => {
            set_status(state, format!("{:#}", error));
            error!("Failed to set default Blender version: {:#}", error);
        }
    }
}

fn remove_blender(state: &mut BlenderState, version: &str) {
    match blenderup::config::remove(version) {
        Ok(()) => {
            set_status(state, format!("Removed Blender {}", version));
            refresh_installed(state);
        }
        Err(error) => {
            set_status(state, format!("{:#}", error));
            error!("Failed to remove Blender {}: {:#}", version, error);
        }
    }
}

pub fn poll_blender_jobs(mut state: ResMut<BlenderState>) {
    let receiver = remote_rx_lock(&mut state).take();
    if let Some(receiver) = receiver {
        let mut result = None;
        while let Ok(latest) = receiver.try_recv() {
            result = Some(latest);
        }

        match result {
            Some(Ok(versions)) => {
                state.available = versions;
                state.available_dirty = true;
                state.last_checked = Some(unix_timestamp_now());
                set_status(&mut state, "Ready.".to_string());
            }
            Some(Err(error)) => {
                set_status(&mut state, format!("Failed to fetch versions: {}", error));
                warn!("Failed to fetch remote Blender versions: {}", error);
            }
            None => *remote_rx_lock(&mut state) = Some(receiver),
        }
    }

    let receiver = install_rx_lock(&mut state).take();
    if let Some(receiver) = receiver {
        let mut finished = None;
        let mut latest_progress = None;

        loop {
            match receiver.try_recv() {
                Ok(BlenderJobUpdate::Progress(phase)) => latest_progress = Some(phase),
                Ok(BlenderJobUpdate::Finished(result)) => {
                    finished = Some(result);
                    break;
                }
                Err(_) => break,
            }
        }

        match finished {
            Some(result) => {
                state.progress = None;

                match result {
                    Ok(outcome) if outcome.already_installed => {
                        set_status(
                            &mut state,
                            format!("Blender {} is already installed.", outcome.version),
                        );
                    }
                    Ok(outcome) => {
                        set_status(
                            &mut state,
                            format!("Blender {} installed successfully.", outcome.version),
                        );
                        refresh_installed(&mut state);
                    }
                    Err(error) => {
                        set_status(&mut state, format!("Install failed: {}", error));
                        error!("Blender install failed: {}", error);
                    }
                }
            }
            None => {
                *install_rx_lock(&mut state) = Some(receiver);

                if let Some(phase) = latest_progress {
                    state.progress = Some(phase.clone());
                    set_status(&mut state, describe_progress(&phase));
                }
            }
        }
    }
}

fn remote_rx_lock(
    state: &mut BlenderState,
) -> MutexGuard<'_, Option<Receiver<Result<Vec<AvailableBlender>, String>>>> {
    state
        .remote_rx
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn install_rx_lock(state: &mut BlenderState) -> MutexGuard<'_, Option<Receiver<BlenderJobUpdate>>> {
    state
        .install_rx
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn auto_rx_lock(
    state: &mut BlenderState,
) -> MutexGuard<'_, Option<Receiver<BlenderAutoUpdateMessage>>> {
    state
        .autoupdate_rx
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn describe_progress(phase: &InstallPhase) -> String {
    match phase {
        InstallPhase::Downloading {
            downloaded,
            total: Some(total),
        } => {
            let percent = if *total > 0 {
                (*downloaded as f32 / *total as f32) * 100.0
            } else {
                0.0
            };
            format!("Downloading... {:.0}%", percent)
        }
        InstallPhase::Downloading { .. } => "Downloading...".to_string(),
        InstallPhase::Verifying => "Verifying checksum...".to_string(),
        InstallPhase::Extracting => "Extracting...".to_string(),
    }
}

pub fn set_status(state: &mut BlenderState, message: String) {
    if state.status != message {
        state.status = message;
    }
}

pub fn tick_auto_update(
    mut state: ResMut<BlenderState>,
    mut auto: ResMut<BlenderAutoUpdateState>,
) {
    if auto_rx_lock(&mut state).is_some() || install_rx_lock(&mut state).is_some() {
        return;
    }

    let now = unix_timestamp_now();
    let due = match auto.last_check {
        Some(last) => now.saturating_sub(last) >= AUTO_UPDATE_INTERVAL_SECS,
        None => true,
    };
    if !due {
        return;
    }
    auto.last_check = Some(now);

    let (sender, receiver) = channel();
    *auto_rx_lock(&mut state) = Some(receiver);

    thread::spawn(move || run_auto_update_pass(sender));
}

pub fn poll_auto_update(mut state: ResMut<BlenderState>) {
    let Some(receiver) = auto_rx_lock(&mut state).take() else {
        return;
    };

    let mut finished = None;
    loop {
        match receiver.try_recv() {
            Ok(BlenderAutoUpdateMessage::Finished { summary }) => {
                finished = Some(summary);
                break;
            }
            Ok(message) => apply_auto_update_message(&mut state, message),
            Err(_) => break,
        }
    }

    if let Some(summary) = finished {
        state.progress = None;
        refresh_installed(&mut state);
        set_status(&mut state, summary);
    } else {
        *auto_rx_lock(&mut state) = Some(receiver);
    }
}

fn apply_auto_update_message(state: &mut BlenderState, message: BlenderAutoUpdateMessage) {
    match message {
        BlenderAutoUpdateMessage::Checking => {
            set_status(state, "Checking for Blender updates...".to_string());
        }
        BlenderAutoUpdateMessage::UpdateStart { from } => {
            state.progress = None;
            set_status(state, format!("Updating Blender {from}..."));
        }
        BlenderAutoUpdateMessage::UpdatePhase { phase } => {
            state.progress = Some(phase);
        }
        BlenderAutoUpdateMessage::UpdateDone { from, to } => {
            state.progress = None;
            refresh_installed(state);
            set_status(state, format!("Blender {from} updated to {to}."));
        }
        BlenderAutoUpdateMessage::UpdateFailed { from, error } => {
            state.progress = None;
            set_status(state, format!("Failed to update {from}: {error}"));
        }
        BlenderAutoUpdateMessage::Finished { .. } => {}
    }
}

pub fn checked_label(state: &BlenderState) -> String {
    match state.last_checked {
        Some(checked) => format!("Checked {}", relative_age(checked, unix_timestamp_now())),
        None => "Not checked yet.".to_string(),
    }
}

fn run_auto_update_pass(sender: Sender<BlenderAutoUpdateMessage>) {
    let _ = sender.send(BlenderAutoUpdateMessage::Checking);

    let platform = match blenderup::os::detect_platform() {
        Ok(platform) => platform,
        Err(error) => {
            warn!("Blender auto-update: {error:#}");
            let _ = sender.send(BlenderAutoUpdateMessage::Finished {
                summary: format!("Update check failed: {error:#}"),
            });
            return;
        }
    };

    let installed = blenderup::config::installed_versions().unwrap_or_default();

    if installed.is_empty() {
        let _ = sender.send(BlenderAutoUpdateMessage::Finished {
            summary: "No Blender versions installed.".to_string(),
        });
        return;
    }

    let default_version = blenderup::config::default_version().ok().flatten();

    let mut targets = daily_update_targets(&installed);
    targets.extend(stable_update_targets(&installed, &platform));

    let mut updated = 0;
    let mut failed = 0;

    for target in targets {
        let _ = sender.send(BlenderAutoUpdateMessage::UpdateStart {
            from: target.old_name.clone(),
        });

        let outcome = blenderup::install::install_blocking(
            &target.new_install_name,
            InstallOptions {
                daily: target.daily,
                set_default: false,
                skip_checksum: false,
            },
            |phase| {
                let _ = sender.send(BlenderAutoUpdateMessage::UpdatePhase { phase });
            },
        );

        let new_name = match outcome {
            Ok(outcome) => outcome.version,
            Err(error) => {
                failed += 1;
                warn!(
                    "Blender auto-update failed to install {}: {error:#}",
                    target.new_install_name
                );
                let _ = sender.send(BlenderAutoUpdateMessage::UpdateFailed {
                    from: target.old_name.clone(),
                    error: format!("{error:#}"),
                });
                continue;
            }
        };

        if let Err(error) = blenderup::config::remove(&target.old_name) {
            failed += 1;
            warn!(
                "Blender auto-update could not remove {}: {error:#}",
                target.old_name
            );
            let _ = sender.send(BlenderAutoUpdateMessage::UpdateFailed {
                from: target.old_name.clone(),
                error: format!(
                    "new version is installed but the old one could not be removed (is Blender running?): {error:#}"
                ),
            });
            continue;
        }

        if default_version.as_deref() == Some(target.old_name.as_str())
            && let Err(error) = blenderup::config::set_default(&new_name)
        {
            warn!("Blender auto-update could not set default to {new_name}: {error:#}");
        }

        updated += 1;
        let _ = sender.send(BlenderAutoUpdateMessage::UpdateDone {
            from: target.old_name.clone(),
            to: new_name,
        });
    }

    let summary = if failed > 0 {
        format!("Update check finished. {updated} updated, {failed} failed.")
    } else if updated > 0 {
        format!("Updated {updated} Blender version(s).")
    } else {
        "Blender is up to date.".to_string()
    };

    let _ = sender.send(BlenderAutoUpdateMessage::Finished { summary });
}

fn daily_update_targets(installed: &[String]) -> Vec<UpdateTarget> {
    let mut targets = Vec::new();

    let daily_names: Vec<&String> = installed
        .iter()
        .filter(|name| parse_daily_name(name).is_some())
        .collect();
    if daily_names.is_empty() {
        return targets;
    }

    let builds = match blenderup::daily::fetch_remote_section_blocking() {
        Ok(section) => section.daily,
        Err(error) => {
            warn!("Blender auto-update could not fetch daily builds: {error:#}");
            return targets;
        }
    };

    for name in daily_names {
        let Some((version, risk, hash)) = parse_daily_name(name) else {
            continue;
        };

        let Some(newest) = builds
            .iter()
            .find(|build| build.version == version && build.risk_id == risk)
        else {
            continue;
        };

        if newest.hash == hash {
            continue;
        }

        targets.push(UpdateTarget {
            old_name: name.clone(),
            new_install_name: format!("{}-{}-{}", newest.version, newest.risk_id, newest.hash),
            daily: true,
        });
    }

    targets
}

fn stable_update_targets(
    installed: &[String],
    platform: &blenderup::os::Platform,
) -> Vec<UpdateTarget> {
    let mut targets = Vec::new();

    let stable_names: Vec<&String> = installed
        .iter()
        .filter(|name| parse_daily_name(name).is_none())
        .filter(|name| name.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .collect();
    if stable_names.is_empty() {
        return targets;
    }

    let listing = match blenderup::archive::fetch_all_versions_blocking(
        blenderup::version::OFFICIAL_URL,
        platform,
    ) {
        Ok(listing) => listing,
        Err(error) => {
            warn!("Blender auto-update could not fetch the release archive: {error:#}");
            return targets;
        }
    };

    for name in stable_names {
        let Some(series) = version_series(name) else {
            continue;
        };

        let Some(latest) = listing
            .versions
            .iter()
            .find(|version| version_series(version).as_deref() == Some(series.as_str()))
        else {
            continue;
        };

        if latest == name {
            continue;
        }

        targets.push(UpdateTarget {
            old_name: name.clone(),
            new_install_name: latest.clone(),
            daily: false,
        });
    }

    targets
}

fn parse_daily_name(name: &str) -> Option<(String, String, String)> {
    let (prefix, hash) = name.rsplit_once('-')?;
    let (version, risk) = prefix.rsplit_once('-')?;

    if version.is_empty() || risk.is_empty() || hash.is_empty() {
        return None;
    }

    Some((version.to_string(), risk.to_string(), hash.to_string()))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CleanupReport {
    pub removed_versions: Vec<String>,
    pub failed_removals: Vec<String>,
    pub removed_links: Vec<String>,
    pub cleared_default: bool,
}

pub fn request_cleanup(state: &mut BlenderState) {
    if cleanup_rx_lock(state).is_some() {
        set_status(state, "A cleanup is already running.".to_string());
        return;
    }

    let (sender, receiver) = channel();
    *cleanup_rx_lock(state) = Some(receiver);
    set_status(state, "Cleaning up...".to_string());

    thread::spawn(move || {
        let _ = sender.send(cleanup().map_err(|error| format!("{error:#}")));
    });
}

pub fn poll_cleanup(mut state: ResMut<BlenderState>) {
    let Some(receiver) = cleanup_rx_lock(&mut state).take() else {
        return;
    };

    let Ok(result) = receiver.try_recv() else {
        *cleanup_rx_lock(&mut state) = Some(receiver);
        return;
    };

    match result {
        Ok(report) => {
            refresh_installed(&mut state);
            let summary = cleanup_summary(&report);
            set_status(&mut state, summary.clone());
            info!("{}", summary);
        }
        Err(error) => {
            set_status(&mut state, format!("Cleanup failed: {error}"));
            error!("Blender cleanup failed: {error}");
        }
    }
}

fn cleanup_summary(report: &CleanupReport) -> String {
    if report.removed_versions.is_empty()
        && report.removed_links.is_empty()
        && !report.cleared_default
        && report.failed_removals.is_empty()
    {
        return "Nothing to clean up.".to_string();
    }

    let mut parts = Vec::new();

    if !report.removed_versions.is_empty() {
        parts.push(format!(
            "removed {} old or broken version(s)",
            report.removed_versions.len()
        ));
    }
    if !report.removed_links.is_empty() {
        parts.push(format!(
            "removed {} broken link(s)",
            report.removed_links.len()
        ));
    }
    if report.cleared_default {
        parts.push("cleared the stale default version".to_string());
    }
    if !report.failed_removals.is_empty() {
        parts.push(format!(
            "{} could not be removed (is Blender running?)",
            report.failed_removals.len()
        ));
    }

    format!("Cleaned up: {}.", parts.join(", "))
}

fn cleanup_rx_lock(
    state: &mut BlenderState,
) -> MutexGuard<'_, Option<Receiver<Result<CleanupReport, String>>>> {
    state
        .cleanup_rx
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

pub fn cleanup() -> anyhow::Result<CleanupReport> {
    let mut report = CleanupReport::default();

    let installed = blenderup::config::installed_versions().unwrap_or_default();
    let app_root = blenderup::config::get_app_root()?;

    for name in broken_version_names(&installed, &app_root) {
        match blenderup::config::remove(&name) {
            Ok(()) => report.removed_versions.push(name),
            Err(error) => {
                warn!("Cleanup could not remove broken version {name}: {error:#}");
                report.failed_removals.push(name);
            }
        }
    }

    for name in superseded_daily_names(&installed, &app_root) {
        match blenderup::config::remove(&name) {
            Ok(()) => report.removed_versions.push(name),
            Err(error) => {
                warn!("Cleanup could not remove old daily {name}: {error:#}");
                report.failed_removals.push(name);
            }
        }
    }

    drop_stale_settings(&mut report)?;

    Ok(report)
}

fn broken_version_names(installed: &[String], app_root: &Path) -> Vec<String> {
    installed
        .iter()
        .filter(|name| {
            blenderup::os::get_bin_path(&app_root.join("versions").join(name)).is_err()
        })
        .cloned()
        .collect()
}

fn superseded_daily_names(installed: &[String], app_root: &Path) -> Vec<String> {
    let mut daily_groups: HashMap<(String, String), Vec<(String, SystemTime)>> = HashMap::new();

    for name in installed {
        let Some((version, risk, _hash)) = parse_daily_name(name) else {
            continue;
        };

        let modified = fs::metadata(app_root.join("versions").join(name))
            .and_then(|metadata| metadata.modified())
            .unwrap_or(UNIX_EPOCH);

        daily_groups
            .entry((version, risk))
            .or_default()
            .push((name.clone(), modified));
    }

    let mut superseded = Vec::new();

    for (_, mut group) in daily_groups {
        group.sort_by(|left, right| right.1.cmp(&left.1));
        superseded.extend(group.into_iter().skip(1).map(|(name, _)| name));
    }

    superseded
}

fn drop_stale_settings(report: &mut CleanupReport) -> anyhow::Result<()> {
    let mut settings = blenderup::config::load().unwrap_or_default();

    let broken_links: Vec<String> = settings
        .links
        .iter()
        .filter(|(_, entry)| !entry.path.exists())
        .map(|(name, _)| name.clone())
        .collect();

    for name in &broken_links {
        settings.links.remove(name);
        report.removed_links.push(name.clone());
    }

    if let Some(default) = settings.default_version.clone() {
        let app_root = blenderup::config::get_app_root()?;
        let folder_exists = app_root.join("versions").join(&default).is_dir();
        let link_exists = settings.links.contains_key(&default);

        if !folder_exists && !link_exists {
            settings.default_version = None;
            report.cleared_default = true;
        }
    }

    if !broken_links.is_empty() || report.cleared_default {
        blenderup::config::save(&settings)?;
    }

    Ok(())
}

fn version_series(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major = parts.next()?;
    let minor = parts.next()?;

    let digits = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    if !digits(major) || !digits(minor) {
        return None;
    }

    Some(format!("{major}.{minor}"))
}

pub fn take_installed_dirty(state: &mut BlenderState) -> bool {
    std::mem::take(&mut state.installed_dirty)
}

pub fn take_available_dirty(state: &mut BlenderState) -> bool {
    std::mem::take(&mut state.available_dirty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use blenderup::daily::{DailyBuild, RemoteSection};

    fn daily_build(version: &str, risk: &str, branch: &str, hash: &str, mtime: u64) -> DailyBuild {
        DailyBuild {
            url: String::new(),
            version: version.to_string(),
            risk_id: risk.to_string(),
            branch: branch.to_string(),
            hash: hash.to_string(),
            platform: "windows".to_string(),
            architecture: "amd64".to_string(),
            file_name: String::new(),
            file_mtime: mtime,
            file_extension: "zip".to_string(),
            checksum: None,
        }
    }

    #[test]
    fn test_map_remote_section_keeps_latest_daily_per_version() {
        let now: u64 = 60 * 60 * 24 * 500;
        let hour: u64 = 60 * 60;
        let day: u64 = 60 * 60 * 24;

        let section = RemoteSection {
            stable: vec![],
            daily: vec![
                daily_build("5.2.0", "alpha", "main", "aaa1111", now - 4 * hour),
                daily_build("5.1.0", "beta", "v51", "ccc3333", now - 2 * day),
                daily_build("5.2.0", "alpha", "main", "bbb2222", now - 4 * day),
            ],
        };

        let versions = map_remote_section(&section, &HashSet::new(), now);
        let dailies: Vec<&AvailableBlender> = versions.iter().filter(|v| v.daily).collect();

        assert_eq!(dailies.len(), 2, "stale duplicate alpha must be dropped");

        let alpha = dailies
            .iter()
            .find(|v| v.display_name == "5.2.0-alpha")
            .expect("alpha row should exist");
        assert_eq!(alpha.install_name, "5.2.0-alpha-aaa1111");
        assert!(alpha.tag.contains("4h ago"));

        let beta = dailies
            .iter()
            .find(|v| v.display_name == "5.1.0-beta")
            .expect("beta row should exist");
        assert_eq!(beta.install_name, "5.1.0-beta-ccc3333");

        assert_eq!(
            versions.first().map(|v| v.display_name.as_str()),
            Some("5.2.0-alpha"),
            "newest build comes first"
        );
    }

    #[test]
    fn test_blend_file_argument() {
        let temp = tempfile::tempdir().unwrap();
        let blend_file = temp.path().join("scene.blend");
        fs::File::create(&blend_file).unwrap();
        let text_file = temp.path().join("notes.txt");
        fs::File::create(&text_file).unwrap();

        let args = vec![
            "wizard.exe".to_string(),
            blend_file.to_string_lossy().to_string(),
            text_file.to_string_lossy().to_string(),
        ];
        assert_eq!(
            blend_file_argument(args.into_iter()),
            Some(blend_file.clone())
        );

        let args = vec![
            "wizard.exe".to_string(),
            text_file.to_string_lossy().to_string(),
        ];
        assert_eq!(blend_file_argument(args.into_iter()), None);

        assert_eq!(blend_file_argument(std::iter::empty()), None);
    }

    #[test]
    fn test_parse_daily_name() {
        assert_eq!(
            parse_daily_name("5.2.0-alpha-f399cca"),
            Some((
                "5.2.0".to_string(),
                "alpha".to_string(),
                "f399cca".to_string()
            ))
        );
        assert_eq!(
            parse_daily_name("4.5.7-candidate-abc1234"),
            Some((
                "4.5.7".to_string(),
                "candidate".to_string(),
                "abc1234".to_string()
            ))
        );

        assert_eq!(parse_daily_name("5.0.0"), None);
        assert_eq!(parse_daily_name("custom-build"), None);
        assert_eq!(parse_daily_name(""), None);
    }

    #[test]
    fn test_version_series() {
        assert_eq!(version_series("5.0.0"), Some("5.0".to_string()));
        assert_eq!(version_series("3.6.23"), Some("3.6".to_string()));
        assert_eq!(version_series("5.0"), Some("5.0".to_string()));

        assert_eq!(version_series("5"), None);
        assert_eq!(version_series("custom-build-v1"), None);
        assert_eq!(version_series(""), None);
    }

    #[test]
    fn test_cleanup_removes_broken_versions_and_stale_settings() -> Result<(), Box<dyn std::error::Error>> {
        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _lock = ENV_LOCK.lock().unwrap();

        struct ResetEnv;
        impl Drop for ResetEnv {
            fn drop(&mut self) {
                unsafe { std::env::remove_var("BLENDERUP_ROOT") };
            }
        }

        let temp = tempfile::tempdir()?;
        unsafe { std::env::set_var("BLENDERUP_ROOT", temp.path()) };
        let _reset = ResetEnv;

        let versions = temp.path().join("versions");

        let healthy = versions.join("5.0.0");
        fs::create_dir_all(&healthy)?;
        if cfg!(target_os = "macos") {
            let executable = healthy.join("Blender.app/Contents/MacOS/Blender");
            fs::create_dir_all(executable.parent().unwrap())?;
            fs::File::create(executable)?;
        } else if cfg!(windows) {
            fs::File::create(healthy.join("blender.exe"))?;
        } else {
            fs::File::create(healthy.join("blender"))?;
        }

        let broken = versions.join("6.0.0-broken");
        fs::create_dir_all(&broken)?;

        blenderup::config::save(&blenderup::config::Settings {
            default_version: Some("9.9.9-phantom".to_string()),
            links: HashMap::from([(
                "old-link".to_string(),
                blenderup::config::LinkedEntry {
                    path: temp.path().join("nowhere").join("blender.exe"),
                    detected_version: None,
                },
            )]),
        })?;

        let report = cleanup()?;

        assert_eq!(report.removed_versions, vec!["6.0.0-broken".to_string()]);
        assert_eq!(report.removed_links, vec!["old-link".to_string()]);
        assert!(report.cleared_default);
        assert!(report.failed_removals.is_empty());

        assert!(healthy.is_dir());
        assert!(!broken.is_dir());

        let settings = blenderup::config::load()?;
        assert_eq!(settings.default_version, None);
        assert!(settings.links.is_empty());

        Ok(())
    }

    #[test]
    fn test_cleanup_summary() {
        let mut report = CleanupReport::default();
        assert_eq!(cleanup_summary(&report), "Nothing to clean up.");

        report.removed_versions = vec!["5.2.0-alpha-aaa".to_string(), "6.0.0-broken".to_string()];
        report.removed_links = vec!["old-link".to_string()];
        report.cleared_default = true;

        assert_eq!(
            cleanup_summary(&report),
            "Cleaned up: removed 2 old or broken version(s), removed 1 broken link(s), cleared the stale default version."
        );
    }

    #[test]
    fn test_checked_label_without_check() {
        let state = BlenderState::default();
        assert_eq!(checked_label(&state), "Not checked yet.");
    }

    #[test]
    fn test_relative_age() {
        let now: u64 = 60 * 60 * 24 * 500;

        assert_eq!(relative_age(now, now), "just now");
        assert_eq!(relative_age(now - 30, now), "just now");
        assert_eq!(relative_age(now - 5 * 60, now), "5m ago");
        assert_eq!(relative_age(now - 59 * 60, now), "59m ago");
        assert_eq!(relative_age(now - 3 * 60 * 60, now), "3h ago");
        assert_eq!(relative_age(now - 23 * 60 * 60, now), "23h ago");
        assert_eq!(relative_age(now - 2 * 60 * 60 * 24, now), "2d ago");
        assert_eq!(relative_age(now - 400 * 60 * 60 * 24, now), "400d ago");

        assert_eq!(relative_age(now + 999, now), "just now", "future mtime clamps");
    }
}
