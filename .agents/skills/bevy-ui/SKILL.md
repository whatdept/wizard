---
name: bevy-ui
description: Expert guidance for building production-quality Bevy UI with Bevy Scene Notation (BSN) using the Rust bsn! macro. Use for UI architecture, declarative composition, layout, styling, widgets, interaction, text, input, navigation, responsive design, debugging, and performance.
---

# Bevy UI Engineering Skill — BSN-First

## Mission

Build production-quality interfaces with Bevy UI, authored primarily through **Bevy Scene Notation using the Rust `bsn!` macro**.

The default architecture is:

- `bsn!` describes entity hierarchies, components, component patches, child relationships, reusable scene composition, and local observers.
- Ordinary Rust functions construct parameterized scenes.
- `SceneComponent` defines reusable, parameterized UI building blocks.
- ECS components represent durable UI identity and state.
- Systems handle ongoing behavior, synchronization, asynchronous work, and complex state transitions.
- Bevy UI components provide layout and rendering.
- Bevy picking provides pointer interaction; keyboard/gamepad navigation is designed explicitly.

Do not default to imperative `commands.spawn` trees or `children!` when a `bsn!` scene expresses the same structure clearly. Do not force all behavior into BSN: use normal Rust/ECS for stateful and temporal behavior.

This skill targets the **Bevy 0.20 API family** as its concrete baseline. Always verify the actual project version before writing code. APIs and syntax on Bevy `main`, older releases, and later releases can differ.

## 1. Mandatory workflow

Before implementing or reviewing UI:

1. Read `Cargo.toml`, `Cargo.lock`, and the project's existing UI modules.
2. Identify the exact Bevy version and enabled features, especially `bevy_ui`, `bevy_text`, `bevy_picking`, and `bevy_scene`.
3. Inspect the checked-out Bevy examples and docs matching that version.
4. Search the repository for existing `bsn!`, `SceneComponent`, scene functions, UI markers, observers, and style conventions.
5. Follow the existing architecture unless there is a concrete reason to improve it.
6. Compile the smallest relevant target after API-sensitive changes; run tests and the application when possible.

Never invent an API based on memory. Never mix examples from different Bevy versions without checking the migration guide.

### Primary references

- Bevy UI examples: https://github.com/bevyengine/bevy/tree/main/examples/ui
- Bevy BSN example: https://github.com/bevyengine/bevy/blob/main/examples/scene/bsn.rs
- Bevy UI crate docs: https://docs.rs/bevy/latest/bevy/ui/
- Bevy scene module docs: https://docs.rs/bevy/latest/bevy/scene/
- `bsn!` macro reference: https://docs.rs/bevy/latest/bevy/scene/prelude/macro.bsn.html
- Bevy 0.19 → 0.20 migration guide: https://bevy.org/learn/migration-guides/0-19-to-0-20/
- Bevy 0.20 release notes: https://bevy.org/news/bevy-0-20/

Use the local checkout as the final authority when it is available. The links above are orientation and API discovery references, not permission to assume `main` matches the project.

## 2. Scope and non-goals

### In scope

- Native Bevy UI built from `Node`, `Text`, `Button`, `ImageNode`, and related UI components.
- Declarative UI composition with `bsn!`.
- Scene functions, `SceneComponent`, scene props, templates, and nested scenes.
- Flexbox and CSS Grid layout.
- Styling, typography, images, clipping, scrolling, responsive layout, and UI cameras.
- Pointer interaction, observers, keyboard/gamepad navigation, focus, and accessibility-minded design.
- Runtime state and dynamic content integrated with ECS.
- Reusable widget libraries and production UI architecture.

### Explicitly out of scope for the current authoring workflow

- Do not author `.bsn` asset files.
- Do not require an official `.bsn` asset loader.
- Do not introduce a third-party scene-file loader unless the user explicitly asks for it.
- Do not use a different markup DSL or generate UI from HTML.
- Do not treat Bevy's `bevy_scene` as the old serialized `DynamicScene` workflow when the task specifically concerns BSN.

The deliverable is Rust code using `bsn!`. `.bsn` files may be discussed as future portability, but must not be used in implementation examples unless the project explicitly adopts a loader.

## 3. Mental model: BSN is a scene composition language

BSN is not merely shorthand for spawning entities. It builds a `Scene` description that Bevy resolves and applies through scene APIs.

A BSN scene can:

