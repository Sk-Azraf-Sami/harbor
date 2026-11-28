# 1. Workspace layout

Date: 2026-11-28

## Decision

One Cargo workspace and one pnpm workspace: `apps/` for things that run, `crates/` for Rust libraries, `packages/` for shared TypeScript. Business logic sits in crates behind traits; the Tauri app and the CLI are thin.

## Why

- The CLI and the desktop app share the same logic without copying it.
- Terminal, git and Claude file access can be faked in tests.
- It is the layout used by Tauri itself and by larger Tauri apps, so it is familiar.

## Cost

More crates to wire up than a single `src-tauri` folder.
