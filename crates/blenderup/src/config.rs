use crate::os;
use crate::version;
use anyhow::{Context, Result, bail, ensure};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LinkedEntry {
    pub path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detected_version: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Settings {
    pub default_version: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub links: HashMap<String, LinkedEntry>,
}

pub fn get_app_root() -> Result<PathBuf> {
    if let Ok(root) = std::env::var("BLENDERUP_ROOT") {
        return Ok(PathBuf::from(root));
    }

    let base_dirs = BaseDirs::new().context("Could not determine home directory")?;
    Ok(base_dirs.data_local_dir().join("blenderup"))
}

pub fn get_config_dir() -> Result<PathBuf> {
    let root = get_app_root()?;
    let config_dir = root.join("config");

    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)?;
    }
    Ok(config_dir)
}

pub fn load() -> Result<Settings> {
    let config_path = get_config_dir()?.join("settings.toml");
    if !config_path.exists() {
        return Ok(Settings::default());
    }

    let content = fs::read_to_string(config_path)?;
    let settings: Settings = toml::from_str(&content).context("Failed to parse settings.toml")?;

    Ok(settings)
}

pub fn save(settings: &Settings) -> Result<()> {
    let config_path = get_config_dir()?.join("settings.toml");
    let content = toml::to_string_pretty(settings)?;
    fs::write(config_path, content)?;
    Ok(())
}

pub fn is_version_or_link_installed(v: &str) -> Result<bool> {
    let install_dir = get_app_root()?.join("versions").join(v);
    if install_dir.is_dir() {
        return Ok(true);
    }

    let settings = load().unwrap_or_default();
    Ok(settings.links.contains_key(v))
}

pub fn get_executable_for_version(v: &str) -> Result<(PathBuf, bool)> {
    let settings = load().unwrap_or_default();
    if let Some(entry) = settings.links.get(v) {
        if !entry.path.exists() {
            bail!(
                "Linked Blender '{}' executable does not exist at: {:?}",
                v,
                entry.path
            );
        }
        return Ok((entry.path.clone(), true));
    }

    let install_dir = get_app_root()?.join("versions").join(v);
    if !install_dir.is_dir() {
        bail!("Blender {} is not installed or linked.", v);
    }

    let bin_path = os::get_bin_path(&install_dir)?;
    Ok((bin_path, false))
}

pub fn installed_versions() -> Result<Vec<String>> {
    let versions_dir = get_app_root()?.join("versions");

    let mut versions = Vec::new();
    if versions_dir.is_dir() {
        for entry in fs::read_dir(&versions_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();

            if entry.file_type()?.is_dir() && !name.starts_with('.') {
                versions.push(name);
            }
        }
    }
    Ok(versions)
}

pub fn resolve_executable(target_version: Option<&str>) -> Result<(PathBuf, bool)> {
    let version = match target_version {
        Some(v) => v.to_string(),
        None => load()?
            .default_version
            .context("No version specified and no default version set.")?,
    };

    let version = if version == "daily" {
        version::find_latest_daily_installed()?
    } else {
        version
    };

    get_executable_for_version(&version)
}

pub fn set_default(version: &str) -> Result<()> {
    version::validate_link_name(version)?;

    if !is_version_or_link_installed(version)? {
        bail!(
            "Version or link '{}' is not installed. Please install or link it first.",
            version
        );
    }

    let mut settings = load()?;
    settings.default_version = Some(version.to_string());
    save(&settings)
}

pub fn default_version() -> Result<Option<String>> {
    Ok(load()?.default_version)
}

pub fn link(path_str: &str, as_name: &str, force: bool) -> Result<LinkedEntry> {
    version::validate_link_name(as_name)?;

    let exec_path = os::normalize_executable_path(path_str)?;

    ensure!(
        exec_path.exists(),
        "Executable does not exist at: {:?}",
        exec_path
    );
    ensure!(
        exec_path.is_file(),
        "Path is not a regular file: {:?}",
        exec_path
    );

    verify_executable_permission(&exec_path)?;

    let install_dir = get_app_root()?.join("versions").join(as_name);
    ensure!(
        !install_dir.is_dir(),
        "An installed version named '{}' already exists. Cannot link with this name.",
        as_name
    );

    let mut settings = load()?;
    ensure!(
        force || !settings.links.contains_key(as_name),
        "A link named '{}' already exists. Use force to overwrite.",
        as_name
    );

    let detected_version = os::detect_blender_version(&exec_path);
    let entry = LinkedEntry {
        path: exec_path,
        detected_version,
    };
    settings.links.insert(as_name.to_string(), entry.clone());
    save(&settings)?;

    Ok(entry)
}

