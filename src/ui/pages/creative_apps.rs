use bevy::prelude::*;
use bevy::ui_widgets::Button;

use blenderup::install::InstallPhase;

use crate::runtime::blender::{
    AvailableBlender, BlenderAction, BlenderActionButton, BlenderCleanupButton,
    BlenderRefreshButton, BlenderState, InstalledBlender, checked_label, refresh_installed,
    request_remote_versions, take_available_dirty, take_installed_dirty,
};
use crate::ui::theme::{ACCENT, SURFACE, SURFACE_RAISED, TEXT_FAINT, TEXT_MUTED, TEXT_PRIMARY};
use crate::ui::{AppPage, PageContent};

#[derive(Component, Clone, Default)]
pub struct BlenderStatusText;

#[derive(Component, Clone, Default)]
pub struct BlenderInstalledList;

#[derive(Component, Clone, Default)]
pub struct BlenderAvailableList;

#[derive(Component, Clone, Default)]
pub struct BlenderProgressContainer;

#[derive(Component, Clone, Default)]
pub struct BlenderProgressBar;

#[derive(Component, Clone, Default)]
pub struct BlenderLastChecked;

pub fn setup_creative_apps_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
    mut state: ResMut<BlenderState>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    refresh_installed(&mut state);
    request_remote_versions(&mut state);

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(16),
        }
        DespawnOnExit<AppPage>(AppPage::CreativeApps)
        ChildOf(parent)
        Children [
            Text("Creative Apps")
            TextFont {
                font_size: px(28),
            }
            TextColor(TEXT_PRIMARY)
            --
            Text("Manage your creative tools.")
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_MUTED)
            --
            @blender_section()
            --
            @available_section(&state)
        ]
    });
}

fn blender_section() -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            padding: UiRect::all(px(16)),
            border_radius: BorderRadius::all(px(12)),
        }
        BackgroundColor(SURFACE_RAISED)
        Children [
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
            }
            Children [
                Text("Blender")
                TextFont {
                    font_size: px(20),
                }
                TextColor(TEXT_PRIMARY)
                --
                @blender_cleanup_button()
            ]
            --
            BlenderInstalledList
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
            }
            --
            @blender_activity_bar()
        ]
    }
}

fn blender_cleanup_button() -> impl Scene {
    bsn! {
        Button
        BlenderCleanupButton
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE)
        Children [
            Text("Clean up")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

fn available_section(state: &BlenderState) -> impl Scene {
    let last_checked_label = checked_label(state);

    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            padding: UiRect::all(px(16)),
            border_radius: BorderRadius::all(px(12)),
        }
        BackgroundColor(SURFACE_RAISED)
        Children [
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
            }
            Children [
                Text("Available versions")
                TextFont {
                    font_size: px(20),
                }
                TextColor(TEXT_PRIMARY)
                --
                @blender_refresh_button()
            ]
            --
            Text({last_checked_label})
            TextFont {
                font_size: px(12),
            }
            TextColor(TEXT_FAINT)
            BlenderLastChecked
            --
            BlenderAvailableList
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
            }
        ]
    }
}

fn blender_refresh_button() -> impl Scene {
    bsn! {
        Button
        BlenderRefreshButton
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor(SURFACE)
        Children [
            Text("Check for updates")
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

fn blender_activity_bar() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        Children [
            Node {
                height: px(18),
                width: percent(100),
            }
            Children [
                Text("")
                TextFont {
                    font_size: px(13),
                }
                TextColor(TEXT_MUTED)
                BlenderStatusText
            ]
            --
            BlenderProgressContainer
            Node {
                height: px(6),
                width: percent(100),
                border_radius: BorderRadius::MAX,
                display: Display::None,
            }
            BackgroundColor(SURFACE)
            Children [
                BlenderProgressBar
                Node {
                    height: percent(100),
                    width: percent(0),
                    border_radius: BorderRadius::MAX,
                }
                BackgroundColor(ACCENT)
            ]
        ]
    }
}

fn blender_installed_row(version: InstalledBlender) -> impl Scene {
    let badge = if version.is_default {
        "(default)".to_string()
    } else {
        String::new()
    };

    let mut actions = vec![blender_action_button(
        version.name.clone(),
        false,
        BlenderAction::Open,
        "Open",
        true,
    )];

    if !version.is_default {
        actions.push(blender_action_button(
            version.name.clone(),
            false,
            BlenderAction::MakeDefault,
            "Make default",
            false,
        ));
    }

    actions.push(blender_action_button(
        version.name.clone(),
        false,
        BlenderAction::Remove,
        "Remove",
        false,
    ));

    bsn! {
        Node {
            width: percent(100),
            min_height: px(44),
            padding: UiRect::horizontal(px(12)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(12),
        }
        BackgroundColor(SURFACE)
        Children [
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
            }
            Children [
                Text({version.name.clone()})
                TextFont {
                    font_size: px(15),
                }
                TextColor(TEXT_PRIMARY)
                --
                Text({badge})
                TextFont {
                    font_size: px(12),
                }
                TextColor(TEXT_FAINT)
            ]
            --
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
            }
            Children [
                {actions}
            ]
        ]
    }
}

