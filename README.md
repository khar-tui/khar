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

Set `hook_script` in `config.toml` or `HOOK_SCRIPT` in `.env` to the path of a Lua
script. The script is loaded once when the application starts. The Lua runtime is
Lua 5.4.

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
