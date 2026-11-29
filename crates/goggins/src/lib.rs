use std::path::{Path, PathBuf};

const LIBRARY_DATABASE: &str = "galaxy-2.0.db";

pub fn storage_dir() -> Option<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")?;
    let dir = Path::new(&local_app_data)
        .join("GOG.com")
        .join("Galaxy")
        .join("storage");

    dir.is_dir().then_some(dir)
}

pub fn database_path() -> Option<PathBuf> {
    let path = storage_dir()?.join(LIBRARY_DATABASE);

    path.is_file().then_some(path)
}
