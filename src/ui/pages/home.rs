use std::path::Path;

use bevy::prelude::*;

use crate::config::GamesConfig;
use crate::ui::status::StatusText;
use crate::ui::widgets::{no_games_configured, play_game_button};
use crate::ui::{AppPage, PageContent};

#[derive(Component)]
pub struct HomePageBuilt;

pub fn setup_home_page(
    mut commands: Commands,
    config: Res<GamesConfig>,
    content: Query<Entity, (With<PageContent>, Without<HomePageBuilt>)>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.entity(parent).insert(HomePageBuilt);

    commands.spawn_scene(bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
        }
        DespawnOnExit<AppPage>(AppPage::Home)
        ChildOf(parent)
        Children [
            Text("Home")
            TextFont {
                font_size: px(28),
            }
            TextColor(Color::WHITE)
            --
            Text("Select a game to launch")
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.7, 0.7, 0.75))
            StatusText
        ]
    });

    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            @no_games_configured(AppPage::Home)
            ChildOf(parent)
        });

        return;
    }

    let mut visible_games: Vec<_> = config
        .games
        .iter()
        .filter(|game| game.pinned || game.last_played.is_some())
        .collect();

    visible_games.sort_by(|left, right| {
        right
            .pinned
            .cmp(&left.pinned)
            .then(right.last_played.cmp(&left.last_played))
    });

    if visible_games.is_empty() {
        commands.spawn_scene(bsn! {
            Text("Nothing here yet. Pin or launch games from the Library.")
            TextFont {
                font_size: px(18),
            }
            TextColor(Color::srgb(0.5, 0.5, 0.55))
            DespawnOnExit<AppPage>(AppPage::Home)
            ChildOf(parent)
        });

        return;
    }

    let base = Path::new(&config.base_path);

    for game in visible_games {
        commands.spawn_scene(bsn! {
            @play_game_button(
                game.name.clone(),
                base.join(&game.executable),
            )
            DespawnOnExit<AppPage>(AppPage::Home)
            ChildOf(parent)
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
