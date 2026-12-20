mod config;
mod runtime;
mod stores;
mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use config::load_config;
use runtime::blender::{BlenderAutoUpdateState, BlenderState};
use ui::AppPage;

fn main() {
    App::new()
        .insert_resource(load_config())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wizard".into(),
                resolution: WindowResolution::new(800, 600),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppPage>()
        .init_resource::<BlenderState>()
        .init_resource::<BlenderAutoUpdateState>()
        .add_systems(
            Startup,
            (ui::shell::spawn_shell, ui::pages::home::setup_home_page).chain(),
        )
        .add_systems(Startup, stores::report_connections)
        .add_systems(
            Update,
            (
                ui::cards::update_card_styles,
                ui::navigation::navigate_pages,
                runtime::launch_game,
                runtime::monitor_game,
                ui::status::update_game_status,
                runtime::blender::poll_blender_jobs,
                runtime::blender::handle_blender_actions,
                runtime::blender::tick_auto_update,
                runtime::blender::poll_auto_update,
                runtime::blender::poll_cleanup,
                ui::pages::creative_apps::sync_blender_lists,
                ui::pages::creative_apps::update_blender_panel,
            ),
        )
        .add_systems(OnEnter(AppPage::Home), ui::pages::home::setup_home_page)
        .add_systems(OnExit(AppPage::Home), ui::pages::home::clear_home_page)
        .add_systems(
            OnEnter(AppPage::Library),
            ui::pages::library::setup_library_page,
        )
        .add_systems(
            OnEnter(AppPage::CreativeApps),
            ui::pages::creative_apps::setup_creative_apps_page,
        )
        .run();
}
