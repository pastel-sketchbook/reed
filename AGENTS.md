---
description: Rust project conventions for reed.
globs: "*.rs, Cargo.toml, Cargo.lock"
alwaysApply: true
---

# Rust — reed

Production-grade terminal markdown viewer powered by libghostty-vt.
This is a Rust 2024-edition project. Use `cargo` for all build/test/run tasks.

## Build & Run

- `cargo build` to compile (requires Zig 0.17.x on PATH).
- `cargo run -- <file.md>` to view a markdown file.
- `cargo run` (no args) to launch the fzf file picker with preview.
- `cargo test` to run unit tests.
- `cargo clippy` for lints.
- `cargo fmt` to format code.
- libghostty-vt links the native archive statically — no `DYLD_LIBRARY_PATH` prefix is needed (only required if built with `--features link-dynamic`).

## Install (macOS / Apple Silicon)

```sh
cargo build --release
cp target/release/reed ~/bin/reed
codesign -f -s - ~/bin/reed    # REQUIRED: cp invalidates ad-hoc signature
```

## Dependencies

Core crates: `libghostty-vt` (git, Uzaaft/libghostty-rs), `termimad`, `crossterm`, `clap` (derive), `anyhow`, `tracing`, `tracing-subscriber`.

## Architecture

```
src/
  main.rs       — entry point, CLI args (clap), tracing init
  viewer.rs     — core viewer loop: Terminal + RenderState + frame rendering
  input.rs      — keyboard/scroll event handling (crossterm events → ScrollViewport)
```

## Key Design Decisions

- **libghostty-vt as VT backend**: Markdown is rendered to ANSI via termimad, fed into a Terminal instance, then read back cell-by-cell for display.
- **Dirty tracking**: Only redraws rows marked dirty; forces Full redraw on scroll/resize.
- **Scrollback**: Uses Terminal scrollback for document navigation (ScrollViewport::Delta, Top, Bottom).
- **Single-threaded**: All libghostty-vt types are !Send; everything runs on the main thread.

## Conventions

- Use `anyhow::Result` for all fallible functions.
- Use `tracing::{info, warn, error, debug}` instead of `println!` / `eprintln!`.
- Keep modules small and focused; one responsibility per file.
