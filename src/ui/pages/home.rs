use std::path::Path;

use bevy::prelude::*;

use crate::config::history::{LaunchHistory, LaunchKind};
use crate::config::GamesConfig;
use crate::runtime::steam::SteamLibrary;
use crate::ui::status::StatusText;
use crate::ui::theme::{SURFACE_RAISED, TEXT_FAINT, TEXT_MUTED};
use crate::ui::widgets::channel_tile;
use crate::ui::{AppPage, PageContent};

#[derive(Component)]
pub struct HomePageBuilt;

struct HomeGame {
    name: String,
    kind: LaunchKind,
    last_played: Option<u64>,
    pinned: bool,
}

pub fn setup_home_page(
    mut commands: Commands,
    config: Res<GamesConfig>,
    history: Res<LaunchHistory>,
    steam: Res<SteamLibrary>,
    content: Query<Entity, (With<PageContent>, Without<HomePageBuilt>)>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.entity(parent).insert(HomePageBuilt);

    let mut games = collect_played_games(&history, &steam);
    add_pinned_games(&mut games, &config);

    games.sort_by(|left, right| {
        right
            .pinned
            .cmp(&left.pinned)
            .then(right.last_played.cmp(&left.last_played))
    });

    let tile_scenes = games
        .iter()
        .map(|game| channel_tile(game.name.clone(), game.kind.clone()))
        .collect::<Vec<_>>();

    let game_count = if games.len() == 1 {
        "1 game".to_string()
    } else {
        format!("{} games", games.len())
    };

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
        }
        DespawnOnExit<AppPage>(AppPage::Home)
        ChildOf(parent)
        Children [
            Node {
                flex_grow: 1.0,
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex::<RepeatedGridTrack>(4, 1.0),
                column_gap: px(12),
                row_gap: px(12),
                align_content: AlignContent::Start,
            }
            Children [
                {tile_scenes}
            ]
            --
            Node {
                height: px(40),
                padding: UiRect::horizontal(px(16)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border_radius: BorderRadius::MAX,
            }
            BackgroundColor(SURFACE_RAISED)
            Children [
                Text("Select a game to launch")
                TextFont {
                    font_size: px(13),
                }
                TextColor(TEXT_MUTED)
                StatusText
                --
                Text({game_count})
                TextFont {
                    font_size: px(13),
                }
                TextColor(TEXT_FAINT)
            ]
        ]
    });

    if games.is_empty() {
        commands.spawn_scene(bsn! {
            Text("Nothing here yet. Pin or launch games from the Library.")
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_FAINT)
            DespawnOnExit<AppPage>(AppPage::Home)
            ChildOf(parent)
        });
    }
}

fn collect_played_games(
    history: &LaunchHistory,
    steam: &SteamLibrary,
) -> Vec<HomeGame> {
    let mut games: Vec<HomeGame> = Vec::new();

    for entry in &history.entries {
        match &entry.kind {
            LaunchKind::Local(path) => {
                if !path.is_file() {
                    continue;
                }

                let kind = LaunchKind::Local(path.clone());
                if games.iter().any(|game| game.kind == kind) {
                    continue;
                }

                games.push(HomeGame {
                    name: entry.name.clone(),
                    kind,
                    last_played: Some(entry.last_played),
                    pinned: false,
                });
            }
            LaunchKind::Steam(app_id) => {
                let Some(installed) = steam.games.iter().find(|game| game.app_id == *app_id)
                else {
                    continue;
                };

                let kind = LaunchKind::Steam(installed.app_id);
                if games.iter().any(|game| game.kind == kind) {
                    continue;
                }

                games.push(HomeGame {
                    name: installed.name.clone(),
                    kind,
                    last_played: Some(entry.last_played),
                    pinned: false,
                });
            }
        }
    }

    games
}

fn add_pinned_games(games: &mut Vec<HomeGame>, config: &GamesConfig) {
    let base = Path::new(&config.base_path);

    for game in &config.games {
        if !game.pinned {
            continue;
        }

        let path = base.join(&game.executable);
        if !path.is_file() {
            continue;
        }

        let kind = LaunchKind::Local(path);
        if games.iter().any(|candidate| candidate.kind == kind) {
            continue;
        }

        games.push(HomeGame {
            name: game.name.clone(),
            kind,
            last_played: game.last_played,
            pinned: true,
        });
    }
}

pub fn clear_home_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
) {
    for entity in &content {
        commands.entity(entity).remove::<HomePageBuilt>();
    }
}
