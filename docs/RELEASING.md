# Releasing PyDE

## Versions

The first release is **v0.1.0**. Keep these values equal before each release:

- `package.json` → `version` (the source used by `src-tauri/tauri.conf.json`).
- `src-tauri/Cargo.toml` → package version, plus the `pyde` package in `Cargo.lock`.
- Git tag `v<version>`, changelog entry and `docs/releases/v<version>.md`.

Update versions on a branch. Use `cargo check --manifest-path src-tauri/Cargo.toml` to refresh the
lockfile after changing the Rust package version. Keep pnpm's lockfile when dependencies change.
About reads the built app version; do not add another version constant to the UI.

## Prepare

1. Add the work to `docs/TASKS.md`. Update the README, changelog, release notes and any affected
   architecture/help text. Refresh screenshots when the visible app changes.
2. Run the full checks in `AGENTS.md`: `pnpm check`, `pnpm test`, `pnpm build`, the Python suite,
   Rust formatting, Clippy and Rust tests. Run the app and check Run, input, Stop, errors and themes.
3. Open a pull request and wait for every CI job to pass. Merge the reviewed preparation before
   tagging its main revision. Never commit directly to main.

## Build installers

Push an annotated tag from the tested revision, for example:

```sh
git tag -a v0.1.0 <tested-main-commit> -m "Release v0.1.0"
git push origin v0.1.0
```

The [Release workflow](../.github/workflows/release.yml) can also be run manually against the same
tag to retry a failed build. It verifies the package/Rust/tag versions, reads the matching release
notes, fetches standalone CPython 3.13 with `uv`, and builds the four targets:

| Target              | Hosted build                  | Assets                      |
| ------------------- | ----------------------------- | --------------------------- |
| Windows x64         | Windows                       | NSIS `.exe`, MSI `.msi`     |
| macOS Apple silicon | macOS, `aarch64-apple-darwin` | `.dmg`, app archive         |
| macOS Intel         | macOS, `x86_64-apple-darwin`  | `.dmg`, app archive         |
| Linux x64           | Ubuntu 22.04                  | `.AppImage`, `.deb`, `.rpm` |

Python is stored temporarily at ignored `src-tauri/python-runtime/` and included through
`src-tauri/tauri.bundle-python.conf.json`. Ordinary `pnpm app:build` builds without that runtime.
For a local bundled Windows build, fetch the runtime first:

```sh
uv python install cpython-3.13-windows-x86_64-none --install-dir src-tauri/python-download --no-bin
```

Move the downloaded `cpython-3.13.*` directory to `src-tauri/python-runtime/`, then run:

```sh
pnpm app:build --config src-tauri/tauri.bundle-python.conf.json --bundles nsis
```

Use a temporary directory for downloads, or remove the untracked download directory after moving the
runtime. Do not commit either runtime files or installers. Output goes to `src-tauri/target/release/bundle/`.

## Check and publish

The workflow leaves a **draft** release. After all four builds succeed, its checksum job downloads
the assets and adds `SHA256SUMS.txt`. Confirm the expected installers and bundled Python exist and
that downloads match those checksums. Exercise installed builds on each available platform; record
unavailable device checks explicitly in the release notes.

Both automatic and manual runs require a matching version tag. Build preflight refuses an existing
published release, and the checksum upload checks that it is still a draft. Downloads use a separate
temporary folder so source artwork cannot enter the checksum list. Keep the release as a draft until
the workflow finishes; do not publish while a build or retry is still running.

Publish only after the assets and notes are checked:

```sh
gh release edit v0.1.0 --draft=false --latest
```

For a failed build, keep the release as a draft, fix the cause on a branch, pass CI and build again.
Never move a published tag. If a published installer has a serious problem, return its release to
draft with `gh release edit v0.1.0 --draft=true`, keep the tag for diagnosis, and prepare a new patch
version. Existing downloads cannot be recalled. No auto-update service is configured.

Installers are unsigned and Mac apps are not notarized. Signing, native Mac/Linux desktop behavior,
screen-reader checks and student-hardware testing remain tracked in `TASKS.md`.

## v0.1.0 release record

[PyDE v0.1.0](https://github.com/mhasancy/pyde/releases/tag/v0.1.0) was published on October 20, 2026.
Its tag points to `bc8d52fa5b6abb9ac404fcae7e9e4df88345d695`, after all ten checks passed on
[PR #11](https://github.com/mhasancy/pyde/pull/11). The
[first Release run](https://github.com/mhasancy/pyde/actions/runs/39334308303) passed all four builds
and the checksum job. Nine packages/app archives and `SHA256SUMS.txt` are available.

Every downloaded asset matched its checksum. Bundled Python architectures were checked in both
Mac app archives and the Linux Debian package; the Windows MSI database includes Python, SSL and
the Python license. See [verification](REVIEW_VERIFICATION.md) for details and remaining device limits.
