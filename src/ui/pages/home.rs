use std::path::Path;

use bevy::prelude::*;

use crate::config::GamesConfig;
use crate::ui::status::StatusText;
use crate::ui::theme::{SURFACE_RAISED, TEXT_FAINT, TEXT_MUTED};
use crate::ui::widgets::{channel_tile, no_games_configured};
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

    let base = Path::new(&config.base_path);

    let tile_scenes = visible_games
        .iter()
        .map(|game| channel_tile(game.name.clone(), base.join(&game.executable)))
        .collect::<Vec<_>>();

    let game_count = if config.games.len() == 1 {
        "1 game".to_string()
    } else {
        format!("{} games", config.games.len())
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

    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            @no_games_configured(AppPage::Home)
            ChildOf(parent)
        });

        return;
    }

    if visible_games.is_empty() {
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

pub fn clear_home_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
) {
    for entity in &content {
        commands.entity(entity).remove::<HomePageBuilt>();
    }
}
