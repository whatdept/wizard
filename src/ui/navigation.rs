use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::LineBreak;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::ui::theme::{SURFACE_RAISED, TEXT_SECONDARY};
use crate::ui::AppPage;

#[derive(Component, Clone, Default)]
pub struct PageButton(pub AppPage);

pub fn page_button(page: AppPage, label: &str) -> impl Scene {
    bsn! {
        Button
        PageButton(page)
        TabIndex(0)
        AutoDirectionalNavigation::default()
        Node {
            width: percent(100),
            height: px(44),
            padding: UiRect::horizontal(px(12)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
        }
        BackgroundColor(SURFACE_RAISED)
        Children [
            Text({label.to_string()})
            TextFont {
                font_size: px(16),
            }
            TextColor(TEXT_SECONDARY)
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..TextLayout::default()
            }
        ]
    }
}

pub fn navigate_pages(
    buttons: Query<&PageButton, (With<Button>, Added<Pressed>)>,
    mut next_page: ResMut<NextState<AppPage>>,
) {
    for button in &buttons {
        next_page.set(button.0);
    }
}
