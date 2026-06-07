# the-courier

`the-courier` is a small Rust CLI application for HTTP delivery, environment management, and interactive terminal workflows.

## Prerequisites

- `rustup`
- Rust stable toolchain installed

## Setup

```bash
cd the-courier
cargo build
```

## Install

```bash
cargo install --path .
```

## Usage

The TUI is now the default interface. Run the app normally to start the terminal UI.

```bash
cargo run -- send --url https://example.com
cargo run -- inspect --item env
```

For non-interactive or CI-friendly output, use `--headless`.

```bash
cargo run -- --headless send --url https://example.com
```

## Configuration

`the-courier` loads config from `config.toml` and overlays values from `.env`.

### `config.toml` schema

```toml
base_url = "https://api.example.com"
timeout_secs = 30
hook_script = "scripts/hook.sh"

default_headers = { Authorization = "Bearer TOKEN", "X-Env" = "prod" }
```

### `AppConfig` fields

- `base_url: Option<String>`
  - Optional base URL for relative request targets.
- `timeout_secs: u64`
  - Request timeout in seconds.
- `default_headers: HashMap<String, String>`
  - Headers added to every outgoing request.
- `hook_script: Option<String>`
  - Optional hook script reference used by the hook layer.

### `.env` overrides

- `BASE_URL`
- `TIMEOUT_SECS`
- `DEFAULT_HEADERS` (semicolon-separated `Key=Value;Key=Value` string)
- `HOOK_SCRIPT`

## Notes

- The repository uses `clap` for CLI parsing.
- Logging is enabled via `env_logger` and `log`.
- Error handling uses `anyhow`.
- The app is built around an async event bridge between HTTP and TUI layers.
