# Bevy Game Engine Reference

## Code Philosophy — Human First

Readability above all. Code is written for humans, executed by machines.

Descriptive naming. Every variable, function, type, and module must have a name with unmistakably clear purpose. No cryptic abbreviations or meaningless names.

No comments. Code must explain itself through good naming, structure, and organization. No comments, TODOs, or commented-out code.

Simplicity first. Always choose the simplest solution that solves the actual problem.

No overengineering. Avoid unnecessary abstractions, wrappers, layers, generics, dependencies, and design patterns.

Explicit over clever. Prefer straightforward logic over tricks, implicit behavior, and overly compact expressions.

Predictable control flow. Avoid deep nesting, hidden side effects, and unnecessary indirection.

Consistency matters. Follow established project conventions. Don't introduce new patterns without a good reason.

No unnecessary duplication. Reuse existing functionality without creating excessive coupling.

Meaningful errors. Handle failures explicitly. Never silently swallow errors.

Performance with common sense. Avoid unnecessary allocations and computations, but never sacrifice readability for insignificant optimizations.

Review and simplify. Always review your implementation and remove complexity before considering it finished.

The best code is code that needs no explanation.

## Cratyes

crates/goggins - GOG connections stuff
crates/

## Bevy Release 0.20.1 Examples

**URL**: https://github.om/bevyengine/bevy/tree/release-0.20.1/examples

Use this as a primary reference for:
- Bevy ECS patterns and best practices
- Example implementations of game systems (rendering, physics, input, UI, etc.)
- Bevy API usage and component patterns
- System scheduling and scheduling groups
- Resource management patterns

## Local Bevy Skills

- `.agents/skills/bevy-ui/` — Bevy UI deep dive

## UI Consistency — DesignSystem

All UI styling flows through the `DesignSystem` resource (`src/ui/theme.rs`). It is the single source of truth for colors, text sizes, border radiuses, spacing, and component sizes.

- NEVER hardcode a color, font size, border radius, padding, margin, gap, or component size in UI code. Always read it from a `design` token.
- When a value has no token, add one to `DesignSystem` instead of inlining a number. Extend its sub-structs (`Colors`, `TextSizes`, `Radius`, `Spacing`, `Sizes`, `FocusRing`) and keep them `Copy`.
- Scene builders take `design: DesignSystem` BY VALUE, not by reference: `bsn!` scenes must be `'static` and cannot capture a borrowed resource. Use `{design.token}` (and `px({design.token})`) inside `bsn!` to embed values.
- Systems hold `design: Res<DesignSystem>` and pass `*design` into scene builders.
- Systems that style runtime state (hover, focus rings, running-game accents) read `Res<DesignSystem>` for colors too.

## Important Rules

- **NEVER** touch or modify `Cargo.toml` without asking for a confirmation to do so and explanation on why you need it
- **NEVER** delete, clean, or modify anything in the `/target` directory
- **NEVER** touch or modify `.cargo/config.toml` or `rust-toolchain.toml`
- To check that things are not crashing after start do `cargo run`, check if there are any panics
- Only run Python scripts using `uv` (e.g., `uv run python scripts/main.py`)
- **NEVER** Waste time digging in .cargo/registry, if you need to know how to use a specific library, fetch docs.rs or it's github repo for examples
