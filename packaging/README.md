# Packaging

Templates for every channel Alouette ships through. `scripts/render-packaging.py` fills in
the version and the SHA-256 of each release archive (from the release's `SHA256SUMS`) and
writes the finished files to `packaging/out/`, ready to commit to each channel's repository.

```sh
python3 scripts/render-packaging.py 1.0.0 path/to/SHA256SUMS
```

| Channel | Template | Where the result goes |
| --- | --- | --- |
| Homebrew | `homebrew/alouette.rb` | `Formula/alouette.rb` in `kevinelliott/homebrew-tap`; then `brew install kevinelliott/tap/alouette` |
| Scoop | `scoop/alouette.json` | `bucket/alouette.json` in a Scoop bucket repository; then `scoop install alouette` |
| winget | `winget/*.yaml` | a pull request to `microsoft/winget-pkgs` under `manifests/k/KevinElliott/Alouette/<version>/` (`wingetcreate submit` does this) |
| AUR | `aur/PKGBUILD` (builds from source) and `aur/PKGBUILD-bin` | the `alouette` and `alouette-bin` AUR repositories, with `makepkg --printsrcinfo > .SRCINFO` |
| Nix | `flake.nix` at the repository root | nothing to publish: `nix run github:kevinelliott/alouette` |
| crates.io | the workspace itself | `scripts/publish-crates.sh` publishes every crate in dependency order; then `cargo install alouette` |
| Container | `Dockerfile` | `ghcr.io/kevinelliott/alouette`, pushed by the release workflow |

The release workflow (`.github/workflows/release.yml`) builds the archives, writes
`SHA256SUMS`, renders these templates and attaches them to the GitHub release, so each
channel only needs the rendered file copied over.
