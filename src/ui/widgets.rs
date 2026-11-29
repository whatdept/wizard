use std::path::PathBuf;

use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::runtime::GameEntry;
use crate::ui::AppPage;

pub fn play_game_button(name: String, path: PathBuf) -> impl Scene {
    bsn! {
        Button
        GameEntry {
            path: {path},
            name: {name.clone()},
        }
        Node {
            width: px(360),
            min_height: px(50),
            padding: UiRect::horizontal(px(16)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
        }
        BackgroundColor(Color::srgb(0.15, 0.15, 0.18))
        Children [
            Text({name})
            TextFont {
                font_size: px(18),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        ]
    }
}

pub fn no_games_configured(page: AppPage) -> impl Scene {
    bsn! {
        Text("No games configured in games.ron")
        TextFont {
            font_size: px(18),
        }
        TextColor(Color::srgb(0.8, 0.3, 0.3))
        DespawnOnExit<AppPage>(page)
    }
}
