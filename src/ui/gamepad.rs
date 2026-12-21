
use bevy::input::gamepad::GamepadButton;
use bevy::input::keyboard::KeyCode;
use bevy::input_focus::directional_navigation::DirectionalNavigationPlugin;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::math::{CompassOctant, Dir2};
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigator;
use bevy::ui::Pressed;
use bevy_action_map::prelude::*;

use crate::ui::navigation::PageButton;
use crate::ui::theme::DesignSystem;
use crate::ui::AppPage;

#[derive(InputAction)]
#[action(path = "launcher.navigate_up", output = bool, intent = Button)]
struct NavigateUp;

#[derive(InputAction)]
#[action(path = "launcher.navigate_down", output = bool, intent = Button)]
struct NavigateDown;

#[derive(InputAction)]
#[action(path = "launcher.navigate_left", output = bool, intent = Button)]
struct NavigateLeft;

#[derive(InputAction)]
#[action(path = "launcher.navigate_right", output = bool, intent = Button)]
struct NavigateRight;

#[derive(InputAction)]
#[action(path = "launcher.activate", output = bool, intent = Button)]
struct Activate;

#[derive(InputAction)]
#[action(path = "launcher.previous_page", output = bool, intent = Button)]
struct PreviousPage;

#[derive(InputAction)]
#[action(path = "launcher.next_page", output = bool, intent = Button)]
struct NextPage;

#[derive(InputContext)]
#[context(path = "launcher.menu", tick = Render)]
struct MenuNavigation;

pub struct MenuNavigationPlugin;

impl Plugin for MenuNavigationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ActionMapPlugin, DirectionalNavigationPlugin));

        app.add_context::<MenuNavigation>(|context| {
            context.bind::<NavigateUp>(GamepadButton::DPadUp);
            context.bind::<NavigateDown>(GamepadButton::DPadDown);
            context.bind::<NavigateLeft>(GamepadButton::DPadLeft);
            context.bind::<NavigateRight>(GamepadButton::DPadRight);
            context.bind::<Activate>(GamepadButton::South);
            context.bind::<Activate>(KeyCode::Enter);
            context.bind::<Activate>(KeyCode::Space);
            context.bind::<PreviousPage>(GamepadButton::LeftTrigger);
            context.bind::<NextPage>(GamepadButton::RightTrigger);
        });

        app.init_resource::<FocusRingTarget>();
        app.init_resource::<PendingPressRelease>();

        app.add_systems(Startup, spawn_menu_navigation_context);
        app.add_systems(
            Update,
            (
                focus_current_page_button,
                navigate,
                change_page_with_shoulders,
                activate_focused,
                release_focused_press,
                update_focus_ring,
            ),
        );
    }
}

fn spawn_menu_navigation_context(mut commands: Commands) {
    commands.spawn(MenuNavigation);
}

fn focus_current_page_button(
    page: Res<State<AppPage>>,
    buttons: Query<(Entity, &PageButton)>,
    alive: Query<Entity>,
    mut input_focus: ResMut<InputFocus>,
) {
    if !page.is_changed()
        && input_focus.get().is_some_and(|focused| alive.contains(focused))
    {
        return;
    }

    for (entity, button) in &buttons {
        if button.0 == *page.get() {
            input_focus.set(entity, FocusCause::Navigated);
            return;
        }
    }
}

fn navigate(input: ContextActions<MenuNavigation>, mut navigator: AutoDirectionalNavigator) {
    let net_east_west = input.fired::<NavigateRight>() as i8 - input.fired::<NavigateLeft>() as i8;
    let net_north_south = input.fired::<NavigateUp>() as i8 - input.fired::<NavigateDown>() as i8;

    let Ok(direction) = Dir2::from_xy(net_east_west as f32, net_north_south as f32) else {
        return;
    };

    let _ = navigator.navigate(CompassOctant::from(direction));
}

fn change_page_with_shoulders(
    input: ContextActions<MenuNavigation>,
    current_page: Res<State<AppPage>>,
    mut next_page: ResMut<NextState<AppPage>>,
) {
    let shift = if input.fired::<PreviousPage>() {
        -1
    } else if input.fired::<NextPage>() {
        1
    } else {
        return;
    };

    let pages = [AppPage::Home, AppPage::Library, AppPage::CreativeApps];
    let Some(index) = pages.iter().position(|page| *page == *current_page.get()) else {
        return;
    };

    let next_index = (index as isize + shift).rem_euclid(pages.len() as isize) as usize;
    next_page.set(pages[next_index]);
}

fn activate_focused(
    input: ContextActions<MenuNavigation>,
    input_focus: Res<InputFocus>,
    mut pending: ResMut<PendingPressRelease>,
    mut commands: Commands,
) {
    if !input.fired::<Activate>() {
        return;
    }

    let Some(focused_entity) = input_focus.get() else {
        return;
    };

    commands.entity(focused_entity).insert(Pressed);

    if let Some(previous) = pending.entity.take() {
        if previous != focused_entity {
            commands.entity(previous).remove::<Pressed>();
        }
    }

    pending.entity = Some(focused_entity);
    pending.frames_until_release = 1;
}

#[derive(Resource, Default)]
struct PendingPressRelease {
    entity: Option<Entity>,
    frames_until_release: u32,
}

fn release_focused_press(
    mut pending: ResMut<PendingPressRelease>,
    mut commands: Commands,
) {
    let Some(entity) = pending.entity else {
        return;
    };

    if pending.frames_until_release > 0 {
        pending.frames_until_release -= 1;
        return;
    }

    pending.entity = None;
    commands.entity(entity).remove::<Pressed>();
}

#[derive(Resource, Default)]
struct FocusRingTarget(Option<Entity>);

#[derive(Component, Clone, Default)]
struct FocusRing;

fn update_focus_ring(
    input_focus: Res<InputFocus>,
    mut target: ResMut<FocusRingTarget>,
    design: Res<DesignSystem>,
    mut commands: Commands,
    rings: Query<Entity, With<FocusRing>>,
) {
    let focused = input_focus.get();
    if focused == target.0 {
        return;
    }

    target.0 = focused;

    for ring in &rings {
        commands.entity(ring).despawn();
    }

    let Some(focused) = focused else {
        return;
    };

    let ring = commands.spawn_scene(focus_ring_scene(*design)).id();
    commands.entity(focused).add_child(ring);
}


fn focus_ring_scene(design: DesignSystem) -> impl Scene {
    bsn! {
        FocusRing
        Node {
            position_type: PositionType::Absolute,
            left: px({design.focus_ring.inset}),
            right: px({design.focus_ring.inset}),
            top: px({design.focus_ring.inset}),
            bottom: px({design.focus_ring.inset}),
            border: px({design.focus_ring.width}),
            border_radius: BorderRadius::all(px({design.focus_ring.radius})),
        }
        BorderColor::all({design.focus_ring.color})
        Pickable::IGNORE
    }
}
