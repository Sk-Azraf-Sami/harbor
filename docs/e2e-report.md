# End-to-end test report

- **Version tested:** 0.1.2 (`aeac886`), installed `.deb` and source tree
- **Date:** 2026-12-01
- **Platform:** Ubuntu 24.04, X11, WebKitGTK 4.1; browser checks in Chrome 158

## Status

**All 18 issues below are fixed in 0.1.3.** Each fix was checked again with the same scripted browser or command-line step that found it, and the full interface suite was rerun afterwards: 72 checks, 69 passed. The other three were looked at one by one. Two were the test's own fault (settings left over from an earlier run, and a selector that also matched unrelated rows). The third showed that the first fix for issue 7 was not enough, since clicking back into the letter box still blocked typing; that box now reads the pressed key directly.

Issue 11 was fixed the small way: Harbor's own bar no longer repeats the name. Removing the desktop's title bar instead would also have saved the height, but it could not be checked in the real window.

## Verdict

No crash, no data loss and no security problem was found. **18 issues** were found: 4 medium, 12 low, 2 notes. The two that a user will hit first are both in the new dropdowns (issues 1 and 2).

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 4 |
| Low | 12 |
| Note | 2 |

## What was run

| Layer | How | Result |
|---|---|---|
| Rust: format, lint | `cargo fmt --check`, `cargo clippy -D warnings` | clean |
| Rust: unit and integration tests | `cargo test --workspace` | 69 passed, 0 failed |
| Frontend: types | `svelte-check` | 215 files, 0 errors, 0 warnings |
| Frontend: unit tests | `vitest` | 71 passed, 0 failed |
| Frontend: production build | `vite build` | builds |
| Dependencies | `pnpm audit --prod` | no known vulnerabilities |
| Command line, end to end | installed `harbor` against a synthetic home folder with 9 awkward session files | 31 cases, 4 issues |
| Hook recorder, end to end | `harbor hook` with good, bad, hostile and 3 MB input | all handled; no tool input stored |
| Interface, end to end | a browser driven by script: 72 scripted checks plus follow-up probes, sample data | 14 issues |
| Layout sweep | 7 pages × 3 window sizes (900×560, 1280×800, 1920×1080), 21 screenshots | 3 issues |
| Colour contrast | 11 text/background pairs in each of the 11 themes | all ≥ 4.5 : 1 |
| Installed app | the running 0.1.2 window captured and inspected; state files checked | works; 1 issue |

The synthetic session files were: a normal session, a second one in the same project, a file with garbage and half-written lines, an empty file, a file name with spaces and brackets, a 3 MB single line plus 3000 prompts, Unicode with script tags and a NUL character, a symbolic link pointing outside the folder, a non-session file, and a session made only of hidden lines.

The first scripted run flagged 35 of 72 checks. Each was re-examined by hand; 21 of those were the same status-bar item counted on every page, and 8 were mistakes in the test script (wrong selector, not the app). The issues below are only the ones confirmed on re-examination.

## Issues

### Medium

**1. A dropdown in Settings stays open after you choose**
- Where: every dropdown that sits inside a settings row (Zoom, Spacing, Terminal text size, Editor).
- Steps: Settings → click Zoom → click `110%`.
- Expected: value changes and the list closes.
- Actual: value changes, list stays open. A second click on the button closes it; the click after that opens it again.
- Cause: the row is a `<label>` that wraps the dropdown. The click on an option bubbles to the label, which "clicks" its control, the dropdown button, and reopens the list.
- Not affected: dropdowns outside a label (session header, New session dialog).

**2. Dropdown lists cannot be used from the keyboard**
- Where: every `Dropdown`.
- Steps: open any dropdown by mouse or with ↓, then press ↓, Enter or Escape.
- Expected: arrows move the highlight, Enter chooses, Escape closes.
- Actual: focus stays on the button. Arrows do nothing, Escape does not close the list, and Enter presses the button again.
- Cause: the list is focused while it is still `visibility: hidden` (its position is set in the same tick), and a hidden element cannot take focus.

**3. Memory page collapses in a small window**
- Steps: window at 900×560 with sidebar and session list open → Tools → Memory files.
- Actual: the file list keeps its fixed 280 px and the text column is left about 40 px wide, one word per line.
- Expected: the file list should shrink or move above the text.

**4. Right end of the status bar is cut off**
- Steps: window at 1280 px or narrower, all panels open, a session with a long branch name.
- Actual: the bar's content is wider than the bar (818 px in 763 px measured). "… new tokens today", and with it the budget warning, runs off the right edge.
- Expected: the left items should shorten first; the budget is the part that must stay visible.

### Low

**5. "New folder" name box is not focused**
- Steps: sidebar → `+` beside My folders, then type.
- Actual: the box appears but focus stays on the `+` button, so typing goes nowhere until the box is clicked. Creating works once it is clicked.

**6. "Another model…" name box is not focused**
- Steps: New session → Model → Another model…, then type.
- Actual: the dropdown hands focus back to its own button, taking it from the new text box.

