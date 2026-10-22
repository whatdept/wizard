
mod config;
mod runtime;

use bevy::{
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
    window::WindowResolution,
};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command},
};

use config::{GamesConfig, load_config};

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppPage {
    #[default]
    Home,
    Library,
}

#[derive(Resource)]
struct GameProcess {
    child: Child,
    running: bool,
    exit_code: Option<i32>,
    name: String,
}

#[derive(Component, Clone, Default)]
struct StatusText;

#[derive(Component, Clone, Default)]
struct PageContent;

#[derive(Component)]
struct HomePageBuilt;

#[derive(Component, Clone, Default)]
struct PageButton(AppPage);

#[derive(Component, Default, Clone)]
struct GameEntry {
    path: PathBuf,
    name: String,
}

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
        .add_systems(Startup, spawn_shell)
        .add_systems(
            Update,
            (
                navigate_pages,
                button_interaction,
                monitor_game,
                update_game_status,
            ),
        )
        .add_systems(OnEnter(AppPage::Home), setup_home_page)
        .add_systems(OnExit(AppPage::Home), clear_home_page)
        .add_systems(OnEnter(AppPage::Library), setup_library_page)
        .run();
}

fn spawn_shell(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn_scene(ui_shell());
}

fn ui_shell() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
        }
        BackgroundColor(Color::srgb(0.07, 0.07, 0.09))
        Children [
            Node {
                width: percent(100),
                height: px(64),
                padding: UiRect::horizontal(px(24)),
                align_items: AlignItems::Center,
            }
            BackgroundColor(Color::srgb(0.09, 0.09, 0.12))
            Children [
                Text("WIZARD")
                TextFont {
                    font_size: px(22),
                }
                TextColor(Color::WHITE)
            ]
            --
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
            }
            Children [
                Node {
                    width: px(200),
                    height: percent(100),
                    padding: UiRect::all(px(12)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                }
                BackgroundColor(Color::srgb(0.09, 0.09, 0.12))
                Children [
                    @page_button(AppPage::Home, "Home")
                    --
                    @page_button(AppPage::Library, "Library")
                ]
                --
                Node {
                    flex_grow: 1.0,
                    height: percent(100),
                    padding: UiRect::all(px(24)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                }
                PageContent
            ]
        ]
    }
}

fn page_button(page: AppPage, label: &str) -> impl Scene {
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

fn navigate_pages(
    buttons: Query<&PageButton, (With<Button>, Added<Pressed>)>,
    mut next_page: ResMut<NextState<AppPage>>,
) {
    for button in &buttons {
        next_page.set(button.0);
    }
}

fn setup_home_page(
    mut commands: Commands,
    config: Res<GamesConfig>,
    content: Query<Entity, (With<PageContent>, Without<HomePageBuilt>)>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.entity(parent).insert(HomePageBuilt);

    commands.spawn_scene(bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
        }
        DespawnOnExit<AppPage>(AppPage::Home)
        ChildOf(parent)
        Children [
            Text("Home")
            TextFont {
                font_size: px(28),
            }
            TextColor(Color::WHITE)
            --
            Text("Choose a game to launch.")
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.7, 0.7, 0.75))
            --
            Text("Select a game to launch")
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.7, 0.7, 0.75))
            StatusText
        ]
    });

    if config.games.is_empty() {
        commands.spawn_scene(bsn! {
            Text("No games configured in games.ron")
            TextFont {
                font_size: px(18),
            }
            TextColor(Color::srgb(0.8, 0.3, 0.3))
            DespawnOnExit<AppPage>(AppPage::Home)
            ChildOf(parent)
        });

        return;
    }

    let base = Path::new(&config.base_path);

    for game in &config.games {
        commands.spawn_scene(bsn! {
            @play_game_button(
                game.name.clone(),
                base.join(&game.executable),
            )
            DespawnOnExit<AppPage>(AppPage::Home)
            ChildOf(parent)
        });
    }
}

fn clear_home_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
) {
    for entity in &content {
        commands.entity(entity).remove::<HomePageBuilt>();
    }
}

fn play_game_button(name: String, path: PathBuf) -> impl Scene {
    bsn! {
        Button
        GameEntry {
            path: {path},
            name: {name.clone()},
        }
        Node {
            width: px(360),
            min_height: px(50),
            padding: UiRect::horizontal(px(16)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
        }
        BackgroundColor(Color::srgb(0.15, 0.15, 0.18))
        Children [
            Text({name})
            TextFont {
                font_size: px(18),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        ]
    }
}

fn setup_library_page(
    mut commands: Commands,
    content: Query<Entity, With<PageContent>>,
) {
    let Ok(parent) = content.single() else {
        return;
    };

    commands.spawn_scene(bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(16),
        }
        DespawnOnExit<AppPage>(AppPage::Library)
        ChildOf(parent)
        Children [
            Text("Library")
            TextFont {
                font_size: px(28),
            }
            TextColor(Color::WHITE)
            --
            Text("All your games, sorted by recently launched.")
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.7, 0.7, 0.75))
            --
            Text("Your launch history will appear here.")
            TextFont {
                font_size: px(16),
            }
            TextColor(Color::srgb(0.5, 0.5, 0.55))
        ]
    });
}


fn button_interaction(
    buttons: Query<&GameEntry, (With<Button>, Added<Pressed>)>,
    mut commands: Commands,
    process: Option<Res<GameProcess>>,
    mut status_query: Query<&mut Text, With<StatusText>>,
) {
    for entry in &buttons {
        let can_launch = process.as_ref().is_none_or(|game| !game.running);

        if !can_launch {
            continue;
        }

        match Command::new(&entry.path).spawn() {
            Ok(child) => {
                commands.insert_resource(GameProcess {
                    child,
                    running: true,
                    exit_code: None,
                    name: entry.name.clone(),
                });

                for mut text in &mut status_query {
                    *text = Text::new(format!("Launching {}...", entry.name));
                }

                info!("Spawned process for {}", entry.name);
            }
            Err(error) => {
                error!("Failed to launch {:?}: {}", entry.path, error);

                for mut text in &mut status_query {
                    *text = Text::new(format!(
                        "Failed to launch {}: {}",
                        entry.name, error
                    ));
                }
            }
        }
    }
}

fn monitor_game(process: Option<ResMut<GameProcess>>) {
    let Some(mut game) = process else {
        return;
    };

    if !game.running {
        return;
    }

    match game.child.try_wait() {
        Ok(None) => {}
        Ok(Some(status)) => {
            game.running = false;
            game.exit_code = status.code();
            info!("{} exited with code: {:?}", game.name, status.code());
        }
        Err(error) => {
            game.running = false;
            error!("Failed to check status for {}: {}", game.name, error);
        }
    }
}

fn update_game_status(
    process: Option<Res<GameProcess>>,
    mut query: Query<&mut Text, With<StatusText>>,
) {
    let changed = process.as_ref().is_some_and(|game| game.is_changed());

    if !changed {
        return;
    }

    let message = match process.as_ref() {
        Some(game) if game.running => {
            format!("{} is running...", game.name)
        }
        Some(game) => match game.exit_code {
            Some(code) => format!("{} exited with code: {}", game.name, code),
            None => format!("{} exited (no code)", game.name),
        },
        None => "Select a game to launch".to_string(),
    };

    for mut text in &mut query {
        *text = Text::new(message.clone());
    }
}
