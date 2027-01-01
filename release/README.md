# Publishing a version

Vivarium for the Mac is published as a GitHub release and installed through a Homebrew tap, [MarsGotta/homebrew-tap](https://github.com/MarsGotta/homebrew-tap). It is built on the product owner's Mac, where the certificate is, so no secret is kept on GitHub. The phone and tablet app is not published yet.

1. Raise `version` in `Cargo.toml`, run `cargo metadata --offline > /dev/null` so `Cargo.lock` follows, and write `release/notes/<version>.md`: what changes for the person who writes. Merge it like any change.
2. On `main`, with nothing left to commit, run `VIVARIUM_NOTARY_PROFILE=<name> sh release/build.sh`. A debug build in that copy rewrites `src-tauri/gen/schemas/`: put it back first with `git checkout -- src-tauri/gen`. The keychain has to be open, so somebody has to have signed in on that Mac. It runs the release gate, builds, signs, has Apple notarize the app, and leaves the zip in `release/out/`.
3. Close the Vivarium that is installed: one copy runs at a time, and a second one ends and brings the first to the front. Then open the new app on a copy of an author space, never on a real one, and use it.
4. Run `sh release/publish.sh <clone of the tap>`. It makes the release and points the cask at it. A published version is never replaced; when the script stops between the two, running it again goes on with the cask.
5. Install it as anyone would: `brew install --cask marsgotta/tap/vivarium`, or `brew upgrade --cask vivarium`.

The first time, on that Mac: a "Developer ID Application" certificate in the keychain, and `xcrun notarytool store-credentials <name>`, which asks for the Apple account's app-specific password and keeps it in the keychain. The scripts never see it.

The Mac app and the phone app have to speak the same version of the sync protocol (`PROTOCOL` in `crates/engine/src/phone/link/wire.rs`): when it goes up, the notes say so.
