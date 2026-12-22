#!/usr/bin/env python3
"""Build the Alouette website and its Gemini and Gopher mirrors from one source.

    build-site.py [OUT_DIR]        (default: site/out)

Reads the in-app manual (crates/alouette-ui/src/help/manual.md) and site/home.md, and
writes:

    OUT_DIR/www/      index.html, manual.html, style.css   (GitHub Pages)
    OUT_DIR/gemini/   index.gmi, manual.gmi                (any Gemini server)
    OUT_DIR/gopher/   gophermap, manual.txt, home.txt      (any Gopher server)

The sources use a small Markdown subset: `#`/`##` headings, paragraphs, `- ` lists,
fenced code blocks and [text](url) links. Only the standard library is used.
"""

import html
import pathlib
import re
import sys
import textwrap
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MANUAL = ROOT / "crates/alouette-ui/src/help/manual.md"
HOME = ROOT / "site/home.md"
STYLE = ROOT / "site/style.css"
REPO = "https://github.com/kevinelliott/alouette"
LINK = re.compile(r"\[([^\]]+)\]\(([^)]+)\)")


def version() -> str:
    return tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]


def blocks(text: str):
    """Yield (kind, payload): h1, h2, p, ul (list of items), pre."""
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            j = i + 1
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            yield "pre", "\n".join(lines[i + 1 : j])
            i = j + 1
        elif line.startswith("## "):
            yield "h2", line[3:].strip()
            i += 1
        elif line.startswith("# "):
            yield "h1", line[2:].strip()
            i += 1
        elif line.startswith("- "):
            items = []
            while i < len(lines) and lines[i].startswith("- "):
                items.append(lines[i][2:].strip())
                i += 1
            yield "ul", items
        else:
            para = []
            while i < len(lines) and lines[i].strip() and not lines[i].startswith(("#", "- ", "```")):
                para.append(lines[i].strip())
                i += 1
            yield "p", " ".join(para)


