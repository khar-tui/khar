# Copilot Workflow Guidance

This file captures the desired Rust/Cargo workflow behavior for AI agents working in this repository.

## Core guidance

- Treat this repo as a minimal Rust CLI application.
- Keep `main.rs` small and add new functionality by creating extensions under `src/`.
- Preserve idiomatic Rust and the standard Cargo single-crate layout.
- Add new dependencies only when the feature clearly requires them.
- Avoid adding unrelated workspace-level files or complexity.

## Build and test commands

- Build: `cargo build`
- Run: `cargo run`
- Test: `cargo test`

## When implementing changes

- Keep changes self-contained and easy to review.
- Update `Cargo.toml` only for required dependencies or metadata.
- Ensure `cargo test` passes after feature changes.
- Use the existing source files under `src/` as the authoritative implementation.
