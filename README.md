# Harbor

A Linux desktop app that lists, organises and resumes Claude Code sessions.

Status: scaffold. The app lists sessions found in `~/.claude/projects`; nothing else is built yet.

## Requirements

- Rust (stable), Node 20+, pnpm
- Tauri system libraries on Debian/Ubuntu:
  `sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev`

## Commands

| Task | Command |
|---|---|
| Install frontend packages | `pnpm install` |
| Build theme CSS | `pnpm tokens` |
| Run the desktop app | `pnpm dev` |
| Run the CLI | `cargo run -p harbor-cli -- ls` |
| Test | `cargo test --workspace` |
| Lint | `cargo clippy --workspace --all-targets` and `pnpm check` |

The same tasks are in the `justfile`.

## Layout

See [docs/architecture.md](docs/architecture.md).

## License

[MIT](LICENSE)
