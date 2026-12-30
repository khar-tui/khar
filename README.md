# khar  🫏

`khar` is an open-source terminal HTTP client and API testing tool built in Rust
with Ratatui for Linux and macOS. It has a keyboard-driven TUI for sending
requests, inspecting responses, and managing reusable API collections and
environments.

The name is Persian خر (donkey): a small, reliable courier that carries requests
and brings back responses.

The crates.io package is `khar`; the installed binary remains `khar`.

## Features

- Default ratatui terminal UI when no arguments are supplied.
- Three-pane TUI with request history, response detail, command, and status.
- URL request submission from command mode.
- History navigation, pane focus, detail scrolling, help overlay, and quit keys.
- Live Lua hook reload from disk.
- Request history with status colors and selected-row highlighting.
- Response detail with status, headers, body, timestamp, duration, and hook log.
- `send --url <URL>` HTTP delivery.
- `inspect --item <ITEM>` environment inspection.
- `--headless` pretty JSON output for automation and CI.
- `--hook <PATH>` per-invocation Lua hook override.
- `--config <PATH>` per-invocation configuration-file override.
- `config.toml` and `.env` configuration overlays.
- Base URL, timeout, default headers, and hook script configuration.
- Lua 5.4 request and response hooks.
- Request hooks can mutate headers or abort requests.
- Response hooks can inspect status and complete response body.
- Vendored Lua runtime; no system Lua installation required.
- Bash, Zsh, and Fish completions generated at build time.
- Async event loop and Tokio HTTP delivery.
- Structured application errors and logging.
- Panic-safe terminal restoration.
- MIT licensed.

## Screenshots

### Main TUI

![khar main terminal UI](docs/screenshots/tui-main.png)

This PNG renders real 80×24 terminal capture content from `khar`. It shows
request history, response detail, command input, and status.

[Raw terminal capture](docs/screenshots/tui-main.capture.txt)

### Command mode

![khar command mode](docs/screenshots/tui-command.png)

This PNG renders real 80×24 terminal capture content from `khar`. Command mode
accepts a URL and submits it with Enter.

[Raw terminal capture](docs/screenshots/tui-command.capture.txt)

## Prerequisites

- `rustup`
- Rust stable toolchain
- A terminal with ANSI color and alternate-screen support

## Install

Install from crates.io:

```bash
cargo install khar --locked
```

The installed executable is named `khar`.

Or build from this repository:

```bash
git clone https://github.com/khar-tui/khar.git
cd khar
cargo build --release
```

The release binary is at `target/release/khar`.

## Quick start

Run without arguments to open the TUI:

```bash
khar
```

In the TUI:

- `:` enters command mode.
- Type a URL and press Enter to submit.
- `j` / `k` navigate history.
- `Tab` cycles history, detail, and input focus.
- `Up` / `Down` scroll detail when detail has focus.
- `r` reloads the configured Lua hook.
- `?` toggles keybinding help.
- `q` quits and restores the terminal.

Run CLI subcommands for scripts:

```bash
khar send --url https://example.com
khar inspect --item env
```

Use headless JSON:

```bash
khar --headless send --url https://example.com
```

Pipe JSON to a formatter:

```bash
khar --headless send --url https://example.com | jq
```

Load one hook for one invocation:

```bash
khar --hook hooks/auth_header.lua send --url https://example.com
```

Load a different configuration file:

```bash
khar --config /path/to/khar.toml send --url https://example.com
```

## Configuration

`khar` loads `config.toml` from the current directory, then overlays `.env`
values. `--config <PATH>` replaces the default `config.toml` path.

### `config.toml`

```toml
base_url = "https://api.example.com"
timeout_secs = 30
hook_script = "hooks/auth_header.lua"

default_headers = { Authorization = "Bearer TOKEN", "X-Env" = "prod" }
```

### Fields

- `base_url: Option<String>`: optional base URL for relative targets.
- `timeout_secs: u64`: request timeout in seconds.
- `default_headers: HashMap<String, String>`: headers added to every request.
- `hook_script: Option<String>`: optional Lua hook path.

