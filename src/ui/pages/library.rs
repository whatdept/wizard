use std::path::Path;

use bevy::input_focus::AutoFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::{Button, TextInput};

use crate::config::history::LaunchKind;
use crate::config::GamesConfig;
use crate::runtime::local_games::{
    AddGameButton, AddGameCancel, AddGameConfirm, AddGameForm, BrowseExecutableButton,
    GameExecutableField, GameNameField, LocalGamesUi, RemoveGameButton,
};
use crate::runtime::steam::SteamLibrary;
use crate::ui::theme::{
    ACCENT, BORDER, SURFACE, SURFACE_RAISED, TEXT_FAINT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{channel_tile, no_games_configured};
use crate::ui::{AppPage, PageContent};

#[derive(Component, Clone, Default)]
pub struct LocalGamesList;

#[derive(Component, Clone, Default)]
pub struct LibraryContent;

pub fn setup_library_page(
    mut commands: Commands,
    steam: Res<SteamLibrary>,
    mut ui: ResMut<LocalGamesUi>,
    content: Query<Entity, With<PageContent>>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    let scroll = commands
        .spawn_scene(bsn! {
            Node {
                width: percent(100),
                flex_grow: 1.0,
                overflow: Overflow::scroll_y(),
                scrollbar_width: 10.0,
            }
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
        })
        .id();

    let content_column = commands
        .spawn_scene(bsn! {
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
            }
            LibraryContent
            DespawnOnExit<AppPage>(AppPage::Library)
        })
        .id();

    commands.entity(scroll).add_child(content_column);

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(content_column)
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
        spawn_steam_section(&mut commands, content_column, &steam);
    }

    spawn_local_games_section(&mut commands, content_column);
    ui.list_dirty = true;
}

fn spawn_steam_section(
    commands: &mut Commands,
    parent: Entity,
    steam: &SteamLibrary,
) {
    let tiles = steam
        .games
        .iter()
        .map(|game| channel_tile(game.name.clone(), LaunchKind::Steam(game.app_id)))
        .collect::<Vec<_>>();

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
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
            --
            Node {
                width: percent(100),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex::<RepeatedGridTrack>(4, 1.0),
                column_gap: px(12),
                row_gap: px(12),
            }
            Children [
                {tiles}
            ]
        ]
    });
}

fn spawn_local_games_section(commands: &mut Commands, parent: Entity) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(parent)
        Children [
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
            }
            Children [
                Text("Local")
                TextFont {
                    font_size: px(20),
                }
                TextColor(TEXT_SECONDARY)
                --
                @add_game_button()
            ]
            --
            LocalGamesList
            Node {
                width: percent(100),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex::<RepeatedGridTrack>(4, 1.0),
                column_gap: px(12),
                row_gap: px(12),
            }
        ]
    });
}

fn add_game_button() -> impl Scene {
    bsn! {
        Button
        AddGameButton
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(ACCENT)
        Children [
            Text("Add game")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

pub fn add_game_form() -> impl Scene {
    bsn! {
        Node {
            width: px(360),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::all(px(14)),
            border: px(1),
            border_radius: BorderRadius::all(px(10)),
        }
        BackgroundColor(SURFACE)
        BorderColor::from(BORDER)
        AddGameForm
        Children [
            Text("Add a local game")
            TextFont {
                font_size: px(18),
            }
            TextColor(TEXT_PRIMARY)
            --
            @form_field_label("Name")
            --
            @game_name_input()
            --
            @form_field_label("Executable path")
            --
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(6),
            }
            Children [
                @game_executable_input()
                --
                @browse_executable_button()
            ]
            --
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(8),
            }
            Children [
                @form_cancel_button()
                --
                @form_confirm_button()
            ]
        ]
    }
}

fn form_field_label(label: &str) -> impl Scene {
    let label = label.to_string();

    bsn! {
        Text({label})
        TextFont {
            font_size: px(13),
        }
        TextColor(TEXT_MUTED)
    }
}

fn game_name_input() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(36),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            border: px(1),
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE_RAISED)
        BorderColor::from(BORDER)
        TextInput
        EditableText::default()
        GameNameField
        AutoFocus
        TabIndex(0)
        AutoDirectionalNavigation::default()
        TextFont {
            font_size: px(16),
        }
        TextColor(TEXT_PRIMARY)
    }
}

fn game_executable_input() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            min_height: px(36),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            border: px(1),
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE_RAISED)
        BorderColor::from(BORDER)
        TextInput
        EditableText::default()
        GameExecutableField
        TabIndex(1)
        AutoDirectionalNavigation::default()
        TextFont {
            font_size: px(16),
        }
        TextColor(TEXT_PRIMARY)
    }
}

fn browse_executable_button() -> impl Scene {
    bsn! {
        Button
        BrowseExecutableButton
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px(36),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE_RAISED)
        Children [
            Text("Browse")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

fn form_cancel_button() -> impl Scene {
    bsn! {
        Button
        AddGameCancel
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE_RAISED)
        Children [
            Text("Cancel")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

fn form_confirm_button() -> impl Scene {
    bsn! {
        Button
        AddGameConfirm
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(ACCENT)
        Children [
            Text("Add")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

pub fn sync_add_game_form(
    mut commands: Commands,
    ui: Res<LocalGamesUi>,
    content: Query<Entity, With<LibraryContent>>,
    forms: Query<Entity, (With<AddGameForm>, Without<LibraryContent>)>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    let form_open = ui.form_open;
    let existing = forms.single().ok();

    if form_open && existing.is_none() {
        commands.spawn_scene(bsn! {
            @add_game_form()
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(parent)
        });
    }

    if !form_open {
        if let Some(entity) = existing {
            commands.entity(entity).despawn();
        }
    }
}

pub fn sync_local_games_list(
    mut commands: Commands,
    mut ui: ResMut<LocalGamesUi>,
    config: Res<GamesConfig>,
    lists: Query<Entity, (With<LocalGamesList>, Without<LibraryContent>)>,
) {
    if !ui.list_dirty {
        return;
    }

    ui.list_dirty = false;

    let Ok(container) = lists.single() else {
        return;
    };
    commands.entity(container).despawn_children();

    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            @no_games_configured(AppPage::Library)
            ChildOf(container)
        });

        return;
    }

    let base = Path::new(&config.base_path);

    for game in &config.games {
        commands.spawn_scene(bsn! {
            @local_game_tile(
                game.name.clone(),
                LaunchKind::Local(base.join(&game.executable)),
            )
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(container)
        });
    }
}

fn local_game_tile(name: String, kind: LaunchKind) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Relative,
            width: percent(100),
        }
        Children [
            @channel_tile(name.clone(), kind)
            --
            Node {
                position_type: PositionType::Absolute,
                top: px(6),
                right: px(6),
                width: px(28),
                height: px(28),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(7)),
            }
            BackgroundColor(SURFACE)
            BorderColor::from(BORDER)
            Children [
                @remove_game_button(name)
            ]
        ]
    }
}

fn remove_game_button(name: String) -> impl Scene {
    bsn! {
        Button
        RemoveGameButton {
            name: {name},
        }
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        }
        Children [
            Text("×")
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_FAINT)
        ]
    }
}
