# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project uses semantic versioning.

## [Unreleased]

### Added

- Added shared CLI definitions in `src/cli.rs`.
- Added global `--config <PATH>` configuration-file override.
- Added build-time Bash, Zsh, and Fish completion generation with `clap_complete`.
- Added `--headless`, `--hook <PATH>`, `--config <PATH>`, and `--version`
  completion coverage.
- Added a MIT `LICENSE` file.
- Added crates.io package metadata for description, license, repository,
  keywords, and categories.
- Added a library target for docs.rs rustdoc output while keeping the
  `khar` binary target.
- Added package name `khar` with binary name `khar`.

### Changed

- Moved CLI parsing types out of `main.rs` into a shared module.
- Changed configuration loading to accept an explicit path.
- Changed missing explicit configuration files to return a clear error.
- Changed hook and config values to use `<PATH>` in CLI help and completions.
- Changed build output to write generated completions under
  `target/*/build/khar-*/out/completions/`.
- Updated README shell-completion installation instructions.

### Fixed

- Fixed completion generation to use the same CLI definition as the binary.
- Fixed explicit configuration paths to be loaded instead of always using
  `config.toml`.

## [0.8.1] - 2026-12-30

### Changed

- Simplified `HookRunner` initialization.
- Removed the redundant `script_path()` accessor.
- Kept hook script loading and Lua execution behavior unchanged.

## [0.8.0] - 2026-12-30

### Added

- Added a default ratatui TUI with raw-mode terminal setup and panic-safe
  terminal restoration.
- Added a three-pane layout with request history, response detail, and
  command/status bars.
- Added history table rendering with status colors, URL truncation, and row
  selection.
- Added response detail with headers, scrollable body, and hook log entries.
- Added editable command input with URL request submission.
- Added keybindings for history navigation, pane focus, detail scrolling,
  Lua hook reload, help overlay, and quit.
- Added asynchronous Lua hook reload from disk on the Tokio blocking thread
  pool.
- Added `[hook reloaded]` and `[hook error: ...]` status messages.
- Added response headers to request records.
- Added TUI layout, history, detail, input, and focus tests.

### Changed

- Made the TUI the default entry point when no CLI arguments are supplied.
- Kept CLI subcommands available for scripted and headless use.
- Renamed package and binary from `the-courier` to `xar`.
- Renamed project documentation and code references to `xar`.
- Updated dependencies for ratatui and crossterm.

### Fixed

- Added panic-safe terminal restoration for TUI exits and errors.
- Added terminal raw-mode cleanup when TUI startup or rendering fails.

## [0.5.1] - 2026-12-30

> `v0.5.1` is a tag alias. It points to the same commit as `v0.8.0`.
> No separate v0.5.1 behavior exists.

## [0.5.0] - 2026-12-30

### Added

- Added a Lua 5.4 hook system for request and response handling.
- Added `on_request(url, headers)` hooks with the final request URL and mutable
  header table.
- Added request hooks that add, replace, or remove headers.
- Added request hooks that return a string to abort the request.
- Added `on_response(status, body)` hooks for observing HTTP status and body.
- Added hook loading from `hook_script` in `config.toml`, `HOOK_SCRIPT` in
  `.env`, or global `--hook <SCRIPT>`.
- Added `--hook` precedence over configured hook scripts for one invocation.
- Added vendored Lua 5.4 runtime support.
- Added example `auth_header.lua` and `log_response.lua` scripts.
- Added request-hook and response-hook snapshot tests.

### Changed

- Changed hook execution to use a dedicated `HookRunner`.
- Changed request hook application to run after URL and default-header
  preparation but before HTTP delivery.
- Changed response hook errors to be logged without failing HTTP requests.
- Changed request hook errors to abort the request.

### Design

- Header names and values are validated as strings before application.
- A string returned by `on_request` explicitly aborts the request.
- `nil`, no return value, and other return types allow the request to continue.
- The response hook receives the complete response body as a Lua string.
- The response hook return value is ignored.

## [0.3.1] - 2026-06-07

### Changed

- Applied Rust formatting fixes across hooks, HTTP, main, and CLI tests.
- Updated request and response hook code formatting without changing behavior.

## [0.3.0] - 2026-06-07

### Added

- Added real HTTP request execution with reqwest.
- Added `RequestRecord` with method, URL, status, duration, timestamp, body,
  hook log, and response headers.
- Added configuration loading from `config.toml` and `.env`.
- Added `BASE_URL`, `TIMEOUT_SECS`, `DEFAULT_HEADERS`, and `HOOK_SCRIPT`
  environment overrides.
- Added default headers and base URL support.
- Added request timeout configuration.
- Added event-driven application state with `AppEvent` and `AppState`.
- Added an asynchronous event loop for application events.
- Added `--headless` JSON output for `send` and `inspect`.
- Added CLI integration tests for headless behavior and hooks.
- Added request logging, timing, and error event propagation.
- Added initial hook support and hook loading through configuration.

### Changed

- Changed `send` from placeholder output to actual HTTP delivery.
- Changed CLI execution to asynchronous Tokio flow.
- Changed request output to pretty JSON in headless mode.
- Changed non-headless request output to readable request record details.
- Changed application errors to flow through the event loop.

### Fixed

- Added application error logging and event propagation.
- Added request timing and response body capture.

## [0.1.0] - 2026-06-07

### Added

- Added initial Rust CLI application.
- Added Clap parser with `send --url <URL>` and `inspect --item <ITEM>`.
- Added `send` and `inspect` placeholder command execution.
- Added `--help` and `--version` CLI support through Clap.
- Added logging with `env_logger` and `log`.
- Added debug logging for parsed CLI arguments and selected commands.
- Added application error logging and error propagation.
- Added unit tests for send, inspect, missing subcommand, invalid subcommand,
  and successful command execution.
- Added CI workflow for build, test, and linting.
- Added initial README setup, usage, and project overview.
- Added project initialization and Cargo manifest.

### Changed

- Changed CLI errors to return `anyhow::Result`.
- Changed command execution to log selected commands and application errors.

[Unreleased]: https://github.com/khar-tui/khar/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/khar-tui/khar/releases/tag/v0.8.1
[0.8.0]: https://github.com/khar-tui/khar/releases/tag/v0.8.0
[0.5.1]: https://github.com/khar-tui/khar/releases/tag/v0.5.1
[0.5.0]: https://github.com/khar-tui/khar/releases/tag/v0.5.0
[0.3.1]: https://github.com/khar-tui/khar/releases/tag/v0.3.1
[0.3.0]: https://github.com/khar-tui/khar/releases/tag/v0.3.0
[0.1.0]: https://github.com/khar-tui/khar/releases/tag/v0.1.0
