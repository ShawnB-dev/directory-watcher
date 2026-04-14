# directory-watcher

A small Rust CLI for recursively watching a directory and printing timestamped filesystem events to stdout.

## Overview

`directory-watcher` is a command-line utility for monitoring file and directory changes from the terminal. It watches a target directory recursively, prints startup configuration, and then reports filesystem events such as creates, modifies, removes, and rename-like changes as they occur.

## Features

- Recursive directory watching
- Timestamped event output
- Optional positional path argument
- Defaults to the current directory (`.`) when no path is provided
- Optional polling mode with `--poll`
- Configurable debounce interval with `--debounce-ms <u64>`
- Clear startup configuration output
- Built with stable Rust using common crates

## Installation

### Prerequisites

- Stable Rust
- Cargo

Install Rust from: <https://www.rust-lang.org/tools/install>

### Get the source

```bash
git clone https://github.com/your-user/directory-watcher.git
cd directory-watcher
```

## Build

Build in debug mode:

```bash
cargo build
```

Build in release mode:

```bash
cargo build --release
```

Run directly with Cargo:

```bash
cargo run --
```

## Usage

```text
directory-watcher [PATH] [--poll] [--debounce-ms <u64>]
```

### Positional argument

- `PATH`  
  Directory to watch recursively. If omitted, the program watches `.`.

### Options

| Option | Description |
| --- | --- |
| `--poll` | Prefer polling mode instead of the native filesystem backend |
| `--debounce-ms <u64>` | Set the debounce interval in milliseconds |

## Usage examples

Watch the current directory:

```bash
cargo run --
```

Watch a specific folder:

```bash
cargo run -- ./src
```

Watch a specific folder using polling mode:

```bash
cargo run -- ./src --poll
```

Set a custom debounce interval:

```bash
cargo run -- ./src --debounce-ms 500
```

Use both options together:

```bash
cargo run -- . --poll --debounce-ms 750
```

## Example output

```text
Starting directory-watcher
Path: .
Mode: native
Debounce: 500 ms
Watching recursively...

[2026-01-01 12:00:00] create: ./notes.txt
[2026-01-01 12:00:02] modify: ./notes.txt
[2026-01-01 12:00:05] rename: ./notes.txt -> ./notes-old.txt
[2026-01-01 12:00:08] remove: ./notes-old.txt
```

If `--poll` is enabled, the startup mode line will indicate polling mode instead of native mode.

## Development notes

- Package metadata is defined in `Cargo.toml`.
- The crate name is `directory-watcher`, version `0.1.0`, edition `2024`.
- The project is intended to remain straightforward and idiomatic.
- Filesystem events are printed in a human-readable, timestamped format.
- Use `cargo fmt` to keep formatting consistent.
- Use `cargo run -- --help` to inspect the final generated CLI help text.

## Limitations

- Exact event behavior can vary by operating system and filesystem backend.
- Some editors may emit multiple modify events for a single save.
- Rename operations may appear differently depending on platform support.
- Polling mode may consume more CPU than native notifications.
- Debounce timing affects how quickly bursts of events are reported.

## License

This project is licensed under the MIT License. See `LICENSE` for the full text.