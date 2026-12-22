# Releasing

Everything up to the tag is automated or scripted. Pushing a tag and publishing to package
managers can't be undone, so each step below is done by hand, in order.

## Before the tag

1. `main` has the release merged and CI is green on it (clippy, deny, fmt, MSRV, tests on
   macOS, Linux and Windows, the container image, and the performance budgets).
2. The version in `Cargo.toml` (`[workspace.package]` and the workspace dependencies) and
   the top of `CHANGELOG.md` match the tag.
3. `scripts/publish-crates.sh` (a dry run) packages every crate.

## Tag

```sh
git tag -a v1.0.0 -m "Alouette 1.0.0"
git push origin v1.0.0
```

The Release workflow then:

- builds archives for Linux (x86_64, aarch64), macOS (Apple silicon, Intel) and Windows;
- writes `SHA256SUMS` and a source tarball;
- renders the Homebrew, Scoop, winget and AUR files into `alouette-v1.0.0-packaging.tar.gz`;
- pushes `ghcr.io/kevinelliott/alouette:1.0.0` and `:1.0` for amd64 and arm64.

## Package managers

Unpack `alouette-v1.0.0-packaging.tar.gz` from the release, then:

| Channel | Step |
| --- | --- |
| Homebrew | Create `kevinelliott/homebrew-tap` once. Copy `packaging/homebrew/alouette.rb` to `Formula/alouette.rb` there and push. Check with `brew install kevinelliott/tap/alouette && brew test alouette`. |
| Scoop | Create a bucket repository once (for example `kevinelliott/scoop-bucket`). Copy `packaging/scoop/alouette.json` to `bucket/alouette.json` and push. Later versions update themselves through `checkver` and `autoupdate`. |
| winget | `wingetcreate submit packaging/winget/` opens the pull request to `microsoft/winget-pkgs`. |
| AUR | For each of `alouette` (`PKGBUILD`) and `alouette-bin` (`PKGBUILD-bin`, renamed to `PKGBUILD`): clone `ssh://aur@aur.archlinux.org/<name>.git`, copy the file in, run `makepkg --printsrcinfo > .SRCINFO`, test with `makepkg -si`, commit and push. |
| crates.io | `cargo login`, then `scripts/publish-crates.sh --execute`. It publishes the 42 crates in dependency order and waits out crates.io's limit on new crate names, so it can take a few hours the first time. |
| Nix | Nothing to publish: `nix run github:kevinelliott/alouette/v1.0.0`. |
| Website | Turn on GitHub Pages (Settings > Pages > Source: GitHub Actions). The Site workflow publishes on every push to `main`. The Gemini and Gopher mirrors are in `site/out/gemini` and `site/out/gopher` after `python3 scripts/build-site.py`, ready for any Gemini or Gopher server. |

## After

- Check each channel installs the new version and that `alouette --version` matches.
- Bump the version on `main` to the next development version when work starts on it.
