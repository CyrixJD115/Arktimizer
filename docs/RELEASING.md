# Releasing Arktimizer

A release is one command and one push. GitHub Actions builds both platforms, publishes the GitHub release and then uploads to Nexus Mods
(decision D-017).

```sh
tools/release.py prepare 0.3.0 --commit     # bump the version, date the CHANGELOG, commit, tag v0.3.0 (nothing leaves your machine)
git push origin HEAD v0.3.0                 # this publishes: watch it under Actions > Release
```

## What happens

| Step | Where | Result |
|---|---|---|
| 1. Check | `check` job | Tag `v0.3.0` must equal `app/Cargo.toml`'s version and `CHANGELOG.md` must have a `## [0.3.0]` section, or nothing runs. |
| 2. Build | `linux` (Ubuntu 22.04), `windows` | Tests, then `Arktimizer-0.3.0-x86_64.AppImage` (+ `.zsync`) and `Arktimizer-0.3.0-windows-x64-EXPERIMENTAL.exe`, plus one zip of each for Nexus with a README inside. |
| 3. GitHub | `github` | Release **Arktimizer 0.3.0**: a download table (Linux supported, Windows experimental), the CHANGELOG section, the files and `SHA256SUMS.txt`. |
| 4. Nexus Mods | `nexus` | Each zip becomes a new version of its existing file; the previous version is archived. |

### Nexus Mods files

| | Linux | Windows |
|---|---|---|
| File ID | `8554920` | `8554917` |
| Category | Main files | Optional files |
| Display name | `Arktimizer 0.3.0 - Linux (AppImage)` | `Arktimizer 0.3.0 - Windows (EXPERIMENTAL)` |
| Sets the mod's version | yes | no |
| Changelog entry | yes, from the CHANGELOG (one line per section) | no (one entry per version) |
| Mod manager download | off: it is an app, not files for the game folder | off |

Mod page: https://www.nexusmods.com/asksurvivalevolved/mods/24 (Nexus files ARK: Survival Ascended, game 5832, under the domain `asksurvivalevolved`). The mod's unique ID is `25048249270296`. All IDs are at the top of `.github/workflows/release.yml`, from the mod page's Files tab >
a file > **Advanced** (the "API" block). They are not secrets.

Display names must be plain ASCII (Nexus rejected an em dash in a sibling project) and descriptions at most 255 characters.

## One-time setup

1. **Nexus API key.** Create one at https://www.nexusmods.com/settings/api-keys, then add it as the repository secret
   `NEXUSMODS_API_KEY` (Settings > Secrets and variables > Actions), or run `gh secret set NEXUSMODS_API_KEY` and paste it.
   Without it the Nexus job stops with a message and the GitHub release still goes out.
2. **Optional approval before Nexus.** The Nexus job runs in the `nexus-mods` environment, created on first use. Add yourself as a
   required reviewer (Settings > Environments > nexus-mods) to approve each Nexus upload after checking the GitHub release.
3. **Issue labels** `benchmark`, `preset` and `bug`, used by the issue forms (see CONTRIBUTING.md). Forms work without them; the
   labels just are not applied.

## Versions

- `X.Y.Z`, [Semantic Versioning](https://semver.org/) while `0.x`: a new minor for new features, a patch for fixes only.
- `X.Y.Z-beta.N` is a **pre-release**: a GitHub pre-release, no Nexus upload, so the Nexus page only ever shows tested versions.
- The version lives in one place, `[workspace.package]` in `app/Cargo.toml`. The app shows it in the sidebar, `--version` and every
  shared report.

## The CHANGELOG

Write changes as they land, under a heading that says what changed, newest at the top:

```md
## Unreleased: sharing from the app (2026-12-08)

- **Share buttons** ...
```

`tools/release.py prepare` turns every Unreleased heading above the last release into a `### ...` subsection of
`## [0.3.0] - <today>`. The GitHub release gets the whole section; Nexus gets one line per subsection plus a link to the full notes.
Preview both:

```sh
tools/release.py notes 0.3.0            # GitHub
tools/release.py notes 0.3.0 --nexus    # Nexus Mods
```

## Re-running and fixing

- **A job failed:** fix it on `main`, then Actions > Release > **Run workflow** with the tag. The GitHub release is updated in place.
  Tick "Upload to Nexus Mods" only if the Nexus step did not finish: each upload adds a version there.
- **Wrong tag:** `git push --delete origin v0.3.0 && git tag -d v0.3.0`, fix, tag again. Delete the GitHub release first if it exists.
- **A Nexus version has to go:** remove or hide it on the mod page's Manage Files; the API only adds versions.

## Building locally

```sh
app/packaging/make-appimage.sh dist                                      # Linux AppImage (downloads appimagetool once)
cargo build --release --manifest-path app/Cargo.toml --target x86_64-pc-windows-gnu   # Windows exe, needs mingw-w64
```

The AppImage holds only the binary, icon and desktop entry: Arktimizer links nothing but glibc and loads Wayland, X11, Vulkan and GL from
the system when it runs, so it starts on any distro at least as new as the build machine. On Windows the exe has no console window;
started from a terminal, it prints there.
