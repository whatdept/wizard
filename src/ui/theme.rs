use bevy::prelude::*;

#[derive(Resource, Clone, Copy, Debug)]
pub struct DesignSystem {
    pub colors: Colors,
    pub text: TextSizes,
    pub radius: Radius,
    pub spacing: Spacing,
    pub sizes: Sizes,
    pub focus_ring: FocusRing,
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub background: Color,
    pub surface: Color,
    pub surface_raised: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub accent: Color,
    pub error: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_faint: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct TextSizes {
    pub micro: f32,
    pub small: f32,
    pub body_small: f32,
    pub body: f32,
    pub subtitle: f32,
    pub dialog_title: f32,
    pub section_title: f32,
    pub monogram: f32,
    pub page_title: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Radius {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub pill: BorderRadius,
}

#[derive(Clone, Copy, Debug)]
pub struct Spacing {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub sidebar_width: f32,
    pub sidebar_collapsed_width: f32,
    pub sidebar_toggle_height: f32,
    pub page_button_height: f32,
    pub tile_height: f32,
    pub monogram: f32,
    pub small_button_height: f32,
    pub input_height: f32,
    pub footer_height: f32,
    pub row_height: f32,
    pub compact_row_height: f32,
    pub progress_height: f32,
    pub border_width: f32,
    pub scroll_line_height: f32,
    pub scrollbar_width: f32,
    pub status_height: f32,
    pub form_width: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FocusRing {
    pub inset: f32,
    pub width: f32,
    pub radius: f32,
    pub color: Color,
}

impl Default for DesignSystem {
    fn default() -> Self {
        Self {
            colors: Colors {
                background: Color::BLACK,
                surface: Color::srgb(0.0275, 0.0275, 0.0314),
                surface_raised: Color::srgb(0.0627, 0.0627, 0.0745),
                surface_hover: Color::srgb(0.0863, 0.0863, 0.102),
                border: Color::srgb(0.1333, 0.1333, 0.1529),
                accent: Color::srgb(0.149, 0.7333, 1.0),
                error: Color::srgb(1.0, 0.2431, 0.2431),
                text_primary: Color::WHITE,
                text_secondary: Color::srgb(0.6902, 0.7137, 0.7608),
                text_muted: Color::srgb(0.5216, 0.5451, 0.5922),
                text_faint: Color::srgb(0.3373, 0.3608, 0.4),
            },
            text: TextSizes {
                micro: 12.0,
                small: 13.0,
                body_small: 14.0,
                body: 15.0,
                subtitle: 16.0,
                dialog_title: 18.0,
                section_title: 20.0,
                monogram: 26.0,
                page_title: 28.0,
            },
            radius: Radius {
                xs: 6.0,
                sm: 10.0,
                md: 12.0,
                pill: BorderRadius::MAX,
            },
            spacing: Spacing {
                xs: 6.0,
                sm: 8.0,
                md: 10.0,
                lg: 12.0,
                xl: 16.0,
                xxl: 24.0,
            },
            sizes: Sizes {
                sidebar_width: 200.0,
                sidebar_collapsed_width: 56.0,
                sidebar_toggle_height: 44.0,
                page_button_height: 44.0,
                tile_height: 130.0,
                monogram: 56.0,
                small_button_height: 28.0,
                input_height: 36.0,
                footer_height: 40.0,
                row_height: 44.0,
                compact_row_height: 40.0,
                progress_height: 6.0,
                border_width: 1.0,
                scroll_line_height: 24.0,
                scrollbar_width: 10.0,
                status_height: 18.0,
                form_width: 360.0,
            },
            focus_ring: FocusRing {
                inset: -2.0,
                width: 2.0,
                radius: 6.0,
                color: Color::srgb(0.149, 0.7333, 1.0),
            },
        }
    }
}