- Insert components.
- Patch selected fields of components.
- Add entity names using `#Name`.
- Create child entities through relationship components such as `Children`.
- Include another scene or scene function.
- Include a `SceneComponent`.
- Evaluate Rust expressions where a value is expected.
- Attach observers with `on(...)`.

A typical UI root:

```rust
fn main_menu() -> impl Scene {
    bsn! {
        #MainMenu
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(16),
        }
        Children [
            Text("Main Menu")
            --
            @primary_button("Start")
            --
            @primary_button("Settings")
        ]
    }
}
```

Spawn it with a scene API, not ordinary `World::spawn`:

```rust
commands.spawn_scene(main_menu());
```

Use the equivalent scene-spawning API available in the exact Bevy version and context (`Commands`, `World`, or queued scene spawning). A `SceneComponent` must be included/spawned through scene APIs.

### The critical distinction

- `bsn! { Node { ... } }` describes component insertion/patching.
- `Children [ ... ]` describes child entity scenes.
- `@some_scene(...)` includes another scene.
- `@SomeWidget` includes a `SceneComponent`.
- `{ expression }` embeds Rust evaluation as a value.
- `on(...)` attaches an observer to the entity being described.

Do not confuse a component entry with a scene inclusion. The `@` prefix is semantically important.

## 4. BSN syntax reference and rules

### 4.1 Component entries

Insert a component with its defaults:

```rust
bsn! {
    Node
}
```

Patch selected fields:

```rust
bsn! {
    Node {
        width: px(320),
        min_height: px(48),
        padding: UiRect::axes(px(16), px(10)),
    }
}
```

A component must satisfy the requirements of BSN's template system. In general, use a supported `Default + Clone` or `FromTemplate` implementation. Check the component's actual trait implementations before assuming arbitrary component values are patchable.

Prefer field patches over reconstructing an entire component when only a few values differ. Unmentioned fields retain values from defaults or earlier scene layers.

### 4.2 Scene inclusion: always use `@`

Bevy 0.20 syntax requires explicit scene inclusion:

```rust
bsn! {
    @header()
    @sidebar
    @PrimaryButton
    @{dynamic_scene}
}
```

The forms mean:

```rust
@scene_function(args) // Include the result of a scene function.
@scene_variable       // Include a variable containing a Scene.
@SceneComponent       // Include a SceneComponent using default props/fields.
@{expression}         // Include an arbitrary Rust expression yielding a Scene.
```

Do not omit `@` from scene references. Older examples may show pre-0.20 syntax.

### 4.3 Child lists use `--`

Use `--` between sibling entities:

```rust
bsn! {
    Node
    Children [
        #Title Text("Inventory")
        --
        #ItemGrid Node {
            display: Display::Grid,
        }
        --
        @primary_button("Close")
    ]
}
```

Use the current separator syntax. Do not use commas or parenthesized tuple-like child entries from older BSN examples. Prefer braces for the outer macro and for `bsn_list!`; square-bracket and parenthesis invocation forms can produce rustfmt friction and warnings.

### 4.4 Named entities

Use `#EntityName` when the entity needs a stable, meaningful name for debugging, inspection, or tooling:

```rust
bsn! {
    #InventoryPanel
    Node
    Children [
        #InventoryTitle Text("Inventory")
    ]
}
```

Names are diagnostic identity, not a substitute for typed marker components. Use marker components for queries and behavior.

### 4.5 Rust values, expressions, and function calls

Literal values and in-scope constants can be written directly:

```rust
bsn! {
    TextColor(Color::WHITE)
    Node {
        width: px(240),
        column_gap: px(12),
    }
}
```

Use `{ ... }` for arbitrary Rust expressions or where parsing is ambiguous:

```rust
fn health_bar(current: f32, maximum: f32) -> impl Scene {
    let fraction = if maximum > 0.0 {
        (current / maximum).clamp(0.0, 1.0)
    } else {
        0.0
    };

    bsn! {
        Node {
            width: px(240),
            height: px(12),
        }
        Children [
            Node {
                width: percent({fraction * 100.0}),
                height: percent(100),
            }
        ]
    }
}
```

Use ordinary Rust before the macro for calculations, branching, iteration, data transformation, and validation. Keep the macro declarative and readable.

### 4.6 Dynamic collections

Build repeated child scenes in Rust and splice the resulting collection into the scene:

```rust
fn inventory_grid(items: &[InventoryItem]) -> impl Scene {
    let item_scenes = items
        .iter()
        .map(|item| item_slot(item))
        .collect::<Vec<_>>();

    bsn! {
        Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
        }
        Children [
            {item_scenes}
        ]
    }
}
```

