mod vdf;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use vdf::VdfEntry;

#[derive(Debug, Clone, Default)]
pub struct InstalledGame {
    pub app_id: u64,
    pub name: String,
    pub install_dir: String,
    pub library: PathBuf,
}

const LIBRARY_FOLDERS_FILE: &str = "libraryfolders.vdf";
const MANIFEST_PREFIX: &str = "appmanifest_";
const MANIFEST_EXTENSION: &str = "acf";

pub fn launch(game: &InstalledGame) -> std::io::Result<Child> {
    launch_app_id(game.app_id)
}

pub fn launch_app_id(app_id: u64) -> std::io::Result<Child> {
    let uri = format!("steam://rungameid/{app_id}");
    launch_uri(&uri)
}

#[cfg(windows)]
fn launch_uri(uri: &str) -> std::io::Result<Child> {
    Command::new("cmd").args(["/C", "start", "", uri]).spawn()
}

#[cfg(target_os = "macos")]
fn launch_uri(uri: &str) -> std::io::Result<Child> {
    Command::new("open").arg(uri).spawn()
}

#[cfg(target_os = "linux")]
fn launch_uri(uri: &str) -> std::io::Result<Child> {
    Command::new("xdg-open").arg(uri).spawn()
}

pub fn installed_games() -> Vec<InstalledGame> {
    let mut games = Vec::new();
    let mut seen_app_ids = HashSet::new();

    for library in library_folders() {
        scan_library(&library, &mut games, &mut seen_app_ids);
    }

    games.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));

    games
}

fn scan_library(
    library: &Path,
    games: &mut Vec<InstalledGame>,
    seen_app_ids: &mut HashSet<u64>,
) {
    let Ok(entries) = fs::read_dir(library) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_name) = path.file_name() else {
            continue;
        };

        let file_name = file_name.to_string_lossy();
        let Some(app_id) = manifest_app_id(&file_name) else {
            continue;
        };

        if !seen_app_ids.insert(app_id) {
            continue;
        }

        let Some(game) = parse_manifest(path, app_id, library) else {
            continue;
        };

        games.push(game);
    }
}

fn manifest_app_id(file_name: &str) -> Option<u64> {
    let name = file_name.strip_prefix(MANIFEST_PREFIX)?;
    let name = name.strip_suffix(&format!(".{MANIFEST_EXTENSION}"))?;

    name.parse().ok()
}

fn parse_manifest(
    path: PathBuf,
    app_id: u64,
    library: &Path,
) -> Option<InstalledGame> {
    let content = fs::read_to_string(path).ok()?;
    let manifest = vdf::parse(&content)?;

    let app_id = manifest.string("appid")?.parse().ok().unwrap_or(app_id);
    let name = manifest.string("name")?.to_string();
    let install_dir = manifest.string("installdir")?.to_string();

    if manifest.string("LastOwner") == Some("0") {
        return None;
    }

    Some(InstalledGame {
        app_id,
        name,
        install_dir,
        library: library.to_path_buf(),
    })
}

pub fn library_folders() -> Vec<PathBuf> {
    let Some(steam_dir) = installation_dir() else {
        return Vec::new();
    };

    let mut folders = Vec::new();

    let primary = steam_dir.join("steamapps");
    if primary.is_dir() {
        folders.push(primary.clone());
    }

    let library_folders_file = primary.join(LIBRARY_FOLDERS_FILE);

    if let Some(library_folders) = parse_library_folders(&library_folders_file) {
        for folder in library_folders {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }

    folders
}

fn parse_library_folders(path: &Path) -> Option<Vec<PathBuf>> {
    let content = fs::read_to_string(path).ok()?;
    let root = vdf::parse(&content)?;

    let mut folders = Vec::new();

    let VdfEntry { value, .. } = &root;
    let vdf::VdfValue::Table(library_folders) = value else {
        return Some(folders);
    };

    for entry in library_folders {
        let VdfEntry { value, .. } = entry;
        let vdf::VdfValue::Table(fields) = value else {
            continue;
        };

        let Some(VdfEntry {
            value: vdf::VdfValue::String(path),
            ..
        }) = fields.iter().find(|field| field.key == "path")
        else {
            continue;
        };

        let steamapps = PathBuf::from(path).join("steamapps");
        if steamapps.is_dir() {
            folders.push(steamapps);
        }
    }

    Some(folders)
}

pub fn installation_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        windows_registry_path().or_else(|| {
            let program_files = std::env::var_os("ProgramFiles(x86)")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("ProgramFiles").map(PathBuf::from))?;

            let default = program_files.join("Steam");
            default.is_dir().then_some(default)
        })
    }

    #[cfg(target_os = "macos")]
    {
        default_install_dir("~/Library/Application Support/Steam")
    }

    #[cfg(target_os = "linux")]
    {
        default_install_dir("~/.steam/steam")
    }
}

#[cfg(windows)]
fn windows_registry_path() -> Option<PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let steam = hkcu
        .open_subkey(r"Software\Valve\Steam")
        .ok()?;

    let path: String = steam.get_value("SteamPath").ok()?;
    let path = PathBuf::from(path);

    path.is_dir().then_some(path)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn default_install_dir(pattern: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let stub = PathBuf::from(pattern);
    let expanded = if pattern.starts_with("~/") {
        home.join(stub.strip_prefix("~/").ok()?)
    } else {
        stub
    };

    expanded.is_dir().then_some(expanded)
}

