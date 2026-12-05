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
- Linux has no package in the rebuild.

The rebuild also does not carry its own Python, which 0.3.x did.

Decide how to move those learners before publishing.

## Not covered

- The installer and the Mac app have no paid code signature, so Windows and
  macOS warn on first start.
- The updater installs on Windows. On macOS it opens the disk image. On Linux
  it opens the download page.
