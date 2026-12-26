use bevy::prelude::*;

use crate::ui::theme::DesignSystem;
use crate::ui::{AppPage, PageContent};

pub fn setup_settings_page(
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
        DespawnOnExit<AppPage>(AppPage::Settings)
        ChildOf(parent)
        Children [
            Text("Settings")
            TextFont {
                font_size: px({design.text.page_title}),
            }
            TextColor({design.colors.text_primary})
            --
            Text("Tune Wizard to your liking.")
            TextFont {
                font_size: px({design.text.subtitle}),
            }
            TextColor({design.colors.text_muted})
        ]
    });
}