**7. Shortcut letter box sticks after a refused letter**
- Steps: Settings → Keyboard → click the letter for Command palette → type `N` (already used) → type `K`.
- Actual: `N` is refused correctly, but the box is now full with nothing selected, so `K` is ignored until the letter is selected again by hand.

**8. Many open tabs become unreadable**
- Steps: open 12 tabs.
- Actual: every tab shrinks until titles read "C…", "D…". There is no scrolling and no list of tabs.

**9. Status bar "tokens today" is a small target**
- It is 17 px tall. Everything else clickable is at least 20 px.

**10. Details panel can vanish while its button stays lit**
- Below about 640 px of work area the details are hidden on purpose, but the title-bar button still shows them as on, with nothing saying why they are gone.

**11. Two title bars in the installed app**
- The desktop draws its own "Harbor" title bar and Harbor draws a second one under it. About 38 px of height is spent twice.

**12. Command line refuses to run when its database is unreadable**
- Steps: make `~/.config/harbor/harbor.db` unreadable or corrupt, run `harbor ls`.
- Actual: `harbor: could not read sessions: file is not a database`, exit 1. `ls`, `search` and `usage` do not need the database.
- Expected: carry on without pins, as the window does.

**13. A symbolic link in the projects folder is followed**
- A `.jsonl` link pointing anywhere on disk is opened and listed as a session. Nothing readable leaked in the test (the target had no valid lines), and the folder is the user's own, but Harbor's other file reads refuse to leave their folder and this one does not.

**14. Exports keep NUL characters**
- A transcript containing a NUL character produces Markdown, JSON and HTML files with that byte in them. Some editors and `grep` then treat the file as binary.

**15. `harbor export ''` gives the wrong message**
- Says "more than one session matches". An empty id should be refused as empty.

**16. `harbor export --help` is out of date**
- Says "Print a session as Markdown"; the command also writes JSON and HTML.

### Notes

**17. No favicon**
- The page asks for `/favicon.ico` and gets a 404. Seen only in a browser; harmless in the app.

**18. `harbor-desktop --version` prints nothing**
- With Harbor already open, any second launch hands over to the running window and exits, including `--version` and `--help`.

## Passed, worth knowing

- All 11 themes apply and give distinct looks; every text/background pair tested meets 4.5 : 1.
- No page scrolls as a whole, no control is cut off (apart from issue 4), no button lacks a name, no field lacks a label, no duplicate ids, at all three window sizes.
- Command palette, panel shortcuts, focus mode, Alt+number, `j`/`k`/`g`/`G`/Enter in the list.
- Sidebar views, folding remembered across reload, folder create / rename / delete with confirmation.
- Session view opens at the latest message; all six details tabs; diff preview in both layouts; image preview; prompt jump; export and copy notices; rename; pin; archive; move to folder; editor menu with three editors.
- Resume, fork, shell tab, split view, "Compact now" typing `/compact`, terminal fitting its box.
- New session: empty folder, bad branch name and option-like extra folder are each refused with a message; template fills the prompt; model list has 10+ entries; the command preview matches the form.
- Settings: budgets (`lots` refused, `500k` and `1.5m` accepted and shown in the status bar), fonts, templates, theme and spacing surviving a reload, "reopen tabs" off.
- Command line: garbage lines skipped, empty file listed, odd file names, 3 MB line in 0.01 s, invalid pattern reported with exit 1, a pattern built to be slow finished in 0.03 s, HTML export escapes script tags.
- Hooks: path-like session ids refused, unknown events ignored, 3 MB of input accepted without error, tool input never written to disk, no temporary files left behind.
- Installed app: window draws correctly under the strict content policy, the terminal's last rows are visible, two real sessions were running in it, the state file is written once per change and not in a loop.

## Not tested

- **Clicks in the installed window.** No tool on this machine can click inside it, so every interface check ran in a browser against sample data. Anything that depends on WebKitGTK rather than Chrome could differ; the system folder chooser, the close dialog, zoom and desktop notifications were not exercised at all.
- **Backend commands through the window** (git status, diffs, folder check, opening editors, links, the system terminal): covered by unit tests and by the command line, not called from the interface.
- **Idle CPU and memory.** Two sessions were producing output in the app during the test, so the 20–70 % seen in the web process says nothing about an idle window.
- **`harbor://` links, live status and schedules in the running app.** Skipped so as not to switch tabs or raise notifications in a window that was in use. Each has unit tests and was run by hand earlier.
- **Flatpak, AppImage, Wayland, other distributions.**
- **Claude Code itself** was never driven by the test.

## Reproducing

Both suites are in the repository and run in CI on every push:

- `apps/cli/e2e/cli.mjs` builds a made-up home folder with the awkward session files listed above and runs the `harbor` command against it: 17 checks.
- `apps/desktop/e2e/` drives a headless Chrome over its debugging port with Node's built-in WebSocket, with no extra packages: 72 checks against the sample data, each tried a second time before it counts as failed.

Run them with `just e2e`. Screenshots from the layout sweep land in `apps/desktop/e2e/out/`.
