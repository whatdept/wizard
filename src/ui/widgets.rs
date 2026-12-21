use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::Button;

use crate::config::history::LaunchKind;
use crate::runtime::GameEntry;
use crate::ui::theme::DesignSystem;
use crate::ui::AppPage;

pub fn channel_tile(design: DesignSystem, name: String, kind: LaunchKind) -> impl Scene {
    let monogram = name
        .chars()
        .next()
        .map(|letter| letter.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());

    bsn! {
        Button
        GameEntry {
            name: {name.clone()},
            kind: {kind},
        }
        Hovered(false)
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            width: percent(100),
            height: px({design.sizes.tile_height}),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px({design.spacing.sm}),
            border: px({design.sizes.border_width}),
            border_radius: BorderRadius::all(px({design.radius.md})),
        }
        BorderColor::from({design.colors.border})
        BackgroundColor({design.colors.surface_raised})
        Children [
            Node {
                width: px({design.sizes.monogram}),
                height: px({design.sizes.monogram}),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px({design.radius.sm})),
            }
            BackgroundColor({design.colors.accent})
            Children [
                Text({monogram})
                TextFont {
                    font_size: px({design.text.monogram}),
                }
                TextColor({design.colors.text_primary})
            ]
            --
            Text({name})
            TextFont {
                font_size: px({design.text.small}),
            }
            TextColor({design.colors.text_primary})
            TextLayout {
                justify: Justify::Center,
                ..TextLayout::default()
            }
        ]
    }
}

pub fn no_games_configured(design: DesignSystem, page: AppPage) -> impl Scene {
    bsn! {
        Text("No games configured in games.ron")
        TextFont {
            font_size: px({design.text.dialog_title}),
        }
        TextColor({design.colors.error})
        DespawnOnExit<AppPage>(page)
    }
}