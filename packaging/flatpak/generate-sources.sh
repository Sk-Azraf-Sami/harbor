#!/bin/sh
# Writes the two source lists Flathub needs to build Harbor without network access.
# Run it again whenever Cargo.lock or pnpm-lock.yaml changes. It installs the official generators
# from flatpak-builder-tools into a throwaway Python environment and touches nothing else.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

python3 -m venv "$work/venv"
. "$work/venv/bin/activate"
pip install --quiet tomlkit aiohttp \
  "git+https://github.com/flatpak/flatpak-builder-tools.git#subdirectory=node"
curl -fsSL -o "$work/flatpak-cargo-generator.py" \
  https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py

python3 "$work/flatpak-cargo-generator.py" "$root/Cargo.lock" -o "$here/cargo-sources.json"
flatpak-node-generator pnpm "$root/pnpm-lock.yaml" -o "$here/node-sources.json"

echo "Wrote cargo-sources.json and node-sources.json in $here"
