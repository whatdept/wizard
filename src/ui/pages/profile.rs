use bevy::prelude::*;

use crate::ui::theme::DesignSystem;
use crate::ui::{AppPage, PageContent};

pub fn setup_profile_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
    design: Res<DesignSystem>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px({design.spacing.xl}),
        }
        DespawnOnExit<AppPage>(AppPage::Profile)
        ChildOf(parent)
        Children [
            Text("Profile")
            TextFont {
                font_size: px({design.text.page_title}),
            }
            TextColor({design.colors.text_primary})
            --
            Text("Your account and preferences.")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_muted})
        ]
    });
}
