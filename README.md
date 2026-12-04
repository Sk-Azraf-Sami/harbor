<div align="center">

<img src="packaging/flatpak/io.github.sk_azraf_sami.harbor.svg" width="96" alt="Harbor icon">

# Harbor

**Every Claude Code session on your computer, in one window.**

Find a conversation from last week as easily as the one from this morning,
read it without starting anything, and pick it up again in a built-in terminal.

[![CI](https://github.com/Sk-Azraf-Sami/harbor/actions/workflows/ci.yml/badge.svg)](https://github.com/Sk-Azraf-Sami/harbor/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Sk-Azraf-Sami/harbor)](https://github.com/Sk-Azraf-Sami/harbor/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platform: Linux](https://img.shields.io/badge/platform-Linux-informational)

[Install](#install) · [Features](#features) · [Live status](#live-status) · [Command line](#command-line) · [Privacy](#privacy) · [Build from source](#build-from-source)

<img src="docs/screenshots/session.png" alt="A saved session with its transcript, token use and context window" width="100%">

</div>

> Harbor is an independent project. It is not affiliated with or endorsed by Anthropic.

## Why

Claude Code keeps every session as a file, but offers no good way to look back over them.
After a few weeks there are dozens, spread over many projects, and the one you want is a long
scroll through `--resume` away. Harbor reads those files and gives you a list you can search,
sort into folders, and act on.

## Features

**Find and organise**

- Every session in one list, grouped by day, filterable by title, project or branch
- Projects and their branches in the sidebar; your own folders, pins and an archive on top
- Search the text of every session, plain or regular expression
- A command palette and keyboard shortcuts for everything

**Read and resume**

- Read a saved transcript, with Markdown rendered, without starting Claude
- Resume in a built-in terminal, or fork into a copy and leave the original untouched
- Start a new session with a project folder, model, starting prompt, template or a fresh git worktree
- Show two tabs side by side; open plain shell tabs next to them

**See what happened**

- Tokens and context window for each session, with a warning when context is nearly full
- Files a session read or changed, with before and after diffs and image previews
- Prompts, shell commands, background tasks and subagents a session started
- Git branch, changed files, ahead and behind for the session's folder

**Keep an eye on things**

- Usage by day, project and model, with optional budgets
- Your plan's real 5-hour and weekly limits and each session's true context window, read from Claude Code's status line (opt-in)
- Live status of running sessions: working, needs you, finished (through a small plugin)
- Schedules that start a prompt in a project at a set time
- A read-only view of your Claude Code setup: MCP servers, hooks, permission rules and memory files

**Make it yours**

- Eleven themes, any installed font, zoom and compact spacing
- Open a session's folder or a changed file in VS Code or Zed
- Templates, per-project defaults, your own shortcut letters, scripts and automations
- Export a session as Markdown, JSON or a self-contained HTML page

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Token usage by day, project and model"><br><sub>Token usage by day, project and model</sub></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Themes and other settings"><br><sub>Themes, fonts, zoom and spacing</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/schedule.png" alt="Schedules"><br><sub>Start a prompt at a set time</sub></td>
    <td width="50%"><img src="docs/screenshots/setup.png" alt="Claude Code setup"><br><sub>Your MCP servers, hooks and permission rules</sub></td>
  </tr>
</table>

<sub>Screenshots show made-up sample data.</sub>

## Install

Harbor runs on Linux. You need [Claude Code](https://docs.anthropic.com/en/docs/claude-code) installed, since Harbor reads its session files and starts it for you.

### Debian and Ubuntu

Download `Harbor_<version>_amd64.deb` from the [latest release](https://github.com/Sk-Azraf-Sami/harbor/releases/latest), then:

```sh
sudo apt install ./Harbor_*_amd64.deb
```

This installs the app (it appears in your application menu as **Harbor**) and the `harbor` command.

To remove it: `sudo apt remove harbor`

### Other distributions

Build from source for now; see [below](#build-from-source). Flatpak packaging is in progress in [`packaging/flatpak`](packaging/flatpak).

## Live status

Harbor can show which sessions are working, which are waiting for you, and which have finished,
whichever terminal they run in. This needs a small Claude Code plugin, which you install yourself.
Harbor never changes Claude Code's settings.

Inside Claude Code:

```
/plugin marketplace add Sk-Azraf-Sami/harbor
/plugin install harbor-live@harbor
```

The plugin records only a session's state, the time, its folder and Claude Code's own
"waiting" message. It does not read prompts, tool inputs or file contents, and it sends nothing
over the network. More in [`integrations/claude-plugin`](integrations/claude-plugin).

## Command line

```sh
harbor ls                         # every session, newest first
harbor ls --json                  # the same, for scripts
harbor search "discount code"     # find text inside sessions
harbor search 'cart(Total)?' --regex
harbor usage                      # token totals by project, model and day
harbor export 0e2c9146 --format html > session.html
```

`harbor://session/<id>` links open a session in the running window.

## Privacy

- Harbor **only reads** Claude Code's session files and never changes them. The one exception is Delete, which you start yourself and which moves a session to the trash.
- Harbor leaves Claude Code's settings alone. The one exception is the **Real plan limits** switch, which puts Harbor in front of your status line to read your plan's limits and is undone by switching it off.
- Nothing leaves your computer. Harbor makes no network requests of its own.
- What you add in Harbor (pins, folders, names, schedules, settings) is kept in `~/.config/harbor`, apart from Claude Code.
- The window runs under a strict content security policy, and transcripts are rendered as parsed text, never as HTML.

## Build from source

You need Rust (stable), Node 22 or newer, pnpm, and Tauri's system libraries:

```sh
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev
```

```sh
git clone https://github.com/Sk-Azraf-Sami/harbor.git
cd harbor
pnpm install
pnpm tokens      # build the theme CSS
pnpm dev         # run the app
```

| Task | Command |
|---|---|
| Build a `.deb` | `pnpm --filter @harbor/desktop tauri build --bundles deb` |
| Run the command line tool | `cargo run -p harbor-cli -- ls` |
| Test | `cargo test --workspace` and `pnpm --filter @harbor/desktop test` |
| Lint | `cargo clippy --workspace --all-targets` and `pnpm check` |
| End-to-end tests | `just e2e` (needs Chrome or Chromium) |

The same tasks are in the [`justfile`](justfile).

## How it is built

A [Tauri](https://tauri.app) app: Rust behind, [Svelte](https://svelte.dev) in front, with the
terminal drawn by [xterm.js](https://xtermjs.org). The Rust side is split into small crates
around a core that knows nothing about files, git or the window, so each part can be tested on
its own. See [docs/architecture.md](docs/architecture.md).

## Status

Harbor is young (0.1) and has had little real-world use yet. In particular the Flatpak has not
been built, and live status, schedules and forking are new.
Claude Code's session file format is not documented and may change; Harbor skips what it cannot
read rather than fail.

Bug reports and ideas are welcome in [issues](https://github.com/Sk-Azraf-Sami/harbor/issues).

## License

[MIT](LICENSE)
