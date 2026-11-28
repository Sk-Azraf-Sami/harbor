# Harbor live status plugin

A Claude Code plugin that lets Harbor show, for every running session, whether Claude is
working, waiting for you, or finished.

## What it does

On five events (prompt sent, tool finished, notification, turn finished, session ended) it runs
`harbor hook <event>`. Harbor keeps one small file per session in `~/.local/state/harbor/live/`
holding the state, the time, the folder and, when Claude is waiting, Claude Code's own message.

It does not read your prompts, tool inputs or file contents, and it sends nothing over the network.
Without Harbor installed it does nothing.

## Install

Inside Claude Code:

```
/plugin marketplace add Sk-Azraf-Sami/harbor
/plugin install harbor-live@harbor
```

The plugin looks for `harbor`, then `harbor-desktop`, then wherever Harbor last said it was running
from, then the Flatpak. So it works with the `.deb`, the AppImage and the Flatpak once Harbor has been
opened one time.

## Remove

```
/plugin uninstall harbor-live@harbor
```
