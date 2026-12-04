# Changelog

## Unreleased

## 0.2.1 - 2026-12-04

- Real plan limits (5-hour and weekly, with reset times) and each session's measured context window, read from Claude Code's status line. Off until switched on in Settings.

## 0.2.0 - 2026-12-04

- Right-click menus for sessions, tabs and the terminal; delete a session to the trash.
- A new session shows its details at once; + opens New session; tabs can be dragged into order.
- Commands menu for a running session; notice and notification when a terminal is waiting.
- Pasted images and text can be opened, from a Pasted tab or by clicking the placeholder.
- Budgets for the last five hours, seven days, and Fable; context window sized from the session's peak.
- Dark system menus and dialogs; settings columns no longer overlap.

## 0.1.3 - 2026-12-01

- Dropdowns close when you choose and work from the keyboard.
- Small-window fixes: status bar, memory page, tab row, details button.
- New-folder and typed-model boxes take the cursor; shortcut letters are set by pressing the key.
- Command line works without its database; symbolic links are not followed; exports drop NUL characters.
- End-to-end test report in docs/e2e-report.md.

## 0.1.2 - 2026-11-30

- Browse for a project folder in New session and Schedule.
- Model list with every current model, models from your own sessions, and a typed name.
- Budgets typed as 500k, 2.5M or a plain number; every form says what is wrong with a field.
- Layouts hold up in a small window; terminal text sizes up to 24.

## 0.1.1 - 2026-11-30

- Terminal: the last row is no longer hidden; links open in the browser on one click.
- Dropdowns are drawn by Harbor and follow the theme.
- Editor button offers VS Code, Zed and Antigravity.
- Token and context numbers refresh while sessions run.
- Harbor asks before closing; settings use two columns on wide windows.

## 0.1.0 - 2026-11-29

- Project scaffold.
- Session list, read-only transcripts, resume in a built-in terminal, new session dialog.
- Token usage, git changes, file and image preview, transcript search, command palette.
- Memory and settings pages, archive, rename, Markdown export, folders, split view.
- Open in VS Code or Zed, system terminal, fork, compact warning, status bar, JSON and HTML export.
- Templates, project defaults, budgets, fonts, zoom, spacing, custom shortcut letters, icon rail, focus mode.
- Configuration page, background tasks, automations, scripts folder, schedules.
- Markdown in transcripts, strict content security policy, local-time usage days, in-memory session cache.
- `harbor://` links, host commands through `flatpak-spawn`, MIT licence.
- Live status through a Claude Code plugin: working, needs you, finished; Activity view and notifications.
- Flatpak packaging files (not yet built).