def slug(s: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def inline_html(s: str) -> str:
    out, last = [], 0
    for m in LINK.finditer(s):
        out.append(html.escape(s[last : m.start()]))
        out.append(f'<a href="{html.escape(m.group(2))}">{html.escape(m.group(1))}</a>')
        last = m.end()
    out.append(html.escape(s[last:]))
    # `code`
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", "".join(out))


def plain(s: str) -> str:
    return LINK.sub(r"\1", s).replace("`", "")


def links(s: str):
    return [(m.group(1), m.group(2)) for m in LINK.finditer(s)]


# ---------- HTML ----------

def page_html(title: str, body: list[str], toc: list[tuple[str, str]], current: str) -> str:
    nav = "".join(
        f'<a href="{href}"{" aria-current=page" if href == current else ""}>{name}</a>'
        for name, href in [("Home", "index.html"), ("Manual", "manual.html"), ("Source", REPO)]
    )
    toc_html = ""
    if toc:
        items = "".join(f'<li><a href="#{a}">{html.escape(t)}</a></li>' for t, a in toc)
        toc_html = f'<nav class="toc" aria-label="Contents"><h2>Contents</h2><ol>{items}</ol></nav>'
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(title)}</title>
<meta name="description" content="Alouette: a modern internet suite for the terminal, in the spirit of Minuet.">
<link rel="stylesheet" href="style.css">
</head>
<body>
<header class="bar"><span class="logo">Alouette</span><nav>{nav}</nav></header>
<div class="desk">
{toc_html}
<main class="window">
<div class="title">{html.escape(title)}</div>
<div class="content">
{"".join(body)}
</div>
</main>
</div>
<footer>Alouette {version()} · MIT licence · this site as
<a href="gemini/index.gmi">Gemini</a> and <a href="gopher/gophermap">Gopher</a> files, ready to serve</footer>
</body>
</html>
"""


def to_html(text: str) -> tuple[list[str], list[tuple[str, str]]]:
    body, toc = [], []
    for kind, v in blocks(text):
        if kind == "h1":
            continue  # the window title shows it
        if kind == "h2":
            a = slug(v)
            toc.append((v, a))
            body.append(f'<h2 id="{a}">{inline_html(v)}</h2>\n')
        elif kind == "p":
            body.append(f"<p>{inline_html(v)}</p>\n")
        elif kind == "ul":
            body.append("<ul>" + "".join(f"<li>{inline_html(x)}</li>" for x in v) + "</ul>\n")
        elif kind == "pre":
            body.append(f"<pre><code>{html.escape(v)}</code></pre>\n")
    return body, toc


# ---------- Gemini ----------

def to_gemini(text: str, extra_links=()) -> str:
    out = []
    for kind, v in blocks(text):
        if kind == "h1":
            out.append(f"# {v}")
        elif kind == "h2":
            out += [f"## {v}"]
        elif kind == "p":
            out.append(plain(v))
            out += [f"=> {u} {t}" for t, u in links(v)]
            out.append("")
        elif kind == "ul":
            out += [f"* {plain(x)}" for x in v]
            out += [f"=> {u} {t}" for x in v for t, u in links(x)]
            out.append("")
        elif kind == "pre":
            out += ["```", v, "```"]
    out.append("")
    out += [f"=> {u} {t}" for t, u in extra_links]
    return "\n".join(out) + "\n"


# ---------- Gopher ----------

def to_text(text: str, width: int = 70) -> str:
    out = []
    for kind, v in blocks(text):
        if kind == "h1":
            out += [v.upper(), "=" * len(v), ""]
        elif kind == "h2":
            out += ["", v, "-" * len(v), ""]
        elif kind == "p":
            out += textwrap.wrap(plain(v), width) + [""]
            out += [f"  <{u}>" for _, u in links(v)]
        elif kind == "ul":
            for x in v:
                out += textwrap.wrap(plain(x), width, initial_indent="  * ", subsequent_indent="    ")
            out.append("")
        elif kind == "pre":
            out += ["    " + l for l in v.splitlines()] + [""]
    return "\n".join(out).rstrip() + "\n"


def gophermap(home: str) -> str:
    """A menu: the home page's text as info lines, then links."""
    rows = []
    for line in to_text(home, 67).splitlines():
        rows.append(f"i{line}\tfake\t(NULL)\t0")
    rows += [
        "i\tfake\t(NULL)\t0",
        "0Read the manual\tmanual.txt",
        "0This page as plain text\thome.txt",
        f"hSource code on GitHub\tURL:{REPO}",
    ]
    return "\n".join(rows) + "\n.\n"


def main() -> int:
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "site/out"
    home = HOME.read_text().replace("@VERSION@", version())
    manual = MANUAL.read_text()
    www, gem, gopher = out / "www", out / "gemini", out / "gopher"
    for d in (www, gem, gopher):
        d.mkdir(parents=True, exist_ok=True)

    body, _ = to_html(home)
    (www / "index.html").write_text(page_html("Alouette", body, [], "index.html"))
    body, toc = to_html(manual)
    (www / "manual.html").write_text(page_html("Alouette manual", body, toc, "manual.html"))
    (www / "style.css").write_text(STYLE.read_text())

    (gem / "index.gmi").write_text(to_gemini(home, [("manual.gmi", "Read the manual"), (REPO, "Source code")]))
    (gem / "manual.gmi").write_text(to_gemini(manual, [("index.gmi", "Back to the start")]))

    (gopher / "gophermap").write_text(gophermap(home))
    (gopher / "home.txt").write_text(to_text(home))
    (gopher / "manual.txt").write_text(to_text(manual))
    # The website carries copies of both mirrors, so they can be fetched and served anywhere.
    for d in (gem, gopher):
        (www / d.name).mkdir(exist_ok=True)
        for f in d.iterdir():
            (www / d.name / f.name).write_bytes(f.read_bytes())

    for f in sorted(out.rglob("*")):
        if f.is_file():
            print(f"wrote {f.relative_to(out)} ({f.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
