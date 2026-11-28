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

1. **Run host programs from the sandbox.** Harbor starts `claude` and `git`, which live on the host.
   Inside Flatpak they must be started through `flatpak-spawn --host`. `harbor-pty` and `harbor-git`
   do not do this yet, so resume, new session, shell tabs and git status will not work in the Flatpak.
2. **Build without network.** Flathub forbids `--share=network` at build time. Generate
   `cargo-sources.json` and a Node source list with
   [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools) and drop `build-args`.
3. **Choose a licence.** The repository has none, and `project_license` says so. Flathub needs an
   open-source licence.
4. **Add screenshots** to the metainfo file. They must be reachable by URL, so the repository or the
   images have to be public.
5. **Confirm the name and ID.** "Harbor" is a working name; the ID cannot change after publication.
6. **Narrow the permissions if possible.** `--filesystem=home` and talking to
   `org.freedesktop.Flatpak` both draw review questions. Each has a comment in the manifest saying why.
