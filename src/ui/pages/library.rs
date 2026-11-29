use std::path::Path;

use bevy::prelude::*;

use crate::config::GamesConfig;
use crate::ui::theme::{TEXT_FAINT, TEXT_MUTED, TEXT_PRIMARY};
use crate::ui::widgets::{no_games_configured, play_game_button};
use crate::ui::{AppPage, PageContent};

pub fn setup_library_page(
    mut commands: Commands,
    config: Res<GamesConfig>,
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

    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            @no_games_configured(AppPage::Library)
            ChildOf(parent)
        });

        return;
    }

    let base = Path::new(&config.base_path);

    for game in &config.games {
        commands.spawn_scene(bsn! {
            @play_game_button(
                game.name.clone(),
                base.join(&game.executable),
            )
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
        });
    }
}
