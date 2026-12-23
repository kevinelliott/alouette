#!/usr/bin/env bash
# Publish every workspace crate to crates.io in dependency order, so that
# `cargo install alouette` works. Crates that would otherwise take generic names
# (mod-*, proto-*) are published with an alouette- prefix; the code still calls them
# by their short names. Needs `cargo login` first. Crates already published at
# this version are skipped, so the script can be re-run after a failure.
#
#   scripts/publish-crates.sh            # dry run: package and build every crate together
#   scripts/publish-crates.sh --execute  # really publish
set -euo pipefail
cd "$(dirname "$0")/.."

execute=false
[[ "${1:-}" == "--execute" ]] && execute=true

# Workspace crates, dependencies first (a topological sort of `cargo metadata`).
order=$(cargo metadata --format-version 1 --no-deps | python3 -c '
import json, sys
m = json.load(sys.stdin)
pkgs = {p["name"]: p for p in m["packages"]}
deps = {n: {d["name"] for d in p["dependencies"] if d["name"] in pkgs and d["kind"] != "dev"} for n, p in pkgs.items()}
done, out = set(), []
def visit(n):
    if n in done: return
    done.add(n)
    for d in sorted(deps[n]): visit(d)
    out.append(n)
for n in sorted(pkgs): visit(n)
print("\n".join(out))
')
version=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')

if ! $execute; then
  # Packages and builds every crate together, resolving workspace crates locally, so it
  # works before any of them is on crates.io. Checking crates one at a time would fail
  # at the first crate that depends on an unpublished one.
  cargo publish --workspace --dry-run --locked
  exit 0
fi

for crate in $order; do
  if curl -sf -A "alouette-publish-script" "https://crates.io/api/v1/crates/$crate/$version" > /dev/null; then
    echo "skip   $crate $version (already on crates.io)"
    continue
  fi
  echo "publish $crate $version"
  # crates.io rate-limits brand-new crate names; on a 429, wait and try again.
  until out=$(cargo publish -p "$crate" --locked 2>&1); do
    echo "$out" | tail -3
    if grep -qiE "429|too many requests|rate limit" <<<"$out"; then
      echo "rate limited; waiting 10 minutes"
      sleep 600
    else
      exit 1
    fi
  done
  # Give the index a moment so the next crate can find this one.
  sleep 20
done
