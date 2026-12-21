use bevy::prelude::*;

use crate::ui::navigation::page_button;
use crate::ui::theme::{BACKGROUND, SURFACE, TEXT_PRIMARY};
use crate::ui::{AppPage, PageContent};

pub fn spawn_shell(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn_scene(ui_shell());
}

fn ui_shell() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
        }
        BackgroundColor(BACKGROUND)
        Children [
            Node {
                width: percent(100),
                height: px(64),
                padding: UiRect::horizontal(px(24)),
                align_items: AlignItems::Center,
            }
            BackgroundColor(SURFACE)
            Children [
                Text("WIZARD")
                TextFont {
                    font_size: px(22),
                }
                TextColor(TEXT_PRIMARY)
            ]
            --
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
            }
            Children [
                Node {
                    width: px(200),
                    flex_shrink: 0.0,
                    height: percent(100),
                    padding: UiRect::all(px(12)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                }
                BackgroundColor(SURFACE)
                Children [
                    @page_button(AppPage::Home, "Home")
                    --
                    @page_button(AppPage::Library, "Library")
                    --
                    @page_button(AppPage::CreativeApps, "Creative Apps")
                ]
                --
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    height: percent(100),
                    padding: UiRect::all(px(24)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                }
                PageContent
            ]
        ]
    }
}