### `.env` overrides

- `BASE_URL`
- `TIMEOUT_SECS`
- `DEFAULT_HEADERS` as `Key=Value;Key=Value`
- `HOOK_SCRIPT`

CLI precedence:

1. `--config <PATH>` selects the configuration file.
2. `--hook <PATH>` overrides configured or environment hook path.
3. `.env` overrides `config.toml`.

## Lua hooks

The vendored Lua runtime is Lua 5.4.

```lua
function on_request(url, headers)
    -- Modify headers or return a string to abort.
end

function on_response(status, body)
    -- Inspect status and complete response body.
end
```

### `on_request(url, headers)`

- `url` is the final request URL.
- `headers` is a mutable Lua table.
- Header names and values must be strings.
- Assign a value to add or replace a header.
- Assign `nil` to remove a header.
- Return a string to abort the request.
- Return `nil`, no value, or another type to continue.
- Request-hook errors abort the request.

```lua
headers["authorization"] = "Bearer TOKEN"
headers["x-header-to-remove"] = nil
```

### `on_response(status, body)`

- `status` is the HTTP status code.
- `body` is the complete response body.
- `#body` returns body length in bytes.
- Return values are ignored.
- Response-hook errors are logged and do not fail HTTP delivery.

Example scripts:

- [`auth_header.lua`](hooks/auth_header.lua): injects bearer authorization.
- [`log_response.lua`](hooks/log_response.lua): prints status and body length.

## Shell completions

`cargo build` generates Bash, Zsh, and Fish completions at build time.

Generated files:

```text
target/debug/build/khar-*/out/completions/
```

### Bash

Copy `khar.bash` to:

```text
~/.local/share/bash-completion/completions/khar
```

Start a new shell.

### Zsh

Copy `_khar` to a directory in `$fpath`, for example:

```text
~/.zfunc/_khar
```

Add:

```zsh
fpath=(~/.zfunc $fpath)
```

to `~/.zshrc`, then start a new shell.

### Fish

Copy `khar.fish` to:

```text
~/.config/fish/completions/khar.fish
```

Start a new shell.

## Development

### Setup

```bash
git clone https://github.com/khar-tui/khar.git
cd khar
cargo build
```

### Validation

Run all checks before submitting a change:

```bash
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

Run the exact 80×24 TUI layout test:

```bash
cargo test tui::layout::tests::layouts_80_by_24_without_overflow_or_overlap -- --exact
```

Run headless JSON through a non-TTY pipe:

```bash
khar --headless send --url https://example.com | jq
```

### Project structure

- `src/main.rs`: application entry point and command execution.
- `src/cli.rs`: shared Clap CLI definition.
- `src/config.rs`: configuration loading and overlays.
- `src/http.rs`: HTTP delivery.
- `src/hooks.rs`: Lua hook runner and hook application.
- `src/events.rs`: event loop and shared application state.
- `src/tui/`: terminal UI layout, history, detail, and input.
- `src/lib.rs`: library target for docs.rs.
- `build.rs`: build-time shell completion generation.
- `tests/`: CLI and headless integration tests.
- `src/snapshots/`: insta hook snapshots.

## Contributing

Contributions are welcome.

1. Fork the repository and create a focused branch.
2. Keep changes small and related to one behavior.
3. Add or update tests for behavior changes.
4. Update README and CHANGELOG for user-visible changes.
5. Run `cargo test --all-targets`.
6. Run `cargo clippy --all-targets -- -D warnings`.
7. Run `cargo fmt --all -- --check`.
8. Open a pull request with behavior, rationale, and validation.

Use Rust stable. Preserve existing behavior and terminal UX.
Do not add unrelated crates or workspace complexity.
Keep `main.rs` minimal; place new modules under `src/`.

Report bugs with:

- Operating system and Rust version.
- `khar --version` output.
- Exact command or TUI key sequence.
- Expected and actual behavior.
- Relevant error output.

## License

MIT. See [`LICENSE`](LICENSE).
