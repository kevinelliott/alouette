#!/usr/bin/env python3
"""Fill in the packaging templates for one release.

    render-packaging.py VERSION SHA256SUMS [OUT_DIR]

SHA256SUMS is the release's checksum file (`sha256sum` format). The source tarball's
checksum is read from it too if present (as `alouette-vVERSION-source.tar.gz`); the AUR
source PKGBUILD needs it. Writes into OUT_DIR (default packaging/out) and fails if any
placeholder is left unfilled.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEMPLATES = ROOT / "packaging"


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    version = sys.argv[1].removeprefix("v")
    sums = {}
    for line in pathlib.Path(sys.argv[2]).read_text().splitlines():
        if not line.strip():
            continue
        digest, name = line.split(maxsplit=1)
        name = name.lstrip("*")
        m = re.fullmatch(rf"alouette-v{re.escape(version)}-(.+?)\.(tar\.gz|zip)", name)
        if m:
            sums[m.group(1)] = digest.lower()
    out = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else TEMPLATES / "out"
    missing = set()

    def fill(text: str) -> str:
        text = text.replace("@VERSION@", version)

        def sha(m: re.Match) -> str:
            key, upper = m.group(1), m.group(2)
            if key not in sums:
                missing.add(key)
                return m.group(0)
            return sums[key].upper() if upper else sums[key]

        return re.sub(r"@SHA_([A-Za-z0-9_.-]+?)(_UPPER)?@", sha, text)

    for src in sorted(TEMPLATES.rglob("*")):
        rel = src.relative_to(TEMPLATES)
        if src.is_dir() or rel.parts[0] == "out" or src.name == "README.md":
            continue
        dest = out / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(fill(src.read_text()))
        print(f"wrote {dest.relative_to(ROOT) if dest.is_relative_to(ROOT) else dest}")
    if missing:
        print(f"no checksum for: {', '.join(sorted(missing))}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