pub fn remove(target_version: &str) -> Result<()> {
    version::validate_link_name(target_version)?;

    let mut settings = load().unwrap_or_default();
    let is_linked = settings.links.contains_key(target_version);

    let install_dir = get_app_root()?.join("versions").join(target_version);
    let is_installed = install_dir.is_dir();

    ensure!(
        is_installed || is_linked,
        "Version or link '{}' is not installed.",
        target_version
    );

    if is_linked {
        settings.links.remove(target_version);
        clear_default_if_matches(target_version, &mut settings);
        save(&settings)?;
    } else {
        fs::remove_dir_all(&install_dir).context("Failed to remove directory")?;

        if clear_default_if_matches(target_version, &mut settings) {
            save(&settings)?;
        }
    }

    Ok(())
}

fn clear_default_if_matches(version: &str, settings: &mut Settings) -> bool {
    if settings.default_version.as_deref() == Some(version) {
        settings.default_version = None;
        true
    } else {
        false
    }
}

fn verify_executable_permission(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(path)?;
        if metadata.permissions().mode() & 0o111 == 0 {
            bail!("File is not executable: {:?}", path);
        }
    }

    #[cfg(not(unix))]
    let _ = path;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::Mutex;
    use tempfile::tempdir;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    struct ScopedEnv {
        key: String,
        original: Option<String>,
    }

    impl ScopedEnv {
        fn new(key: &str, value: &str) -> Self {
            let original = env::var(key).ok();
            unsafe {
                env::set_var(key, value);
            }
            Self {
                key: key.to_string(),
                original,
            }
        }
    }

    impl Drop for ScopedEnv {
        fn drop(&mut self) {
            unsafe {
                match &self.original {
                    Some(v) => env::set_var(&self.key, v),
                    None => env::remove_var(&self.key),
                }
            }
        }
    }

    #[test]
    fn test_save_and_load_settings() -> Result<()> {
        let _lock = ENV_LOCK.lock();

        let temp_dir = tempdir()?;
        let _env_guard = ScopedEnv::new("BLENDERUP_ROOT", temp_dir.path().to_str().unwrap());

        let settings = Settings {
            default_version: Some("4.2.0".to_string()),
            ..Default::default()
        };
        save(&settings)?;

        let config_path = temp_dir.path().join("config").join("settings.toml");
        assert!(config_path.exists());

        let loaded = load()?;
        assert_eq!(loaded.default_version, Some("4.2.0".to_string()));

        Ok(())
    }

    #[test]
    fn test_load_empty_returns_default() -> Result<()> {
        let _lock = ENV_LOCK.lock();

        let temp_dir = tempdir()?;
        let _env_guard = ScopedEnv::new("BLENDERUP_ROOT", temp_dir.path().to_str().unwrap());

        let loaded = load()?;
        assert_eq!(loaded.default_version, None);

        Ok(())
    }

    #[test]
    fn test_installed_versions_scans_directory() -> Result<()> {
        let _lock = ENV_LOCK.lock();

        let temp_dir = tempdir()?;
        let _env_guard = ScopedEnv::new("BLENDERUP_ROOT", temp_dir.path().to_str().unwrap());

        let versions_dir = temp_dir.path().join("versions");
        fs::create_dir_all(versions_dir.join("4.2.0"))?;
        fs::create_dir_all(versions_dir.join("5.0.0"))?;
        fs::create_dir_all(versions_dir.join(".hidden"))?;
        fs::File::create(versions_dir.join("stray-file"))?;

        let mut versions = installed_versions()?;
        versions.sort();

        assert_eq!(versions, vec!["4.2.0".to_string(), "5.0.0".to_string()]);

        Ok(())
    }
}
