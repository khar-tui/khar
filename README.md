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

## Quick start

```bash
cargo run -- send --url https://example.com
cargo run -- inspect --item env
```

## Notes

- The repository uses `clap` for CLI parsing.
- Logging is enabled via `env_logger` and `log`.
- Error handling uses `anyhow`.
