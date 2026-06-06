# AGENTS

## Project overview

- Repository: `the-courier`
- Language: Rust
- Package type: single binary crate
- Entrypoint: `src/main.rs`
- Purpose: command-line tool for HTTP delivery, environment management, and interactive TUI workflows

## Build and run

- Build: `cargo build`
- Run: `cargo run`
- Test: `cargo test`

## Agent guidance

- Use the source files under `src/` as authoritative.
- Keep `main.rs` minimal and add new modules in `src/` rather than flattening implementation into `main.rs`.
- Preserve idiomatic Rust and standard Cargo layout.
- Avoid creating workspace-level complexity unless the project grows beyond a single crate.
- Because the current repo has no docs beyond source and Cargo manifest, rely on the Rust toolchain and code structure for decisions.

## Notes

- `.github/copilot-instructions.md` exists and contains repository-specific guidance for AI agents.
- No README, CONTRIBUTING, or architecture docs are present.
- The repository is currently small and simple; prioritize clear, small changes.

## See also

- `.github/copilot-instructions.md` for Copilot-specific behavior guidance.
- `.github/copilot-workflow.md` for repository-specific Rust/Cargo workflow guidance.
