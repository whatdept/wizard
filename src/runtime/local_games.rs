use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::config::GamesConfig;

#[derive(Resource, Default)]
pub struct LocalGamesUi {
    pub form_open: bool,
    pub list_dirty: bool,
}

#[derive(Component, Clone, Default)]
pub struct AddGameButton;

#[derive(Component, Clone, Default)]
pub struct AddGameForm;

#[derive(Component, Clone, Default)]
pub struct GameNameField;

#[derive(Component, Clone, Default)]
pub struct GameExecutableField;

#[derive(Component, Clone, Default)]
pub struct AddGameConfirm;

#[derive(Component, Clone, Default)]
pub struct AddGameCancel;

#[derive(Component, Clone, Default)]
pub struct RemoveGameButton {
    pub name: String,
}

#[derive(Component, Clone, Default)]
pub struct BrowseExecutableButton;

pub fn toggle_add_game_form(
    add_buttons: Query<(), (With<AddGameButton>, Added<Pressed>)>,
    cancel_buttons: Query<(), (With<AddGameCancel>, Added<Pressed>)>,
    mut ui: ResMut<LocalGamesUi>,
) {
    for _ in &add_buttons {
        ui.form_open = true;
    }

    for _ in &cancel_buttons {
        ui.form_open = false;
    }
}

pub fn submit_add_game(
    confirm_buttons: Query<(), (With<AddGameConfirm>, Added<Pressed>)>,
    keys: Res<ButtonInput<Key>>,
    input_focus: Res<bevy::input_focus::InputFocus>,
    focused_field: Query<
        (),
        (
            Or<(With<GameNameField>, With<GameExecutableField>)>,
            Without<AddGameConfirm>,
        ),
    >,
    mut config: ResMut<GamesConfig>,
    mut ui: ResMut<LocalGamesUi>,
    mut name_fields: Query<
        &mut EditableText,
        (With<GameNameField>, Without<GameExecutableField>),
    >,
    mut executable_fields: Query<
        &mut EditableText,
        (With<GameExecutableField>, Without<GameNameField>),
    >,
) {
    let confirm_clicked = !confirm_buttons.is_empty();
    let enter_submitted = keys.just_pressed(Key::Enter)
        && input_focus
            .get()
            .is_some_and(|entity| focused_field.contains(entity));

    if !confirm_clicked && !enter_submitted {
        return;
    }

    let name = name_fields
        .iter_mut()
        .next()
        .map(|field| field.value().to_string())
        .unwrap_or_default();

    let executable = executable_fields
        .iter_mut()
        .next()
        .map(|field| field.value().to_string())
        .unwrap_or_default();

    let name = name.trim().to_string();
    let executable = executable.trim().to_string();

    if name.is_empty() || executable.is_empty() {
        return;
    }

    config.add_game(name, executable);
    ui.form_open = false;
    ui.list_dirty = true;
}

pub fn browse_executable(
    browse_buttons: Query<(), (With<BrowseExecutableButton>, Added<Pressed>)>,
    mut executable_fields: Query<
        &mut bevy::text::EditableText,
        (With<GameExecutableField>, Without<BrowseExecutableButton>),
    >,
) {
    if browse_buttons.is_empty() {
        return;
    }

    let picked = rfd::FileDialog::new()
        .set_title("Choose game executable")
        .add_filter("Executable", &["exe", "bat", "cmd", "com"])
        .add_filter("All files", &["*"])
        .pick_file();

    let Some(path) = picked else {
        return;
    };

    let path = path.to_string_lossy().into_owned();

    for mut field in &mut executable_fields {
        field.editor_mut().set_text(&path);
    }
}

pub fn remove_local_game(
    remove_buttons: Query<&RemoveGameButton, (With<Button>, Added<Pressed>)>,
    mut config: ResMut<GamesConfig>,
    mut ui: ResMut<LocalGamesUi>,
) {
    for button in &remove_buttons {
        config.remove_game(&button.name);
        ui.list_dirty = true;
    }
}
