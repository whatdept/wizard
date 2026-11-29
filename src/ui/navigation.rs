use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::ui::AppPage;

#[derive(Component, Clone, Default)]
pub struct PageButton(AppPage);

pub fn page_button(page: AppPage, label: &str) -> impl Scene {
    bsn! {
        Button
        PageButton(page)
        Node {
            width: percent(100),
            height: px(44),
            padding: UiRect::horizontal(px(12)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
        }
        BackgroundColor(Color::srgb(0.15, 0.15, 0.18))
        Children [
            Text({label.to_string()})
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.8, 0.8, 0.85))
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
