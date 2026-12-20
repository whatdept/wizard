use std::fs;
use std::path::PathBuf;

use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

use super::home_dir::home_dir;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LaunchKind {
    Local(PathBuf),
    Steam(u64),
}

impl Default for LaunchKind {
    fn default() -> Self {
        Self::Local(PathBuf::new())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub name: String,
    pub kind: LaunchKind,
    pub last_played: u64,
}

#[derive(Debug, Default, Serialize, Deserialize, Resource)]
pub struct LaunchHistory {
    pub entries: Vec<HistoryEntry>,
}

pub fn history_path() -> PathBuf {
    home_dir()
        .expect("Could not determine home directory")
        .join(".config")
        .join("wizard")
        .join("history.ron")
}

pub fn load_history() -> LaunchHistory {
    let path = history_path();

    if let Ok(contents) = fs::read_to_string(&path) {
        ron::de::from_str(&contents).unwrap_or_default()
    } else {
        let history = LaunchHistory::default();
        save_history(&history);
        history
    }
}

pub fn save_history(history: &LaunchHistory) {
    let path = history_path();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("Failed to create history directory");
    }

    let pretty = ron::ser::PrettyConfig::new()
        .indentor("    ".to_owned())
        .separate_tuple_members(true)
        .enumerate_arrays(true);

    let contents =
        ron::ser::to_string_pretty(history, pretty).expect("Failed to serialize history.ron");

    fs::write(path, contents).expect("Failed to write history.ron");
}

pub fn record_launch(history: &mut LaunchHistory, name: &str, kind: LaunchKind, last_played: u64) {
    if let Some(entry) = history
        .entries
        .iter_mut()
        .find(|entry| entry.kind == kind)
    {
        entry.name = name.to_string();
        entry.last_played = last_played;
    } else {
        history.entries.push(HistoryEntry {
            name: name.to_string(),
            kind,
            last_played,
        });
    }
}
