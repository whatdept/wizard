#![cfg_attr(windows, windows_subsystem = "windows")]

mod config;
mod runtime;
mod stores;
mod ui;

use bevy::asset::{AssetId, Assets};
use bevy::prelude::*;
use bevy::text::Font;
use bevy::window::{MonitorSelection, WindowMode, WindowResolution};

use config::load_config;
use config::history::load_history;
use runtime::blender::{BlenderAutoUpdateState, BlenderState};
use runtime::local_games::LocalGamesUi;
use runtime::steam::SteamLibrary;
use ui::theme::DesignSystem;
use ui::AppPage;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if let Some(blend_path) = runtime::blender::blend_file_argument(args.iter().cloned()) {
        runtime::blender::open_blend_file_headless(&blend_path);
        return;
    }

    if args.iter().any(|argument| argument == "--autoupdate") {
        runtime::blender::run_autoupdate_headless();
        return;
    }

    runtime::association::register_blend_association();
    runtime::association::register_startup_autoupdate();

    let mut app = App::new();

    app.insert_resource(load_config());
    app.insert_resource(load_history());
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Wizard".into(),
            resolution: WindowResolution::new(800, 600),
            mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            ..default()
        }),
        ..default()
    }));
    install_app_font(&mut app);
    app.add_plugins(ui::gamepad::MenuNavigationPlugin);
    app.init_state::<AppPage>();
    app.insert_resource(DesignSystem::default());
    app.init_resource::<BlenderState>();
    app.init_resource::<BlenderAutoUpdateState>();
    app.init_resource::<SteamLibrary>();
    app.init_resource::<LocalGamesUi>();
    app.init_resource::<ui::shell::SidebarCollapsed>();
    app.add_observer(ui::scroll::on_scroll_handler);
    app.add_systems(Update, ui::scroll::send_scroll_events);
    app.add_systems(
        Startup,
        (ui::shell::spawn_shell, ui::pages::home::setup_home_page).chain(),
    );
    app.add_systems(Startup, runtime::steam::scan_steam_library);
    app.add_systems(Startup, stores::report_connections);
    app.add_systems(
        Update,
        (
            ui::cards::update_card_styles,
            ui::navigation::navigate_pages,
            ui::shell::toggle_sidebar,
            ui::shell::update_sidebar,
            runtime::launch_game,
            runtime::monitor_game,
            runtime::local_games::toggle_add_game_form,
            runtime::local_games::submit_add_game,
            runtime::local_games::browse_executable,
            runtime::local_games::remove_local_game,
            ui::pages::library::sync_add_game_form,
            ui::pages::library::sync_local_games_list,
            ui::status::update_game_status,
            runtime::blender::poll_blender_jobs,
            runtime::blender::handle_blender_actions,
            runtime::blender::tick_auto_update,
            runtime::blender::poll_auto_update,
            runtime::blender::poll_cleanup,
            ui::pages::creative_apps::sync_blender_lists,
            ui::pages::creative_apps::update_blender_panel,
        ),
    );
    app.add_systems(Update, ui::shell::quit_app);
    app.add_systems(OnEnter(AppPage::Home), ui::pages::home::setup_home_page)
    .add_systems(OnExit(AppPage::Home), ui::pages::home::clear_home_page)
    .add_systems(
        OnEnter(AppPage::Library),
        ui::pages::library::setup_library_page,
    )
    .add_systems(
        OnEnter(AppPage::CreativeApps),
        ui::pages::creative_apps::setup_creative_apps_page,
    )
    .add_systems(
        OnEnter(AppPage::Store),
        ui::pages::store::setup_store_page,
    )
    .add_systems(
        OnEnter(AppPage::Profile),
        ui::pages::profile::setup_profile_page,
    )
    .add_systems(
        OnEnter(AppPage::Settings),
        ui::pages::settings::setup_settings_page,
    )
    .run();
}

fn install_app_font(app: &mut App) {
    let font = Font::from_bytes(
        include_bytes!("../assets/fonts/MPLUS2-VariableFont_wght.ttf").to_vec(),
    );
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    fonts
        .insert(AssetId::default(), font)
        .expect("Default font slot should be available after DefaultPlugins");
}
