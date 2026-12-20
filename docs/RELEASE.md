# Release

## Before tagging

1. Merge every patch through `dev`.
2. Check that `workspace.package.version` in `Cargo.toml` is the release version.
3. Move the changelog entries into the new version section in `CHANGELOG.md`.
4. Run the full gate:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

5. Build the release binary and note its size when it changed significantly:

```bash
cargo build --release
ls -l target/release/no
```

6. Review `docs/RELEASE_NOTES.md`, which is appended to the release body.

## Tagging

Tags are signed with the SSH signing key configured for this repository.

```bash
git switch main
git pull
git tag -s v0.1.0 -m "v0.1.0"
git push origin v0.1.0
```

The signing key must be registered on GitHub as a signing key, otherwise the
tag shows as unverified.

The tag starts `release.yml`, which:

1. checks that the tag equals the `Cargo.toml` version
2. runs format, lint and test
3. builds five targets: Linux x64 and arm64 musl, macOS x64 and arm64, Windows x64
4. publishes archives and `SHA256SUMS` to a GitHub release

## Verifying a release

```bash
gh release download v0.1.0
sha256sum --check SHA256SUMS
```

Each archive also carries build provenance:

```bash
gh attestation verify no-v0.1.0-linux-x86_64.tar.gz --repo analeis/no
```

## Rolling back

Delete the release, the tag and the local tag:

```bash
gh release delete v0.1.0 --yes
git push origin :refs/tags/v0.1.0
git tag -d v0.1.0
```

Fix the problem on `dev`, merge it, then tag again.

## Notes

* The release job uses the built in `GITHUB_TOKEN`, so no extra secret is needed.
* Archives are `tar.gz` on Unix and `zip` on Windows.
* The build uses `--locked`, so `Cargo.lock` must be committed.
