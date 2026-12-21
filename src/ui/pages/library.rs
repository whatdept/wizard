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
use crate::ui::theme::DesignSystem;
use crate::ui::widgets::{channel_tile, no_games_configured};
use crate::ui::{AppPage, PageContent};

#[derive(Component, Clone, Default)]
pub struct LocalGamesList;

#[derive(Component, Clone, Default)]
pub struct LibraryContent;

pub fn setup_library_page(
    mut commands: Commands,
    design: Res<DesignSystem>,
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
                scrollbar_width: {design.sizes.scrollbar_width},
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
                row_gap: px({design.spacing.xl}),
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
            row_gap: px({design.spacing.sm}),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(content_column)
        Children [
            Text("Library")
            TextFont {
                font_size: px({design.text.page_title}),
            }
            TextColor({design.colors.text_primary})
            --
            Text("All your games.")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_muted})
            --
            Text("Your launch history will appear here.")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_faint})
        ]
    });

    if !steam.games.is_empty() {
        spawn_steam_section(&mut commands, content_column, &steam, &design);
    }

    spawn_local_games_section(&mut commands, content_column, &design);
    ui.list_dirty = true;
}

fn spawn_steam_section(
    commands: &mut Commands,
    parent: Entity,
    steam: &SteamLibrary,
    design: &DesignSystem,
) {
    let tiles = steam
        .games
        .iter()
        .map(|game| channel_tile(*design, game.name.clone(), LaunchKind::Steam(game.app_id)))
        .collect::<Vec<_>>();

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px({design.spacing.sm}),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(parent)
        Children [
            Text("Steam library")
            TextFont {
                font_size: px({design.text.section_title}),
            }
            TextColor({design.colors.text_secondary})
            --
            Node {
                width: percent(100),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex::<RepeatedGridTrack>(4, 1.0),
                column_gap: px({design.spacing.lg}),
                row_gap: px({design.spacing.lg}),
            }
            Children [
                {tiles}
            ]
        ]
    });
}

fn spawn_local_games_section(commands: &mut Commands, parent: Entity, design: &DesignSystem) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px({design.spacing.sm}),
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
                    font_size: px({design.text.section_title}),
                }
                TextColor({design.colors.text_secondary})
                --
                @add_game_button(*design)
            ]
            --
            LocalGamesList
            Node {
                width: percent(100),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex::<RepeatedGridTrack>(4, 1.0),
                column_gap: px({design.spacing.lg}),
                row_gap: px({design.spacing.lg}),
            }
        ]
    });
}

fn add_game_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        AddGameButton
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px({design.sizes.small_button_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.accent})
        Children [
            Text("Add game")
            TextFont {
                font_size: px({design.text.small}),
            }
            TextColor({design.colors.text_primary})
        ]
    }
}

fn add_game_form(design: DesignSystem) -> impl Scene {
    bsn! {
        Node {
            width: px({design.sizes.form_width}),
            flex_direction: FlexDirection::Column,
            row_gap: px({design.spacing.sm}),
            padding: UiRect::all(px({design.spacing.xl})),
            border: px({design.sizes.border_width}),
            border_radius: BorderRadius::all(px({design.radius.sm})),
        }
        BackgroundColor({design.colors.surface})
        BorderColor::from({design.colors.border})
        AddGameForm
        Children [
            Text("Add a local game")
            TextFont {
                font_size: px({design.text.dialog_title}),
            }
            TextColor({design.colors.text_primary})
            --
            @form_field_label(design, "Name")
            --
            @game_name_input(design)
            --
            @form_field_label(design, "Executable path")
            --
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px({design.spacing.xs}),
            }
            Children [
                @game_executable_input(design)
                --
                @browse_executable_button(design)
            ]
            --
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px({design.spacing.sm}),
            }
            Children [
                @form_cancel_button(design)
                --
                @form_confirm_button(design)
            ]
        ]
    }
}

fn form_field_label(design: DesignSystem, label: &str) -> impl Scene {
    let label = label.to_string();

    bsn! {
        Text({label})
        TextFont {
            font_size: px({design.text.small}),
        }
        TextColor({design.colors.text_muted})
    }
}

fn game_name_input(design: DesignSystem) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px({design.sizes.input_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            border: px({design.sizes.border_width}),
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        BorderColor::from({design.colors.border})
        TextInput
        EditableText::default()
        GameNameField
        AutoFocus
        TabIndex(0)
        AutoDirectionalNavigation::default()
        TextFont {
            font_size: px({design.text.subtitle}),
        }
        TextColor({design.colors.text_primary})
    }
}

fn game_executable_input(design: DesignSystem) -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            min_height: px({design.sizes.input_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            border: px({design.sizes.border_width}),
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        BorderColor::from({design.colors.border})
        TextInput
        EditableText::default()
        GameExecutableField
        TabIndex(1)
        AutoDirectionalNavigation::default()
        TextFont {
            font_size: px({design.text.subtitle}),
        }
        TextColor({design.colors.text_primary})
    }
}

fn browse_executable_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        BrowseExecutableButton
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px({design.sizes.input_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        Children [
            Text("Browse")
            TextFont {
                font_size: px({design.text.small}),
            }
            TextColor({design.colors.text_primary})
        ]
    }
}

fn form_cancel_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        AddGameCancel
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px({design.sizes.small_button_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        Children [
            Text("Cancel")
            TextFont {
                font_size: px({design.text.small}),
            }
            TextColor({design.colors.text_primary})
        ]
    }
}

fn form_confirm_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        AddGameConfirm
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            min_height: px({design.sizes.small_button_height}),
            padding: UiRect::horizontal(px({design.spacing.md})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.accent})
        Children [
            Text("Add")
            TextFont {
                font_size: px({design.text.small}),
            }
            TextColor({design.colors.text_primary})
        ]
    }
}

pub fn sync_add_game_form(
    mut commands: Commands,
    design: Res<DesignSystem>,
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
            @add_game_form(*design)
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
    design: Res<DesignSystem>,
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
            @no_games_configured(*design, AppPage::Library)
            ChildOf(container)
        });

        return;
    }

    let base = Path::new(&config.base_path);

    for game in &config.games {
        commands.spawn_scene(bsn! {
            @local_game_tile(
                *design,
                game.name.clone(),
                LaunchKind::Local(base.join(&game.executable)),
            )
            DespawnOnExit<AppPage>(AppPage::Library)
            ChildOf(container)
        });
    }
}

fn local_game_tile(design: DesignSystem, name: String, kind: LaunchKind) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Relative,
            width: percent(100),
        }
        Children [
            @channel_tile(design, name.clone(), kind)
            --
            Node {
                position_type: PositionType::Absolute,
                top: px({design.spacing.xs}),
                right: px({design.spacing.xs}),
                width: px({design.sizes.small_button_height}),
                height: px({design.sizes.small_button_height}),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px({design.radius.xs})),
            }
            BackgroundColor({design.colors.surface})
            BorderColor::from({design.colors.border})
            Children [
                @remove_game_button(design, name)
            ]
        ]
    }
}

fn remove_game_button(design: DesignSystem, name: String) -> impl Scene {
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
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_faint})
        ]
    }
}
