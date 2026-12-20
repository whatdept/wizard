mod home_dir;
pub mod history;

use self::home_dir::home_dir;
use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub fn config_path() -> PathBuf {
    home_dir()
        .expect("Could not determine home directory")
        .join(".config")
        .join("wizard")
        .join("games.ron")
}

pub fn games_dir() -> PathBuf {
    home_dir()
        .expect("Could not determine home directory")
        .join("Games")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfigEntry {
    pub name: String,
    pub executable: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub last_played: Option<u64>,
}

impl GamesConfig {
    pub fn add_game(&mut self, name: String, executable: String) {
        self.games.push(GameConfigEntry {
            name,
            executable,
            pinned: false,
            last_played: None,
        });
        save_config(self);
    }

    pub fn remove_game(&mut self, name: &str) {
        self.games.retain(|game| game.name != name);
        save_config(self);
    }
}

#[derive(Debug, Serialize, Deserialize, Resource)]
pub struct GamesConfig {
    pub base_path: String,
    pub games: Vec<GameConfigEntry>,
}

impl Default for GamesConfig {
    fn default() -> Self {
        let mut exe_path = PathBuf::from("Mission Callisto").join("mission_callisto");

        if cfg!(target_os = "windows") {
            exe_path.set_extension("exe");
        }

        Self {
            base_path: games_dir().to_string_lossy().into_owned(),
            games: vec![GameConfigEntry {
                name: "Mission Callisto".to_string(),
                executable: exe_path.to_string_lossy().into_owned(),
                pinned: true,
                last_played: None,
            }],
        }
    }
}

pub fn load_config() -> GamesConfig {
    let config_path = config_path();

    if config_path.exists() {
        let contents = fs::read_to_string(&config_path).expect("Failed to read games.ron");
        ron::de::from_str(&contents).expect("Failed to parse games.ron")
    } else {
        let default = GamesConfig::default();
        save_config(&default);
        default
    }
}

pub fn save_config(config: &GamesConfig) {
    let config_path = config_path();

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).expect("Failed to create config directory");
    }

    let pretty = ron::ser::PrettyConfig::new()
        .indentor("    ".to_owned())
        .separate_tuple_members(true)
        .enumerate_arrays(true);

    let contents =
        ron::ser::to_string_pretty(config, pretty).expect("Failed to serialize games.ron");

    fs::write(&config_path, contents).expect("Failed to write games.ron");
}
