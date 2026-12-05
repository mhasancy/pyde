# Releasing

1. Set the version in `Cargo.toml`, run the checks and commit.
2. Push a tag `vX.Y.Z`. The Package workflow builds the files, signs them
   with the `TAURI_SIGNING_PRIVATE_KEY` secret, writes `latest.json` and
   creates a draft release.
3. Try the draft's files, then publish it by hand.

## Before the first release of the rebuild

PyDE 0.3.x (the Tauri app) reads the same `latest.json`. Publishing a rebuild
release as the latest one offers it to those installs, and this has not been
tried:

- Windows would run the new installer next to the old install, not over it.
- macOS 0.3.x expects `.app.tar.gz`, not a disk image.
- The rebuild provides an amd64 Debian package under the separate manifest key
  `linux-x86_64-deb`. This keeps older Linux clients from treating it as their Tauri update bundle.

The rebuild also does not carry its own Python, which 0.3.x did.

Decide how to move those learners before publishing. The packaging workflow checks the Windows
install, launch and uninstall on a fresh runner. It also extracts the Debian package and validates
its desktop entry. To build the Debian package locally on Debian or Ubuntu, use
`cargo build --release -p pyde-app` followed by `sh packaging/linux/make_deb.sh 0.4.0`.

## Not covered

- The installer and the Mac app have no paid code signature, so Windows and
  macOS warn on first start.
- The updater installs on Windows. On macOS it opens the disk image. On Linux
  it opens the download page.
