use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::runtime::{GameEntry, GameProcess};
use crate::ui::theme::{ACCENT, BORDER, SURFACE_HOVER, SURFACE_RAISED};

pub fn update_card_styles(
    mut cards: Query<(
        &GameEntry,
        &Hovered,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
    process: Option<Res<GameProcess>>,
) {
    let running_name = process
        .as_ref()
        .filter(|game| game.running)
        .map(|game| game.name.as_str());

    for (entry, hovered, mut border, mut background) in &mut cards {
        let is_running = running_name == Some(entry.name.as_str());

        let target_border = BorderColor::from(if is_running { ACCENT } else { BORDER });

        if *border != target_border {
            *border = target_border;
        }

        let target_background = BackgroundColor(if is_running || hovered.0 {
            SURFACE_HOVER
        } else {
            SURFACE_RAISED
        });

        if *background != target_background {
            *background = target_background;
        }
    }
}
