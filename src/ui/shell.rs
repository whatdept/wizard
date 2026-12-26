use bevy::prelude::*;

use crate::ui::navigation::page_button;
use crate::ui::theme::DesignSystem;
use crate::ui::{AppPage, PageContent};

pub fn spawn_shell(mut commands: Commands, design: Res<DesignSystem>) {
    commands.spawn(Camera2d);
    commands.spawn_scene(ui_shell(*design));
}

fn ui_shell(design: DesignSystem) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
        }
        BackgroundColor({design.colors.background})
        Children [
            Node {
                width: percent(100),
                height: px({design.sizes.header_height}),
                padding: UiRect::horizontal(px({design.spacing.xxl})),
                align_items: AlignItems::Center,
            }
            BackgroundColor({design.colors.surface})
            Children [
                Text("WIZARD")
                TextFont {
                    font_size: px({design.text.brand}),
                }
                TextColor({design.colors.text_primary})
            ]
            --
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
            }
            Children [
                Node {
                    width: px({design.sizes.sidebar_width}),
                    flex_shrink: 0.0,
                    height: percent(100),
                    padding: UiRect::all(px({design.spacing.lg})),
                    flex_direction: FlexDirection::Column,
                    row_gap: px({design.spacing.sm}),
                }
                BackgroundColor({design.colors.surface})
                Children [
                    @page_button(design, AppPage::Home, "Home")
                    --
                    @page_button(design, AppPage::Library, "Library")
                    --
                    @page_button(design, AppPage::Store, "Store")
                    --
                    @page_button(design, AppPage::CreativeApps, "Creative Apps")
                    --
                    @page_button(design, AppPage::Profile, "Profile")
                    --
                    @page_button(design, AppPage::Settings, "Settings")
                ]
                --
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    height: percent(100),
                    padding: UiRect::all(px({design.spacing.xxl})),
                    flex_direction: FlexDirection::Column,
                    row_gap: px({design.spacing.lg}),
                }
                PageContent
            ]
        ]
    }
}