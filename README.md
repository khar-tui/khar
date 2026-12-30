# xar

`xar` is a small Rust CLI application for HTTP delivery, environment management, and interactive terminal workflows.

## Prerequisites

- `rustup`
- Rust stable toolchain installed

## Setup

```bash
cd xar
cargo build
```

## Install

```bash
cargo install --path .
```

## Usage

The TUI is the default interface. Run `xar` with no arguments to start it:

```bash
cargo run
```

The TUI opens with request history on the left, response detail on the right,
and command/status bars at the bottom.

- `:` enters command mode. Type a URL and press Enter to fire a request.
- `j` / `k` navigate history rows.
- `Tab` cycles focus between history, detail, and input panes.
- `Up` / `Down` scroll the detail pane when detail has focus.
- `r` reloads the configured Lua hook script from disk.
- `?` toggles the keybinding help overlay.
- `q` quits and restores the terminal.

CLI subcommands remain available when arguments are supplied:

```bash
cargo run -- send --url https://example.com
cargo run -- inspect --item env
```

Use `--headless` for non-interactive or CI-friendly output:

```bash
cargo run -- --headless send --url https://example.com
```

Load a Lua hook for one invocation with `--hook`:

```bash
cargo run -- --hook hooks/auth_header.lua send --url https://example.com
```

`--hook` overrides `hook_script` from `config.toml` and `HOOK_SCRIPT` from
`.env` for that invocation. Example scripts are available in the
[`hooks/`](hooks/) folder.

Use `--config` to load a configuration file other than `config.toml`:

```bash
cargo run -- --config /path/to/xar.toml send --url https://example.com
```

## Shell completions

`cargo build` generates Bash, Zsh, and Fish completions at build time. Generated
files are written under:

```text
target/debug/build/xar-*/out/completions/
```

For Bash, copy `xar.bash` to a completion directory such as
`~/.local/share/bash-completion/completions/xar`, then start a new shell.

For Zsh, copy `_xar` to a directory in `$fpath`, such as
`~/.zfunc/_xar`, and add `fpath=(~/.zfunc $fpath)` to `~/.zshrc`.

For Fish, copy `xar.fish` to `~/.config/fish/completions/xar.fish`.

## Configuration

`xar` loads config from `config.toml` and overlays values from `.env`.

### `config.toml` schema

```toml
base_url = "https://api.example.com"
timeout_secs = 30
hook_script = "hooks/auth_header.lua"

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
  - Optional path to a Lua hook script.

### `.env` overrides

- `BASE_URL`
- `TIMEOUT_SECS`
- `DEFAULT_HEADERS` (semicolon-separated `Key=Value;Key=Value` string)
- `HOOK_SCRIPT`

## Lua hooks

Set `hook_script` in `config.toml`, `HOOK_SCRIPT` in `.env`, or pass `--hook`
with the script path. `--hook` overrides the other two settings for that
invocation. The script loads when the application starts. In the TUI, press `r` to reload
the script from disk without restarting. The Lua runtime is Lua 5.4.

The script can define either or both of these global functions:

```lua
function on_request(url, headers)
    -- Modify headers or return a string to abort the request.
end

function on_response(status, body)
    -- Inspect the response.
end
```

### `on_request(url, headers)`

- `url` is the final request URL as a Lua string.
- `headers` is a mutable Lua table containing the outgoing request headers.
- Header names are strings and are normalized to lowercase by the HTTP layer.
- Header values are strings.
- Assigning a header value adds or replaces it:

```lua
headers["authorization"] = "Bearer TOKEN"
```

- To remove a header, assign `nil`:

```lua
headers["x-header-to-remove"] = nil
```
- A string return value aborts the request and is shown as the application error.
  Returning `nil` or no value allows the request to continue.
- Any other return type is ignored.
- Request-hook errors abort the request.
- Every header name and value must be a string. Invalid header values cause the
  request to fail.

### `on_response(status, body)`

- `status` is the HTTP status code as a Lua number.
- `body` is the response body as a Lua string.
- `#body` returns the body length in bytes.
- The callback's return value is ignored.
- Response-hook errors are logged and do not fail the HTTP request.

Lua's standard `print()` function writes to standard output. Example scripts are
provided in [`hooks/`](hooks/):

- [`auth_header.lua`](hooks/auth_header.lua) injects a bearer Authorization header.
- [`log_response.lua`](hooks/log_response.lua) prints the status and body length.

## Notes

- The repository uses `clap` for CLI parsing.
- Logging is enabled via `env_logger` and `log`.
- Error handling uses `anyhow`.
- The app is built around an async event bridge between HTTP and TUI layers.
