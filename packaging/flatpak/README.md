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
2. **Build without network.** Flathub forbids `--share=network` at build time. The Rust side can be
   listed with `flatpak-cargo-generator.py` from
   [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools). The frontend uses pnpm,
   which `flatpak-node-generator` does not read; either add an npm or yarn lockfile for packaging, or
   check whether pnpm support has landed. Then drop `build-args` from the manifest.
3. **Choose a licence.** The repository has none, and `project_license` says so. Flathub needs an
   open-source licence.
4. **Make the screenshots reachable.** The metainfo file points at `docs/screenshots/` on GitHub; the
   links work once the repository is public. They are taken from sample data, not real sessions.
5. **Confirm the name and ID.** "Harbor" is a working name; the ID and the `harbor://` link scheme
   cannot change after publication.
6. **Narrow the permissions if possible.** `--filesystem=home` and talking to
   `org.freedesktop.Flatpak` both draw review questions. Each has a comment in the manifest saying why.
