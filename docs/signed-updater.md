# Signed launcher updates

Tauri 2 updater artifacts use the minisign key configured in `src-tauri/tauri.conf.json`. The public key is committed. The private key and its password must stay in the GitHub `launcher-release` environment and in the owner's encrypted offline backup. They must never be copied into source control, PR checks, or build logs.

## GitHub environment

The `launcher-release` environment requires review by the repository owner before a job can access its secrets. Restrict its deployment refs to `v*` tags. It contains `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and the Authenticode settings of [windows-signing.md](windows-signing.md) once there is a certificate. Only the signed draft-release workflow uses this environment. Manual development package workflows disable updater artifact creation and receive no signing secrets. PR checks do not receive either secret.

The key pair is backed up outside the repository at `%USERPROFILE%\.tauri\Tideland-Launcher\`. The private key is passphrase protected and the passphrase backup is encrypted with Windows DPAPI for the current Windows user. Keep an additional encrypted/offline backup before rotating or replacing the key. Losing the private key prevents signing updates accepted by installations that trust the committed public key.

## Creating a signed draft

Create and push a stable `vX.Y.Z` tag only after the matching package, Cargo, and Tauri versions are committed. Manually run **Signed launcher release draft** with that tag selected as the workflow ref and provide release notes. The workflow builds signed Windows and universal macOS updater bundles, checks the macOS binary contains arm64 and x86_64, verifies bundle signatures against the committed public key, and creates a draft only if no release with that tag exists. It refuses to modify an existing or published release. Before the draft is created the workflow stops if the EXE, DMG, MSI, updater bundle, `latest.json` or any `.sha256` file is missing, empty or does not match. Review all installer assets and `latest.json`, then publish the draft on GitHub or with:

```bash
gh release edit vX.Y.Z -R rsvora-bit/Tideland-Launcher --draft=false --latest
```

Installed launchers read `releases/latest/download/latest.json`, so they offer the update only after the release is published as the latest one.

Keep every asset of the latest release. Without `latest.json`, the `.sig` files or `Tideland.Launcher.app.tar.gz` installed launchers find no update, and without the `.sha256` files the checksum command cannot answer. This happened to v0.6.2.

The static manifest serves `windows-x86_64`, `darwin-aarch64`, and `darwin-x86_64`. The Windows updater currently points to the signed NSIS installer. MSI installers remain available as manual downloads. Windows users with an MSI installation should use the matching MSI from the release page to avoid installing a second copy.

The published v0.5.2 predates this updater and must be upgraded manually. Development builds created with the no-updater configuration also require manual installation of an updater-capable release. macOS updater replacement requires the app to be installed in a writable location such as `/Applications`; launching from the mounted DMG or a translocated location can prevent replacement. If replacement fails, move the app to Applications and retry, or use the signed DMG manually.

## Unsigned by the systems

The minisign signature protects updates inside the launcher. Windows Authenticode signing is prepared but has no certificate yet; until it does, the release workflow marks the Windows build as unsigned and creates no draft. See [windows-signing.md](windows-signing.md). The minisign signature is not a Windows Authenticode certificate or an Apple notarization. SmartScreen and Gatekeeper therefore warn at the first start, and an antivirus such as Avast may hold back the new file. Do not tell users to turn protection off. They compare the SHA-256 checksum (button **Ověřit SHA-256** or the commands in the README) and can report a false positive to the antivirus vendor.

## Local checks

Run `npm run build`, the Node tests, and `cargo test --locked --manifest-path src-tauri/Cargo.toml`. Platform packaging is done by the manual Windows and macOS workflows. The signed release workflow is intentionally manual and never publishes a release.
