# Changelog

## [0.5.0] - 2026-12-30

### Added

- Added a Lua 5.4 hook system for request and response handling.
- Added `on_request(url, headers)` hooks that receive the final request URL and
  a mutable header table. Hooks can add, replace, or remove headers, and can
  return a string to abort the request with an application error.
- Added `on_response(status, body)` hooks that receive the HTTP status and
  response body for observation. Response-hook errors are logged without
  failing the HTTP request.
- Added hook loading from `hook_script` in `config.toml`, `HOOK_SCRIPT` in
  `.env`, or the global `--hook <SCRIPT>` CLI flag. The CLI flag overrides the
  configured script for one invocation.
- Added example request and response scripts in the [`hooks/`](hooks/) folder:
  `auth_header.lua` and `log_response.lua`.

### Design

- Hooks are loaded once at application startup and execute in a vendored Lua
  5.4 runtime.
- The request hook runs after the final URL and default headers are prepared,
  but before the HTTP request is sent. Header names and values are validated
  as strings before the updated table is applied.
- A string returned by `on_request` is an explicit request-abort signal;
  `nil`, no return value, and other return types allow the request to continue.
- Request-hook failures abort the request. Response-hook failures are isolated
  from HTTP delivery and logged so response handling remains best-effort.
- The response hook receives the complete response body as a Lua string and
  its return value is ignored.
