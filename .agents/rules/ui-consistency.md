## UI Consistency — DesignSystem

All UI styling flows through the `DesignSystem` resource (`src/ui/theme.rs`). It is the single source of truth for colors, text sizes, border radiuses, spacing, and component sizes.

- NEVER hardcode a color, font size, border radius, padding, margin, gap, or component size in UI code. Always read it from a `design` token.
- When a value has no token, add one to `DesignSystem` instead of inlining a number. Extend its sub-structs (`Colors`, `TextSizes`, `Radius`, `Spacing`, `Sizes`, `FocusRing`) and keep them `Copy`.
- Scene builders take `design: DesignSystem` BY VALUE, not by reference: `bsn!` scenes must be `'static` and cannot capture a borrowed resource. Use `{design.token}` (and `px({design.token})`) inside `bsn!` to embed values.
- Systems hold `design: Res<DesignSystem>` and pass `*design` into scene builders.
- Systems that style runtime state (hover, focus rings, running-game accents) read `Res<DesignSystem>` for colors too.
