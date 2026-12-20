use std::path::Path;

use bevy::prelude::*;

use crate::config::history::LaunchKind;
use crate::config::GamesConfig;
use crate::runtime::steam::SteamLibrary;
use crate::ui::theme::{TEXT_FAINT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::ui::widgets::{no_games_configured, play_game_button, steam_game_button};
use crate::ui::{AppPage, PageContent};

pub fn setup_library_page(
    mut commands: Commands,
    config: Res<GamesConfig>,
    steam: Res<SteamLibrary>,
    content: Query<Entity, With<PageContent>>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.spawn_scene(bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(16),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(parent)
        Children [
            Text("Library")
            TextFont {
                font_size: px(28),
            }
            TextColor(TEXT_PRIMARY)
            --
            Text("All your games.")
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_MUTED)
            --
            Text("Your launch history will appear here.")
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_FAINT)
        ]
    });

    if !steam.games.is_empty() {
        spawn_steam_section(&mut commands, parent, &steam);
    }

    spawn_local_games_section(&mut commands, parent, &config);
}

fn spawn_steam_section(
    commands: &mut Commands,
    parent: Entity,
    steam: &SteamLibrary,
) {
    commands.spawn_scene(bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(parent)
        Children [
            Text("Steam library")
            TextFont {
                font_size: px(20),
            }
            TextColor(TEXT_SECONDARY)
        ]
    });

    for game in &steam.games {
        commands.spawn_scene(bsn! {
            @steam_game_button(game.clone())
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
        });
    }
}

fn spawn_local_games_section(
    commands: &mut Commands,
    parent: Entity,
    config: &GamesConfig,
) {
    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            @no_games_configured(AppPage::Library)
            ChildOf(parent)
        });

        return;
    }

    if !config.games.is_empty() {
        commands.spawn_scene(bsn! {
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
            Children [
                Text("Local")
                TextFont {
                    font_size: px(20),
                }
                TextColor(TEXT_SECONDARY)
            ]
        });
    }

    let base = Path::new(&config.base_path);

    for game in &config.games {
        commands.spawn_scene(bsn! {
            @play_game_button(
                game.name.clone(),
                LaunchKind::Local(base.join(&game.executable)),
            )
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
        });
    }
}
