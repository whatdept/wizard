use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::Button;

use crate::config::history::LaunchKind;
use crate::runtime::GameEntry;
use crate::ui::theme::{
    ACCENT, BORDER, ERROR, SURFACE_RAISED, TEXT_PRIMARY,
};
use crate::ui::AppPage;

pub fn channel_tile(name: String, kind: LaunchKind) -> impl Scene {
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
            height: px(130),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(8),
            border: px(1),
            border_radius: BorderRadius::all(px(12)),
        }
        BorderColor::from(BORDER)
        BackgroundColor(SURFACE_RAISED)
        Children [
            Node {
                width: px(56),
                height: px(56),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(10)),
            }
            BackgroundColor(ACCENT)
            Children [
                Text({monogram})
                TextFont {
                    font_size: px(26),
                }
                TextColor(TEXT_PRIMARY)
            ]
            --
            Text({name})
            TextFont {
                font_size: px(13),
            }
            TextColor(TEXT_PRIMARY)
            TextLayout {
                justify: Justify::Center,
                ..TextLayout::default()
            }
        ]
    }
}

pub fn no_games_configured(page: AppPage) -> impl Scene {
    bsn! {
        Text("No games configured in games.ron")
        TextFont {
            font_size: px(18),
        }
        TextColor(ERROR)
        DespawnOnExit<AppPage>(page)
    }
}
