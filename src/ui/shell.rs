use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::prelude::MessageWriter;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::ui::navigation::page_button;
use crate::ui::theme::DesignSystem;
use crate::ui::{AppPage, PageContent};

#[derive(Resource, Default)]
pub struct SidebarCollapsed(pub bool);

#[derive(Component, Clone, Default)]
pub struct Sidebar;

#[derive(Component, Clone, Default)]
pub struct SidebarContent;

#[derive(Component, Clone, Default)]
pub struct SidebarToggle;

#[derive(Component, Clone, Default)]
pub struct SidebarToggleLabel;

#[derive(Component, Clone, Default)]
pub struct SidebarQuitButton;

pub fn spawn_shell(mut commands: Commands, design: Res<DesignSystem>) {
    commands.spawn(Camera2d);
    commands.spawn_scene(ui_shell(*design));
}

fn ui_shell(design: DesignSystem) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Row,
        }
        BackgroundColor({design.colors.background})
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
            Sidebar
            Children [
                @sidebar_toggle_button(design)
                --
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px({design.spacing.sm}),
                }
                SidebarContent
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
                @sidebar_quit_button(design)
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
    }
}

fn sidebar_quit_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        SidebarQuitButton
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            width: percent(100),
            height: px({design.sizes.page_button_height}),
            padding: UiRect::horizontal(px({design.spacing.lg})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        Children [
            Text("Quit")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_secondary})
        ]
    }
}

fn sidebar_toggle_button(design: DesignSystem) -> impl Scene {
    bsn! {
        Button
        SidebarToggle
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            width: percent(100),
            height: px({design.sizes.sidebar_toggle_height}),
            padding: UiRect::horizontal(px({design.spacing.sm})),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px({design.radius.xs})),
        }
        BackgroundColor({design.colors.surface_raised})
        Children [
            Text("«")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_secondary})
            SidebarToggleLabel
        ]
    }
}

pub fn toggle_sidebar(
    toggles: Query<(), (With<SidebarToggle>, Added<Pressed>)>,
    mut collapsed: ResMut<SidebarCollapsed>,
) {
    if !toggles.is_empty() {
        collapsed.0 = !collapsed.0;
    }
}

pub fn quit_app(
    quits: Query<(), (With<SidebarQuitButton>, Added<Pressed>)>,
    mut app_exit: MessageWriter<AppExit>,
) {
    if !quits.is_empty() {
        app_exit.write(AppExit::Success);
    }
}

pub fn update_sidebar(
    collapsed: Res<SidebarCollapsed>,
    design: Res<DesignSystem>,
    mut sidebars: Query<
        &mut Node,
        (With<Sidebar>, Without<SidebarContent>, Without<SidebarQuitButton>),
    >,
    mut contents: Query<
        &mut Node,
        (With<SidebarContent>, Without<Sidebar>, Without<SidebarQuitButton>),
    >,
    mut labels: Query<&mut Text, With<SidebarToggleLabel>>,
    mut quits: Query<
        &mut Node,
        (With<SidebarQuitButton>, Without<Sidebar>, Without<SidebarContent>),
    >,
) {
    for mut label in &mut labels {
        let target = if collapsed.0 { "»" } else { "«" };
        if label.0 != target {
            *label = Text::new(target);
        }
    }

    for mut sidebar in &mut sidebars {
        let width = if collapsed.0 {
            design.sizes.sidebar_collapsed_width
        } else {
            design.sizes.sidebar_width
        };
        if sidebar.width != px(width) {
            sidebar.width = px(width);
        }
    }

    let content_display = if collapsed.0 {
        Display::None
    } else {
        Display::Flex
    };

    for mut content in &mut contents {
        if content.display != content_display {
            content.display = content_display;
        }
    }

    for mut quit in &mut quits {
        if quit.display != content_display {
            quit.display = content_display;
        }
    }
}