The exact grid API and collection scene conversion must be verified against the target Bevy release. If a collection type is not accepted directly in the current version, use the documented `bsn_list!`/scene-list pattern or build the `Scene` collection using supported APIs. Do not invent conversions.

For large or frequently changing collections, do not rebuild the entire root scene every frame. Use ECS systems to reconcile the affected child entities.

### 4.7 `bsn_list!`

Use `bsn_list!` when a Rust function needs to return or assemble a list of entity scenes:

```rust
let rows = bsn_list! {
    @inventory_row("Potion", 3)
    --
    @inventory_row("Key", 1)
};
```

Use brace delimiters. Verify the exact return type and accepted list composition from the version's macro docs and examples.

### 4.8 Component templates

BSN supports template-oriented component patching. Use the template system when you need field-level overrides or want to pass a component value into a scene.

Do not wrap values in legacy `template_value(...)` helpers in Bevy 0.20 code. That pattern predates the 0.20 syntax improvements.

### 4.9 Scene caching

BSN has caching syntax for supported scene assets. Do not use caching syntax as a generic optimization for ordinary scene functions or `SceneComponent`s unless the target version explicitly supports it. In Bevy 0.20, caching support is not universal across all scene inclusion forms.

For UI, first measure actual scene resolution/spawn cost. Most UI performance issues are more likely to involve excessive entity churn, text measurement, layout invalidation, or rendering than the cost of a small scene function.

## 5. Reusable UI architecture

### 5.1 Scene functions first

For small, parameterized pieces of composition, write ordinary Rust functions returning `impl Scene`:

```rust
fn section_heading(label: &str) -> impl Scene {
    bsn! {
        Text(label.to_owned())
        TextFont {
            font_size: 22.0,
            ..default()
        }
        TextColor(Color::WHITE)
    }
}

fn panel() -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(20)),
            row_gap: px(12),
            border: UiRect::all(px(1)),
        }
        BackgroundColor(Color::srgb(0.08, 0.09, 0.12))
    }
}
```

Scene functions are ideal when:

- The widget is a small composition.
- Parameters are simple values.
- No separate queryable identity is needed.
- The function is only a convenient composition helper.

Use descriptive names and explicit parameter types. Avoid giant functions that construct an entire application screen.

### 5.2 Use `SceneComponent` for real reusable widgets

A `SceneComponent` is a component with an associated scene. It is the preferred abstraction for a reusable widget that has identity, props, and a defined visual hierarchy.

Typical shape:

```rust
#[derive(SceneComponent, Default, Clone)]
#[scene(PrimaryButtonProps)]
struct PrimaryButton;

#[derive(Default)]
struct PrimaryButtonProps {
    label: String,
}

impl PrimaryButton {
    fn scene(props: PrimaryButtonProps) -> impl Scene {
        bsn! {
            Button
            Node {
                min_width: px(140),
                min_height: px(44),
                padding: UiRect::axes(px(18), px(10)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            BackgroundColor(Color::srgb(0.12, 0.35, 0.75))
            Children [
                Text(props.label)
            ]
        }
    }
}
```

Include it with props:

```rust
bsn! {
    @PrimaryButton {
        @label: "Continue".to_owned()
    }
}
```

The exact derive path/imports and required traits must be checked against the selected Bevy version. The example communicates the architecture; compile it against the actual project.

### 5.3 Scene props versus component fields

Keep these concepts separate:

- A normal field belongs to the component itself and is part of its ECS data.
- A scene prop is input to the scene-construction function.
- `@field: value` sets a scene prop.
- `field: value` patches a normal component field.

Example:

```rust
#[derive(SceneComponent, Default, Clone)]
#[scene(StatusMeterProps)]
struct StatusMeter {
    current: f32,
}

#[derive(Default)]
struct StatusMeterProps {
    maximum: f32,
    caption: String,
}

impl StatusMeter {
    fn scene(props: StatusMeterProps) -> impl Scene {
        let fraction = if props.maximum > 0.0 {
            (0.0_f32.max(0.0) / props.maximum).clamp(0.0, 1.0)
        } else {
            0.0
        };

        bsn! {
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
            }
            Children [
                Text(props.caption)
                --
                Node {
                    height: px(8),
                    width: percent(100),
                }
                --
                Text(format!("{:.0}%", fraction * 100.0))
            ]
        }
    }
}
```

Do not copy this illustrative meter's placeholder fraction into production. Derive visual values from the actual component state or pass them as props. Props are evaluated when the scene is included; they are not a live reactive binding.

