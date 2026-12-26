pub mod cards;
pub mod gamepad;
pub mod navigation;
pub mod pages;
pub mod scroll;
pub mod shell;
pub mod status;
pub mod theme;
pub mod widgets;

use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppPage {
    #[default]
    Home,
    Library,
    Store,
    CreativeApps,
    Settings,
    Profile,
}

#[derive(Component, Clone, Default)]
pub struct PageContent;
