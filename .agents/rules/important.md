## Important Rules

- **NEVER** touch or modify `Cargo.toml` without asking for a confirmation to do so and explanation on why you need it
- **NEVER** delete, clean, or modify anything in the `/target` directory
- **NEVER** touch or modify `.cargo/config.toml` or `rust-toolchain.toml`
- To check that things are not crashing after start do `cargo run`, check if there are any panics
- Only run Python scripts using `uv` (e.g., `uv run python scripts/main.py`)
- **NEVER** Waste time digging in .cargo/registry, if you need to know how to use a specific library, fetch docs.rs or it's github repo for examples