### 5.4 Keep widget identity queryable

A visual scene alone does not provide a robust runtime identity. Add a marker or data component to the widget root:

```rust
#[derive(Component, Default, Clone)]
struct ConfirmAction;

#[derive(SceneComponent, Default, Clone)]
struct ConfirmButton;

impl ConfirmButton {
    fn scene() -> impl Scene {
        bsn! {
            Button
            ConfirmAction
            Node {
                min_height: px(44),
                padding: UiRect::all(px(12)),
            }
            Children [
                Text("Confirm")
            ]
        }
    }
}
```

Use the marker for queries, state synchronization, and behavior. Avoid querying by `Name` or fragile hierarchy positions.

### 5.5 Build a widget vocabulary

A production UI should have a small, consistent set of primitives:

- `ScreenRoot`
- `Panel`
- `SectionHeading`
- `BodyText`
- `PrimaryButton`
- `SecondaryButton`
- `IconButton`
- `Toggle`
- `Checkbox`
- `Slider`
- `TextField`
- `Tooltip`
- `ScrollRegion`
- `Modal`
- `TabBar`
- `ListRow`
- `ProgressBar`
- `EmptyState`
- `LoadingState`

Each primitive should have a clear responsibility and stable visual rules. Compose primitives into domain widgets and screens. Avoid a generic abstraction layer that makes simple layouts harder to understand.

## 6. UI composition patterns

### 6.1 Screen root

A screen root owns viewport-level sizing, alignment, and screen identity:

```rust
fn settings_screen() -> impl Scene {
    bsn! {
        #SettingsScreen
        SettingsScreen
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(24)),
            row_gap: px(20),
        }
        Children [
            @settings_header()
            --
            @settings_content()
            --
            @settings_footer()
        ]
    }
}
```

Do not make every descendant `width: 100%` by reflex. Let flex constraints and intrinsic content sizing do their work.

### 6.2 Panels and cards

A panel should own its background, border, padding, and internal layout. Children should own their own content and behavior.

```rust
fn card() -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(16)),
            row_gap: px(10),
            border: UiRect::all(px(1)),
        }
        BackgroundColor(Color::srgb(0.10, 0.11, 0.14))
        BorderColor::all(Color::srgb(0.24, 0.26, 0.31))
    }
}
```

Confirm the exact border and color APIs in the project's version.

### 6.3 Avoid excessive hierarchy

Every UI node is an entity and participates in layout, rendering, and potentially picking. Do not create a wrapper node for every text span or style fragment. Use wrappers when they provide layout, clipping, background, interaction, or semantic value.

### 6.4 Stable ownership

Give each screen or major widget a clear root marker. Runtime systems should find and update the intended root or child by component query, not by assuming “the third child is the close button.”

## 7. Layout engineering

Bevy UI uses Flexbox and CSS Grid concepts. Learn the layout model rather than relying on trial-and-error pixel offsets.

### 7.1 Flexbox

Understand these properties and their interactions:

- `display`
- `flex_direction`
- `flex_wrap`
- `flex_grow`
- `flex_shrink`
- `flex_basis`
- `align_items`
- `align_self`
- `align_content`
- `justify_content`
- `row_gap`
- `column_gap`

Typical column layout:

```rust
Node {
    flex_direction: FlexDirection::Column,
    align_items: AlignItems::Stretch,
    row_gap: px(12),
}
```

Typical horizontal toolbar:

```rust
Node {
    flex_direction: FlexDirection::Row,
    align_items: AlignItems::Center,
    column_gap: px(8),
}
```

Use `justify_content` to distribute children along the main axis. Use `align_items` to align them along the cross axis. The axes swap when `flex_direction` changes.

### 7.2 Sizing

Understand `Val` units and choose deliberately:

- `px(...)`: logical UI pixels.
- `percent(...)`: percentage of the relevant parent dimension.
- `vw(...)`, `vh(...)`: viewport-relative dimensions where supported.
- `auto`: intrinsic/content-driven sizing where applicable.
- `min_width`, `max_width`, `min_height`, `max_height`: constraints.
- `flex_grow` and `flex_shrink`: allocation under flex layout.

Avoid fixed dimensions for every element. Prefer constraints, flex behavior, and intrinsic content sizing. Use fixed sizes for controls that need predictable hit targets or for intentionally fixed visual elements.

### 7.3 Grid

