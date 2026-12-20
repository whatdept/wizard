pub mod association;
pub mod blender;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::config::{GamesConfig, save_config};
use crate::ui::status::StatusText;

#[derive(Resource)]
pub struct GameProcess {
    pub child: Child,
    pub running: bool,
    pub exit_code: Option<i32>,
    pub name: String,
}

#[derive(Component, Default, Clone)]
pub struct GameEntry {
    pub path: PathBuf,
    pub name: String,
}

pub fn launch_game(
    buttons: Query<&GameEntry, (With<Button>, Added<Pressed>)>,
    mut commands: Commands,
    mut config: ResMut<GamesConfig>,
    process: Option<Res<GameProcess>>,
    mut status_query: Query<&mut Text, With<StatusText>>,
) {
    for entry in &buttons {
        if process.as_ref().is_some_and(|game| game.running) {
            continue;
        }

        match Command::new(&entry.path).spawn() {
            Ok(child) => {
                record_launch(&mut config, &entry.name);

                commands.insert_resource(GameProcess {
                    child,
                    running: true,
                    exit_code: None,
                    name: entry.name.clone(),
                });

                info!("Spawned process for {}", entry.name);
            }
            Err(error) => {
                error!("Failed to launch {:?}: {}", entry.path, error);

                for mut text in &mut status_query {
                    *text = Text::new(format!(
                        "Failed to launch {}: {}",
                        entry.name, error
                    ));
                }
            }
        }
    }
}

fn record_launch(config: &mut GamesConfig, name: &str) {
    let Some(game) = config.games.iter_mut().find(|game| game.name == name) else {
        return;
    };

    game.last_played = Some(unix_timestamp_now());
    save_config(config);
}

fn unix_timestamp_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

pub fn monitor_game(process: Option<ResMut<GameProcess>>) {
    let Some(mut game) = process else {
        return;
    };

    if !game.running {
        return;
    }

    match game.child.try_wait() {
        Ok(None) => {}
        Ok(Some(status)) => {
            game.running = false;
            game.exit_code = status.code();
            info!("{} exited with code: {:?}", game.name, status.code());
        }
        Err(error) => {
            game.running = false;
            error!("Failed to check status for {}: {}", game.name, error);
        }
    }
}