fn blender_available_row(version: AvailableBlender) -> impl Scene {
    let action_label = if version.is_installed {
        "Reinstall"
    } else {
        "Install"
    };

    bsn! {
        Node {
            width: percent(100),
            min_height: px(40),
            padding: UiRect::horizontal(px(12)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(12),
        }
        BackgroundColor(SURFACE)
        Children [
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
            }
            Children [
                Text({version.display_name.clone()})
                TextFont {
                    font_size: px(15),
                }
                TextColor(TEXT_PRIMARY)
                --
                Text({version.tag.clone()})
                TextFont {
                    font_size: px(12),
                }
                TextColor(TEXT_FAINT)
            ]
            --
            @blender_action_button(
                version.install_name.clone(),
                version.daily,
                BlenderAction::Install,
                action_label,
                true,
            )
        ]
    }
}

fn blender_action_button(
    version: String,
    daily: bool,
    action: BlenderAction,
    label: &str,
    accent: bool,
) -> impl Scene {
    let background = if accent { ACCENT } else { SURFACE };
    let label = label.to_string();

    bsn! {
        Button
        BlenderActionButton {
            version: {version},
            daily: {daily},
            action: {action},
        }
        Node {
            min_height: px(28),
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor({background})
        Children [
            Text({label})
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
        ]
    }
}

pub fn sync_blender_lists(
    mut commands: Commands,
    mut state: ResMut<BlenderState>,
    installed_lists: Query<Entity, With<BlenderInstalledList>>,
    available_lists: Query<Entity, With<BlenderAvailableList>>,
) {
    if take_installed_dirty(&mut state)
        && let Ok(container) = installed_lists.single()
    {
        commands.entity(container).despawn_children();

        if state.installed.is_empty() {
            commands.spawn_scene(bsn! {
                Text("No Blender versions installed yet.")
                TextFont {
                    font_size: px(14),
                }
                TextColor(TEXT_FAINT)
                DespawnOnExit<AppPage>(AppPage::CreativeApps)
                ChildOf(container)
            });
        } else {
            for version in state.installed.clone() {
                commands.spawn_scene(bsn! {
                    @blender_installed_row(version)
                    DespawnOnExit<AppPage>(AppPage::CreativeApps)
                    ChildOf(container)
                });
            }
        }
    }

    if take_available_dirty(&mut state)
        && let Ok(container) = available_lists.single()
    {
        commands.entity(container).despawn_children();

        if state.available.is_empty() {
            commands.spawn_scene(bsn! {
                Text("No versions found.")
                TextFont {
                    font_size: px(14),
                }
                TextColor(TEXT_FAINT)
                DespawnOnExit<AppPage>(AppPage::CreativeApps)
                ChildOf(container)
            });
        } else {
            for version in state.available.clone() {
                commands.spawn_scene(bsn! {
                    @blender_available_row(version)
                    DespawnOnExit<AppPage>(AppPage::CreativeApps)
                    ChildOf(container)
                });
            }
        }
    }
}

pub fn update_blender_panel(
    state: Res<BlenderState>,
    mut status_text: Query<&mut Text, With<BlenderStatusText>>,
    mut last_checked_text: Query<
        &mut Text,
        (With<BlenderLastChecked>, Without<BlenderStatusText>),
    >,
    mut containers: Query<
        &mut Node,
        (With<BlenderProgressContainer>, Without<BlenderProgressBar>),
    >,
    mut fills: Query<&mut Node, With<BlenderProgressBar>>,
    mut last_checked_label: Local<String>,
) {
    if state.is_changed() {
        for mut text in &mut status_text {
            *text = Text::new(state.status.clone());
        }
    }

    let checked_label = checked_label(&state);
    if *last_checked_label != checked_label {
        *last_checked_label = checked_label.clone();
        for mut text in &mut last_checked_text {
            *text = Text::new(checked_label.clone());
        }
    }

    let Some(phase) = state.progress.clone() else {
        for mut node in &mut containers {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    };

    for mut node in &mut containers {
        if node.display != Display::Flex {
            node.display = Display::Flex;
        }
    }

    let fraction = match phase {
        InstallPhase::Downloading {
            downloaded,
            total: Some(total),
        } if total > 0 => downloaded as f32 / total as f32,
        InstallPhase::Downloading { .. } => 0.25,
        InstallPhase::Verifying | InstallPhase::Extracting => 1.0,
    };

    for mut node in &mut fills {
        let target = percent(fraction * 100.0);
        if node.width != target {
            node.width = target;
        }
    }
}
