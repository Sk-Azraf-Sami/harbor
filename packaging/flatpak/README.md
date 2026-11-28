# Flatpak packaging

These files describe Harbor to Flatpak and to app stores such as GNOME Software.
**The Flatpak has not been built or run yet.** The desktop file and the metainfo file pass
`desktop-file-validate` and `appstreamcli validate`; the manifest is untested.

| File | Purpose |
| --- | --- |
| `io.github.sk_azraf_sami.harbor.yml` | Build manifest |
| `io.github.sk_azraf_sami.harbor.desktop` | Launcher entry |
| `io.github.sk_azraf_sami.harbor.metainfo.xml` | Store listing |
| `io.github.sk_azraf_sami.harbor.svg` | Scalable icon |

The Flatpak ID uses underscores because Flatpak does not allow hyphens there. Tauri's own
identifier (`io.github.sk-azraf-sami.harbor`) cannot contain underscores, so the two differ on purpose.

## Local build

```sh
flatpak install flathub org.gnome.Platform//49 org.gnome.Sdk//49 \
  org.freedesktop.Sdk.Extension.rust-stable//25.08 org.freedesktop.Sdk.Extension.node22//25.08
flatpak-builder --user --install --force-clean build-dir packaging/flatpak/io.github.sk_azraf_sami.harbor.yml
flatpak run io.github.sk_azraf_sami.harbor
```

Check the runtime version first; `49` was current when this was written.

## Before Flathub

1. **Try it in the sandbox.** Harbor starts `claude`, `git`, editors and your own scripts through
   `flatpak-spawn --host` when it finds itself in a Flatpak (`crates/harbor-host`). The command lines
   it builds are unit-tested, but nothing has been run inside a real sandbox yet.
2. **Build without network.** Flathub forbids `--share=network` at build time. Run
   `packaging/flatpak/generate-sources.sh`; it writes `cargo-sources.json` and `node-sources.json`
   with the official generators (pnpm lockfiles are supported). Then in the manifest: add both files
   under `sources`, drop `build-args`, set `CARGO_NET_OFFLINE: 'true'`, fetch with
   `cargo --offline fetch`, install with `pnpm install --offline --frozen-lockfile`, and add pnpm
   itself as a source in place of the `npm install --global` line. The generator's README does not
   say where it puts the pnpm store, so check the top of `node-sources.json` for the folder to point
   `pnpm config set store-dir` at. None of this has been run yet.
3. **Make the screenshots reachable.** The metainfo file points at `docs/screenshots/` on GitHub; the
   links work once the repository is public. They are taken from sample data, not real sessions.
4. **Confirm the name and ID.** "Harbor" is a working name; the ID and the `harbor://` link scheme
   cannot change after publication.
5. **Narrow the permissions if possible.** `--filesystem=home` and talking to
   `org.freedesktop.Flatpak` both draw review questions. Each has a comment in the manifest saying why.
