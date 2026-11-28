# Architecture

## Layout

| Path | Holds |
|---|---|
| `apps/desktop` | Tauri app. `src/` is the Svelte UI, `src-tauri/` the Rust shell. |
| `apps/cli` | The `harbor` command. |
| `crates/harbor-domain` | Types and rules. No I/O. |
| `crates/harbor-app` | Use cases, and the traits (ports) they need. |
| `crates/harbor-transcript` | Reads Claude Code session files. |
| `crates/harbor-store` | Harbor's own data in SQLite. |
| `crates/harbor-git` | Branch, status, diff, worktrees. |
| `crates/harbor-hooks` | Live status files written by `harbor hook`, read by the window. |
| `crates/harbor-host` | Starts host programs; goes through `flatpak-spawn` inside a sandbox. |
| `crates/harbor-pty` | Terminals. |
| `crates/harbor-hooks` | Live status and permission requests from Claude Code hooks. |
| `crates/harbor-scheduler` | Scheduled sessions. |
| `crates/harbor-testkit` | Fakes and fixtures for tests. |
| `packages/ui` | Shared Svelte components. |
| `packages/tokens` | Builds CSS variables from `themes/*.json`. |
| `packages/bindings` | TypeScript types that mirror the Rust types. |

## Dependency direction

`harbor-domain` ← `harbor-app` ← adapter crates ← `apps/desktop`, `apps/cli`

- `harbor-domain` depends on nothing in this repo.
- `harbor-app` depends only on `harbor-domain`.
- Adapter crates implement traits from `harbor-app` and never depend on each other.
- Apps build the services and call them. Commands hold no logic.

## Rules

- Harbor never writes to Claude Code's session files.
- The session file format is undocumented. All parsing stays in `harbor-transcript` and skips what it cannot read.
- Frontend code calls the backend only through `apps/desktop/src/lib/api`.
- Colours live only in `themes/*.json`.
