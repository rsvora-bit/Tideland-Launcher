# Signed launcher updates

Tauri 2 updater artifacts use the minisign key configured in `src-tauri/tauri.conf.json`. The public key is committed. The private key and its password must stay in the GitHub `launcher-release` environment and in the owner's encrypted offline backup. They must never be copied into source control, PR checks, or build logs.

## GitHub environment

The `launcher-release` environment requires review by the repository owner before a job can access its secrets. Restrict its deployment refs to `v*` tags. It contains `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Only the signed draft-release workflow uses this environment. Manual development package workflows disable updater artifact creation and receive no signing secrets. PR checks do not receive either secret.

The key pair is backed up outside the repository at `%USERPROFILE%\.tauri\Tideland-Launcher\`. The private key is passphrase protected and the passphrase backup is encrypted with Windows DPAPI for the current Windows user. Keep an additional encrypted/offline backup before rotating or replacing the key. Losing the private key prevents signing updates accepted by installations that trust the committed public key.

## Creating a signed draft

Create and push a stable `vX.Y.Z` tag only after the matching package, Cargo, and Tauri versions are committed. Manually run **Signed launcher release draft** with that tag selected as the workflow ref and provide release notes. The workflow builds signed Windows and universal macOS updater bundles, checks the macOS binary contains arm64 and x86_64, verifies bundle signatures against the committed public key, and creates a draft only if no release with that tag exists. It refuses to modify an existing or published release. Review all installer assets and `latest.json`, then publish the draft manually on GitHub.

The static manifest serves `windows-x86_64`, `darwin-aarch64`, and `darwin-x86_64`. The Windows updater currently points to the signed NSIS installer. MSI installers remain available as manual downloads. Windows users with an MSI installation should use the matching MSI from the release page to avoid installing a second copy.

The published v0.5.2 predates this updater and must be upgraded manually. Development builds created with the no-updater configuration also require manual installation of an updater-capable release. macOS updater replacement requires the app to be installed in a writable location such as `/Applications`; launching from the mounted DMG or a translocated location can prevent replacement. If replacement fails, move the app to Applications and retry, or use the signed DMG manually.

## Local checks

Run `npm run build`, the Node tests, and `cargo test --locked --manifest-path src-tauri/Cargo.toml`. Platform packaging is done by the manual Windows and macOS workflows. The signed release workflow is intentionally manual and never publishes a release.