Use Grid for genuinely two-dimensional arrangements such as inventory slots, dashboards, keypads, and galleries. Do not simulate a grid with nested rows of manually sized children unless that is the simpler supported design.

Study:

- `grid_template_columns`
- `grid_template_rows`
- `grid_auto_flow`
- `grid_auto_columns`
- `grid_auto_rows`
- `GridTrack`
- `RepeatedGridTrack`
- `GridPlacement`

Grid APIs evolve. Confirm exact constructors and enum variants in the target version.

### 7.4 Absolute positioning

Use absolute positioning for overlays, badges, corner icons, and anchored decorative elements. Do not use it as the default page layout system.

Typical use cases:

- Notification count over an icon.
- Close button anchored to a panel corner.
- Tooltip overlay.
- Full-screen modal backdrop.
- HUD elements.

Make the containing block and intended anchoring explicit. Test clipping and stacking.

### 7.5 Overflow and scrolling

For scrollable content:

- Constrain the scroll container's size.
- Set the intended overflow behavior.
- Ensure children can exceed the viewport.
- Keep fixed headers/footers outside the scrolling child where appropriate.
- Use `ScrollPosition` or the supported scroll APIs for programmatic control.
- Test wheel, touchpad, touch, and gamepad behavior separately.

Do not let a content-heavy child force the entire screen to grow beyond the viewport.

### 7.6 Responsive layout

Design for a range of aspect ratios and window sizes:

- Use percentages and flex growth for major regions.
- Use min/max constraints for panels.
- Allow text to wrap.
- Use grid auto-flow or alternate layouts where appropriate.
- Avoid hardcoded assumptions about a single desktop resolution.
- Test ultrawide, 16:9, 16:10, and narrow window sizes.
- Consider UI scale and logical pixels.

Do not treat viewport resizing as a reason to despawn and rebuild the entire UI.

## 8. Styling and visual design

### 8.1 Separate structure from theme

Keep reusable design tokens in Rust constants or a theme resource:

```rust
const PANEL_BACKGROUND: Color = Color::srgb(0.075, 0.085, 0.11);
const PANEL_BORDER: Color = Color::srgb(0.20, 0.23, 0.29);
const TEXT_PRIMARY: Color = Color::srgb(0.92, 0.94, 0.98);
const TEXT_MUTED: Color = Color::srgb(0.58, 0.63, 0.71);
const ACCENT: Color = Color::srgb(0.20, 0.48, 0.92);
```

Use a consistent spacing and typography scale. Avoid scattering unrelated numeric values across every widget.

### 8.2 Backgrounds, borders, corners, and shadows

Know the version-specific APIs for:

- `BackgroundColor`
- `BorderColor`
- `BorderRadius`
- `BoxShadow` / `ShadowStyle`
- `Outline`
- `LinearGradient` and `RadialGradient`
- UI material and image components

Use shadows and gradients intentionally. Avoid stacking multiple expensive decorative effects on every tiny node.

### 8.3 Interaction states

Define visual states consistently:

- Idle
- Hovered
- Pressed
- Focused
- Disabled
- Selected
- Checked
- Loading
- Error

Do not rely on deprecated `Interaction` APIs in Bevy 0.20. The 0.20 API deprecates `ui::Interaction` in favor of picking hover state (`picking::hover::Hovered`) and `ui::Pressed`. Use the current pointer/picking event model and verify exact imports and observer types.

A state should have one source of truth. Do not let a visual color component and a separate gameplay boolean silently disagree.

### 8.4 Images and nine-slicing

Use `ImageNode` for UI images. Understand:

- Image asset handles and asset loading.
- Image sizing and scaling.
- Image fit behavior.
- Atlas regions where supported.
- Nine-slice configuration for resizable frames and panels.
- Clipping and transparency.
- Texture filtering and pixel-art requirements.

For pixel art, choose scaling and filtering deliberately. For scalable frames, use nine-slicing instead of stretching a border texture.

### 8.5 UI materials

Use custom UI materials only when the design genuinely needs shader-driven rendering. Keep material complexity localized. Confirm render feature requirements and platform compatibility.

## 9. Text and typography

Bevy text is component-driven. Learn the current component model rather than relying on old `TextBundle` tutorials.

Core topics:

- `Text`
- `TextFont`
- `TextColor`
- `TextLayout`
- `TextSpan`
- `TextBounds`
- `TextNodeFlags`
- Font assets and handles
- Font loading and fallback behavior
- Wrapping, line breaking, alignment, and justification
- Rich text spans
- Dynamic text updates

