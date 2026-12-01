# Interface end-to-end tests

```sh
pnpm --filter @harbor/desktop e2e
```

`run.mjs` starts the dev server and a headless Chrome, runs `suite.mjs`, and stops both.
The app shows sample data outside Tauri, so nothing here touches real sessions or the Rust side;
the command line has its own suite in `apps/cli/e2e`.

- `cdp.mjs`: a small driver for Chrome's debugging port. No packages.
- `suite.mjs`: the checks. Each starts from empty storage and is tried twice before it fails.
- `out/`: screenshots of every page at three window sizes, and `results.json`. Not committed.

What this cannot see: anything that only happens in the real window, such as the system folder
chooser, the close question, zoom and desktop notifications.
