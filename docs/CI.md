# CI/CD

Two workflows in `.github/workflows/`:

- **CI** (`ci.yml`): on every push and pull request. Format, clippy, tests,
  frontend type check and translation check, the server and CLI binaries, the
  Docker image, and an unsigned Windows installer as an artifact.
- **Release** (`release.yml`): on a tag `vX.Y.Z` (or a release created on
  GitHub, which pushes one). Builds the Windows installer, the portable
  launcher and the Windows CLI, the Linux server and CLI, and attaches all of
  it, with `SHA256SUMS.txt`, to the GitHub release. It works with nothing
  configured and has no server address baked in; the signing secrets below are
  optional and only turn on the in-app updater.

## Runners

Every job runs on **your own Linux runner** by default (labels `self-hosted`
and `linux`; GitHub adds them itself when you register a runner). **No Windows
machine is needed**: the Windows installer is cross-compiled on Linux
(`cargo-xwin` targets MSVC, NSIS builds the installer), by the composite action
`.github/actions/windows-build`.

To use other runners, set the repository variable
`RUNNER_LINUX` (Settings → Secrets and variables → Actions → Variables) to a
JSON list of labels, e.g. `["ubuntu-latest"]` for GitHub's hosted runner.
Nothing in the workflow files needs to change.

Set up a runner with the instructions of Settings → Actions → Runners → *New
self-hosted runner*. It needs, once:

- Rust (`rustup`), Node.js 22, Docker (for the image check), `git`, `curl`.
- `apt` access (root or `sudo`): the first run installs `nsis lld llvm clang`
  and Tauri's libraries (`libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev
  libayatana-appindicator3-dev`), then `cargo install cargo-xwin`. Install them
  yourself to skip it.
- Internet access: the Windows SDK and CRT are downloaded on the first build
  (cached afterwards).

The cross-built installer is not Authenticode-signed (Windows SmartScreen may
warn); updates are still verified by the launcher with the minisign key below.

## Secrets for a release (optional)

Without them the release still publishes everything, but the installer is not
signed and launchers do not update themselves: download the new installer
from the release instead. With them, the installer is signed, `latest.json` is
published and standalone launchers update from this repository's releases.

Repository secrets (Settings → Secrets and variables → Actions → Secrets):

| Secret | What |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | content of the private key made by `npx tauri signer generate -w oedvi.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | its password (empty if none) |
| `OEDVI_UPDATER_PUBKEY` | content of `oedvi.key.pub` |
| `OEDVI_SERVER_URL`, `OEDVI_ADMIN_TOKEN` | optional: also upload the installer to your OedVI server |

The private key never goes into git. Keep a backup: without it, installed
launchers cannot receive updates signed by a new key.

## How updates reach the launchers

- A **standalone** launcher reads
  `https://github.com/<owner>/<repo>/releases/latest/download/latest.json`
  (compiled in by the release workflow as `OEDVI_UPDATE_URL`). A build made
  elsewhere without that variable has no update source.
- A launcher **connected to a server** asks the server
  (`/api/launcher/latest.json`), which serves what you upload to its
  `launcher/` folder.

In both cases the installer is only run if its signature matches the public
key compiled into the launcher.

## Cutting a release

1. Bump `version` in `Cargo.toml` (workspace),
   `launcher/src-tauri/tauri.conf.json` and `launcher/package.json` (and
   `package-lock.json`).
2. Commit, then `git tag vX.Y.Z && git push --tags` (or create the release on
   GitHub with a new tag). The workflow stops with a clear error if the tag
   and `tauri.conf.json` disagree.
3. The release appears in the Releases page when the workflow ends, with
   `OedVI_X.Y.Z_x64-setup.exe`, `OedVI-portable-x64.exe`,
   `oedvi-windows-x64.zip`, `oedvi-linux-x64.tar.gz` and `SHA256SUMS.txt`.
