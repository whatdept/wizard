use std::path::{Path, PathBuf};

const MANIFEST_EXTENSION: &str = "item";

pub fn manifests_dir() -> Option<PathBuf> {
    let program_data = std::env::var_os("PROGRAMDATA")?;
    let dir = Path::new(&program_data)
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");

    dir.is_dir().then_some(dir)
}

pub fn installed_manifests() -> Vec<PathBuf> {
    let Some(dir) = manifests_dir() else {
        return Vec::new();
    };

    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == MANIFEST_EXTENSION)
        })
        .collect()
}
