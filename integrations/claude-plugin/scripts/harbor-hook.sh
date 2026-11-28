#!/bin/sh
# Hands one Claude Code hook event to Harbor. Always quiet and always successful:
# whatever goes wrong here must never slow down or stop the session that called it.
event="$1"
note="$HOME/.local/state/harbor/app-path"

if command -v harbor >/dev/null 2>&1; then
  harbor hook "$event" >/dev/null 2>&1
elif command -v harbor-desktop >/dev/null 2>&1; then
  harbor-desktop hook "$event" >/dev/null 2>&1
elif [ -r "$note" ] && app=$(cat "$note") && [ -x "$app" ]; then
  # Harbor is not on PATH (an AppImage, say) but has told us where it is.
  "$app" hook "$event" >/dev/null 2>&1
elif command -v flatpak >/dev/null 2>&1 && flatpak info io.github.sk_azraf_sami.harbor >/dev/null 2>&1; then
  flatpak run --command=harbor io.github.sk_azraf_sami.harbor hook "$event" >/dev/null 2>&1
else
  # Harbor is not installed; read the input so the sender is not left with a closed pipe.
  cat >/dev/null
fi
exit 0
