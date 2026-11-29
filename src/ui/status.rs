use bevy::prelude::*;

use crate::runtime::GameProcess;

#[derive(Component, Clone, Default)]
pub struct StatusText;

pub fn update_game_status(
    process: Option<Res<GameProcess>>,
    mut query: Query<&mut Text, With<StatusText>>,
) {
    let Some(game) = process else {
        return;
    };

    if !game.is_changed() {
        return;
    }

    let message = if game.running {
        format!("{} is running...", game.name)
    } else {
        match game.exit_code {
            Some(code) => format!("{} exited with code: {}", game.name, code),
            None => format!("{} exited (no code)", game.name),
        }
    };

    for mut text in &mut query {
        *text = Text::new(message.clone());
    }
}
