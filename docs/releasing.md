# Releasing

1. Set `version` in `source/wasm/Cargo.toml`.
2. Push a matching tag:
   ```sh
   git tag v0.1.0 && git push origin v0.1.0
   ```

`.github/workflows/release.yml` runs CI, builds the extension with nix, and creates a GitHub release with `hoom-chrome-<version>.zip`, `hoom-firefox-<version>.zip` and `SHA256SUMS` (with build provenance attestations). It needs no secrets or setup.

Store listings aren't automated: upload the zips from the release to the Chrome Web Store and addons.mozilla.org (which signs the Firefox zip into an `.xpi`).