A simple text scene:

```rust
fn title(label: &str) -> impl Scene {
    bsn! {
        Text(label.to_owned())
        TextFont {
            font_size: 30.0,
            ..default()
        }
        TextColor(Color::WHITE)
    }
}
```

Use the exact text component types from the project's Bevy version. Do not use obsolete `TextBundle`, `TextStyle`, or older UI text APIs in new 0.20 code unless maintaining a legacy project.

Typography rules:

- Define a deliberate type scale.
- Keep body text readable at the actual display scale.
- Avoid relying on color alone to communicate meaning.
- Test long labels, localization, and unusual glyphs.
- Ensure buttons can grow or wrap for translated strings.
- Avoid updating text components every frame when the value has not changed.

## 10. Interaction architecture

### 10.1 Pointer input and picking

Bevy UI integrates with the picking system. Learn the current picking backend, pointer events, hover state, pressed state, and observer patterns.

In Bevy 0.20, do not build new code around deprecated `Interaction`. Prefer the current `Hovered`, `Pressed`, and picking event/observer APIs.

### 10.2 Observers in BSN

BSN can attach observers directly to the entity declaration:

```rust
fn confirm_button() -> impl Scene {
    bsn! {
        Button
        Node {
            min_width: px(140),
            min_height: px(44),
        }
        Children [
            Text("Confirm")
        ]
        on(|click: On<Pointer<Click>>| {
            info!("Confirm clicked: {:?}", click.entity);
        })
    }
}
```

Treat this as a pattern sketch: use the exact event type and imports supported by the target version. Observers are useful for local, self-contained reactions.

Prefer observers when:

- The behavior belongs to the entity.
- The reaction is small and local.
- The event naturally targets that entity.
- Keeping declaration and reaction together improves clarity.

Prefer systems and messages when:

- The behavior spans many entities.
- It coordinates application state.
- It performs complex workflows.
- It needs scheduling, batching, retries, or centralized policy.
- It should be independently testable.

Do not attach large application workflows as anonymous closures inside a scene.

### 10.3 Button behavior

A button needs more than a visual rectangle:

- A clear hit target.
- Correct picking setup.
- Hover/pressed/disabled visuals.
- A click or activation event.
- Keyboard/gamepad activation when applicable.
- A stable marker or component for identification.
- A clear disabled policy.

Use Bevy's button/widget components where they match the intended behavior. Do not assume that a `Node` with a background is automatically a fully functional button.

### 10.4 Event boundaries

Keep UI presentation separate from domain logic:

1. UI interaction emits a typed intent/message.
2. A system validates and handles the intent.
3. Application state changes.
4. UI systems reflect the new state.

For tiny local behavior, an observer can be enough. For important game actions, do not make a UI closure the only owner of the business rule.

## 11. Runtime state and dynamic UI

BSN is a construction/composition tool, not a full reactive UI framework. A scene prop is evaluated when the scene is included. It does not automatically track future changes to a resource or component.

Use ECS for live state:

- Store durable state in resources or components.
- Query changed state using change detection or explicit messages.
- Update only the affected UI components.
- Use marker components to identify view entities.
- Avoid rebuilding the whole UI for one changed label.
- Avoid polling expensive derived values every frame when events/change detection can drive updates.

### 11.1 Initial construction versus ongoing updates

Use BSN for initial hierarchy construction and reusable composition. Use systems for:

- Updating text.
- Updating progress bars.
- Changing selected tabs.
- Rebuilding a filtered list when the filter changes.
- Showing/hiding panels.
- Updating inventory counts.
- Synchronizing settings controls.
- Handling asynchronous asset loading.

### 11.2 Conditional composition

There is no general `if`/`match` control-flow syntax built into the BSN grammar. Use normal Rust to select or construct the scene:

```rust
fn status_panel(is_connected: bool) -> impl Scene {
    let content: Box<dyn Scene> = if is_connected {
        Box::new(bsn! {
            Text("Connected")
        })
    } else {
        Box::new(bsn! {
            Text("Disconnected")
        })
    };

    bsn! {
        Node {
            padding: UiRect::all(px(12)),
        }
        Children [
            @{content}
        ]
    }
}
```

Check the exact trait-object and `Scene` bounds for the target version. For frequently toggled content, consider keeping both branches and changing `Display`/visibility instead of reconstructing scenes.

### 11.3 Lists and reconciliation

For dynamic lists, choose deliberately between:

- Rebuilding a small list when its source data changes.
- Updating existing child entities by stable item ID.
- Spawning/despawning only inserted/removed rows.
- Virtualizing large lists.

Never use array index as persistent identity if items can reorder. Give list rows stable domain IDs or marker components.

### 11.4 Text input

Text input requires explicit handling of:

- Focus ownership.
- Keyboard events.
- Character input and IME composition.
- Selection and cursor.
- Clipboard integration.
- Validation and submission.
- Mobile/virtual keyboard behavior if relevant.

Do not implement text editing by merely appending `KeyboardInput` characters to a string. Use the current Bevy text input facilities if available in the target version; otherwise design the complete editing state machine.

## 12. Keyboard, gamepad, focus, and accessibility

Pointer-only UI is incomplete for many games and tools.

Design:

- A focusable control set.
- Focus indication distinct from hover.
- Tab/Shift+Tab traversal where appropriate.
- Directional navigation for gamepad.
- Activation/cancel behavior.
- Focus restoration after dialogs close.
- Disabled controls that cannot receive activation.
- Logical navigation order independent of visual layout where necessary.

Inspect Bevy's auto directional navigation APIs and examples. Do not assume automatic navigation is correct for every grid, nested menu, or irregular layout.

Accessibility-minded practices:

- Use readable contrast and text size.
- Do not communicate state by color alone.
- Provide clear labels for icon-only controls.
- Make hit targets large enough.
- Preserve meaningful focus feedback.
- Avoid unexpected focus jumps.
- Test with keyboard and gamepad, not just a mouse.

Do not claim full screen-reader accessibility unless the project has a verified accessibility integration.

## 13. UI camera, windows, and render targets

Understand how UI is associated with cameras and render targets:

- Default UI camera selection.
- `UiTargetCamera`.
- Multiple windows.
- Multiple cameras.
- Camera order and UI layering.
- Render-to-texture UI.
- Viewports and split-screen.
- UI scale and logical pixel sizing.

For multiple cameras, explicitly decide which camera owns each UI root. Do not rely on accidental default camera selection.

## 14. Performance and lifecycle

A good BSN architecture does not excuse inefficient runtime entity management.

Rules:

- Do not recreate the full screen every frame.
- Do not mutate layout components unnecessarily.
- Avoid giant, deeply nested entity trees.
- Avoid redundant wrapper nodes.
- Avoid expensive text updates when content is unchanged.
- Reconcile lists by stable identity.
- Use visibility/display changes for frequent toggles when appropriate.
- Measure before optimizing scene construction.
- Use UI debug tools and layout inspection to find the actual bottleneck.
- Despawn screen roots cleanly when screens are removed.
- Avoid orphaned observers, stale entity references, and duplicate screen instances.

Understand the difference between:
- `Visibility`-style rendering visibility.
- `Display::None`, which removes an item from layout.
- Despawning, which removes the entity.
- Interaction-disabled state, which prevents user interaction without necessarily hiding the widget.

Use the right lifecycle operation for the intended behavior.

## 15. Debugging and validation

When a UI element is missing or misplaced, inspect in this order:

1. Was the scene actually spawned through the scene API?
2. Did the root entity receive the expected components?
3. Are `Children` relationships correct?
4. Is the correct camera targeting the UI?
5. Is the node visible and not `Display::None`?
6. Does it have nonzero available size?
7. Are parent constraints or flex/grid settings collapsing it?
8. Is it clipped by an ancestor?
9. Is it behind another UI node?
10. Did assets/fonts load?
11. Are text bounds, wrapping, and font sizes correct?
12. Is picking blocked by another entity or missing from the target camera?

For BSN-specific issues:

- Check whether a scene inclusion is missing its `@`.
- Check `--` separators between child entities.
- Check whether a value needs `{ expression }`.
- Check whether a field is a scene prop (`@field`) or a component field (`field`).
- Check whether the component supports the template requirements.
- Check whether a `SceneComponent` is being spawned through a scene API.
- Check whether an example was written for pre-0.20 syntax.

Compile errors should be reduced to the smallest scene that reproduces the problem. Inspect macro diagnostics and the version-matched docs rather than guessing.

## 16. Example study plan

Study Bevy's source examples as executable documentation. The UI examples directory is broad; inspect relevant examples in the checked-out version instead of assuming every example uses the same architecture.

Study in this order:

1. `examples/scene/bsn.rs` — BSN syntax, scene composition, templates, and scene APIs.
2. Basic UI examples — roots, nodes, text, buttons, images, and layout.
3. Flexbox and Grid examples — understand layout behavior and constraints.
4. Button and interaction examples — pointer, picking, observers, and state.
5. Text examples — fonts, wrapping, rich text, and updates.
6. Image examples — image nodes, scaling, and nine-slice.
7. Scroll/overflow examples — large content regions.
8. Navigation/input examples — keyboard, gamepad, and focus.
9. Advanced rendering examples — camera targeting, UI materials, gradients, and render targets.
10. Feathers examples — inspect how Bevy's own widget toolkit composes reusable controls. Treat Feathers as a reference for architecture and interaction patterns, not as a requirement to use its styling or widgets.

For every example, answer:

- What is the root entity?
- Which components define layout?
- Which components define appearance?
- Which entities are children?
- Which parts could be extracted into a scene function?
- Which parts deserve a `SceneComponent`?
- Which behavior belongs in an observer?
- Which behavior belongs in a system?
- How is state updated after construction?
- What happens when the screen is removed?

Do not merely copy code. Understand the ownership and lifecycle of every entity.

## 17. Recommended project organization

Keep the structure proportionate to the application:

```text
src/
  ui/
    mod.rs
    theme.rs
    scenes/
      mod.rs
      main_menu.rs
      settings.rs
      inventory.rs
    widgets/
      mod.rs
      button.rs
      panel.rs
      tab.rs
      progress_bar.rs
      text_field.rs
    systems/
      mod.rs
      button_state.rs
      settings_sync.rs
      inventory_sync.rs
    components.rs
    messages.rs
```

Small projects can use fewer files. Do not create one file per trivial scene function. Organize by reusable widget, screen, and runtime responsibility.

Suggested ownership:

- `scenes/`: screen-level `impl Scene` functions and roots.
- `widgets/`: reusable `SceneComponent`s and their props.
- `systems/`: runtime state synchronization and interaction workflows.
- `theme.rs`: colors, spacing, typography, and shared design tokens.
- `components.rs`: queryable marker/state components.
- `messages.rs`: UI intent messages/events when needed.

## 18. Code quality rules

- Prefer `bsn!` for declarative entity trees.
- Prefer `SceneComponent` for reusable widgets with identity and props.
- Prefer plain scene functions for small composition helpers.
- Use `@` for every scene inclusion.
- Use `--` between sibling entries in scene lists.
- Use `{...}` for arbitrary Rust expressions.
- Use `@prop: value` for scene props and `field: value` for component fields.
- Use scene APIs to spawn scenes.
- Keep ongoing state and complex logic in ECS systems.
- Use typed marker components instead of querying by names or child indices.
- Avoid rebuilding stable UI trees.
- Avoid deprecated APIs.
- Avoid unnecessary abstractions and wrapper nodes.
- Keep functions and names explicit.
- Prefer self-explanatory code over comments; comments should explain non-obvious constraints, not narrate syntax.
- Never claim code compiles unless it has been checked against the project's Bevy version.

## 19. Definition of done

A UI implementation is not complete until:

- [ ] It uses the project's exact Bevy version and features.
- [ ] The entity hierarchy is authored with `bsn!` where appropriate.
- [ ] Scene inclusions use current `@` syntax.
- [ ] Child lists use `--`.
- [ ] Reusable widgets have sensible scene-function/`SceneComponent` boundaries.
- [ ] Scene props and component fields are not confused.
- [ ] Scenes are spawned through scene APIs.
- [ ] Layout behaves at multiple window sizes and aspect ratios.
- [ ] Text handles long content and wrapping.
- [ ] Images and fonts load correctly.
- [ ] Hover, pressed, disabled, selected, and focus states are handled where applicable.
- [ ] Pointer and keyboard/gamepad behavior are tested as required.
- [ ] Runtime state updates do not rebuild the whole UI unnecessarily.
- [ ] Screen cleanup does not leave duplicate or stale entities.
- [ ] The relevant example or test target compiles.
- [ ] No deprecated API was introduced.

## 20. Final operating principle

Think in **composable scenes**, not spawn commands.

Use BSN to make the structure of the UI visible at a glance. Use `SceneComponent` to turn meaningful widgets into reusable building blocks. Use Rust and ECS to provide state, behavior, and lifecycle. Use Bevy UI's layout and rendering components directly, and verify every API against the project's exact Bevy version.

The goal is not to put the entire application inside `bsn!`. The goal is to make the UI hierarchy declarative, reusable, inspectable, and easy to change without sacrificing the strengths of Bevy's ECS.