#[cfg(test)]
mod tests {
    use crate::vdf::{self, VdfEntry};
    use crate::{manifest_app_id, parse_manifest, InstalledGame};

    const LIBRARY_FOLDERS: &str = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam\\steamapps"
		"label"		""
		"contentid"		"8689675395193554440"
		"totalsize"		"0"
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
		"label"		""
	}
}"#;

    const APPMANIFEST: &str = r#""AppState"
{
	"appid"		"480"
	"universe"		"1"
	"name"		"Spacewar"
	"stateflags"		"4"
	"installdir"		"spacewar"
	"LastUpdated"		"1737236897"
	"SizeOnDisk"		"128955151"
}"#;

    #[test]
    fn parses_library_folders_paths() {
        let root = vdf::parse(LIBRARY_FOLDERS).expect("root entry");
        let VdfEntry { key, value } = &root;
        assert_eq!(key, "libraryfolders");

        let vdf::VdfValue::Table(folders) = value else {
            panic!("expected table");
        };
        assert_eq!(folders.len(), 2);

        let first = folders
            .iter()
            .find(|folder| folder.key == "0")
            .expect("folder 0");
        let vdf::VdfValue::Table(fields) = &first.value else {
            panic!("expected table");
        };
        let path = fields
            .iter()
            .find(|field| field.key == "path")
            .and_then(|field| match &field.value {
                vdf::VdfValue::String(value) => Some(value.as_str()),
                vdf::VdfValue::Table(_) => None,
            })
            .expect("path");
        assert_eq!(path, r"C:\Program Files (x86)\Steam\steamapps");
    }

    #[test]
    fn parses_app_manifest_fields() {
        let root = vdf::parse(APPMANIFEST).expect("root entry");

        assert_eq!(root.string("appid"), Some("480"));
        assert_eq!(root.string("name"), Some("Spacewar"));
        assert_eq!(root.string("installdir"), Some("spacewar"));
    }

    #[test]
    fn recognizes_manifest_file_names() {
        assert_eq!(manifest_app_id("appmanifest_480.acf"), Some(480));
        assert_eq!(manifest_app_id("appmanifest_228980.acf"), Some(228980));
        assert_eq!(manifest_app_id("libraryfolders.vdf"), None);
        assert_eq!(manifest_app_id("appmanifest_480.txt"), None);
    }

    #[test]
    fn parses_manifest_file() {
        let manifest_path = std::env::temp_dir().join("steampunk_test_manifest.acf");
        std::fs::write(&manifest_path, APPMANIFEST).expect("write manifest");

        let game = parse_manifest(
            manifest_path.clone(),
            480,
            std::path::Path::new("C:\\steam\\steamapps"),
        )
        .expect("game");

        std::fs::remove_file(manifest_path).expect("remove manifest");

        assert_eq!(game.app_id, 480);
        assert_eq!(game.name, "Spacewar");
        assert_eq!(game.install_dir, "spacewar");
        assert_eq!(game.library, std::path::PathBuf::from("C:\\steam\\steamapps"));
    }

    #[test]
    fn installed_game_default_is_empty() {
        let game = InstalledGame::default();
        assert_eq!(game.app_id, 0);
        assert!(game.name.is_empty());
    }

    #[test]
    fn ignores_duplicate_game_in_second_library() {
        let temp_root = std::env::temp_dir().join("steampunk_dedup_test");
        std::fs::create_dir_all(&temp_root).expect("create temp dir");

        let library_a = temp_root.join("steamapps");
        let library_b = temp_root.join("Steam").join("steamapps");
        std::fs::create_dir_all(&library_a).expect("create library a");
        std::fs::create_dir_all(&library_b).expect("create library b");

        let manifest_a = library_a.join("appmanifest_480.acf");
        let manifest_b = library_b.join("appmanifest_480.acf");
        std::fs::write(&manifest_a, APPMANIFEST).expect("write manifest a");
        std::fs::write(&manifest_b, APPMANIFEST).expect("write manifest b");

        let mut games = Vec::new();
        let mut seen = std::collections::HashSet::new();

        crate::scan_library(&library_a, &mut games, &mut seen);
        crate::scan_library(&library_b, &mut games, &mut seen);

        std::fs::remove_dir_all(&temp_root).expect("remove temp dir");

        assert_eq!(games.len(), 1);
    }

    #[test]
    fn ignores_shared_redistributables() {
        let redistributable = APPMANIFEST.replace(
            "\"installdir\"\t\t\"spacewar\"",
            "\"installdir\"\t\t\"Steamworks Shared\"\n\t\"LastOwner\"\t\t\"0\"",
        );

        let manifest_path = std::env::temp_dir().join("steampunk_test_redist.acf");
        std::fs::write(&manifest_path, redistributable).expect("write manifest");

        let game = parse_manifest(
            manifest_path.clone(),
            480,
            std::path::Path::new("C:\\steam\\steamapps"),
        );

        std::fs::remove_file(manifest_path).expect("remove manifest");

        assert!(game.is_none());
    }
}
