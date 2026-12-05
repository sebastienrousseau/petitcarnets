#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Assemble and check petitcarnets.com.

`assemble` writes the content ssg builds into target/site/content:
site/content with @VERSION@ set from Cargo.toml, plus the manual, one page per file of docs/,
with front matter added and links rewritten. docs/ stays the one
source of the manual; nothing generated is committed.

`publish` runs after ssg: it copies site/assets into the built site
and writes llms.txt in the llmstxt.org shape (a title, a summary, then
sections of links), which ssg's own does not follow. It also takes ssg's
stylesheets and search script off the first paint's critical path.

`check` reads the built site in target/site/public and fails when a
page lacks the author link, when ssg's accessibility report has an
issue, when an internal link points at nothing, or when a script holds
back the first paint.

Standard library only.
"""

import base64
import hashlib
import html.parser
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
OUT = ROOT / "target" / "site"
CONTENT = OUT / "content"
PUBLIC = OUT / "public"
REPO = "https://github.com/sebastienrousseau/petitcarnets/blob/main/"
AUTHOR = '<a href="https://sebastienrousseau.com/" rel="author">Sebastien Rousseau</a>'

# The manual's pages, in reading order: (docs path, section).
MANUAL = [
    ("go-to-rust.md", "Guides"),
    ("migrating-from-bubbletea-rs.md", "Guides"),
    ("examples.md", "Guides"),
    ("ARCHITECTURE.md", "Design"),
    ("adr/README.md", "Design"),
    ("adr/0001-zero-dependencies.md", "Design"),
    ("adr/0002-process-wide-width-method.md", "Design"),
    ("adr/0003-bubble-tea-v2-names.md", "Design"),
    ("adr/0004-coverage-guided-fuzzing.md", "Design"),
    ("adr/0005-lighthouse-ci-for-the-site.md", "Design"),
    ("BENCHMARKS.md", "Evidence"),
    ("COMPARISON.md", "Evidence"),
    ("issues.md", "Evidence"),
    ("POLICIES.md", "Project"),
    ("packaging.md", "Project"),
]

LINK = re.compile(r"(\]\(|^\[[^\]]+\]:\s*)([^)\s]+)", re.MULTILINE)


def url_of(doc):
    """The site path of a docs/ file: adr/README.md is /manual/adr/."""
    stem = doc[: -len(".md")].lower()
    if stem.endswith("/readme"):
        stem = stem[: -len("/readme")]
    return "/manual/" + stem + "/"


def rewrite(target, doc):
    """A link in docs/<doc>, as the site serves it."""
    if re.match(r"^[a-z]+:|^#|^/", target):
        return target
    path, _, anchor = target.partition("#")
    resolved = (DOCS / doc).parent.joinpath(path).resolve()
    rel = resolved.relative_to(ROOT).as_posix()
    if rel.startswith("docs/") and rel.endswith(".md"):
        new = url_of(rel[len("docs/"):])
    else:
        new = REPO + rel
    return new + ("#" + anchor if anchor else "")


def front_matter(text):
    """Title from the first heading, description from the first paragraph."""
    title = re.search(r"^# (.+)$", text, re.MULTILINE).group(1)
    body = text[text.index(title) + len(title):]
    para = next(p for p in re.split(r"\n\s*\n", body) if p.strip() and p.strip()[0].isalpha())
    plain = re.sub(r"[`*_]|\[([^\]]*)\]\([^)]*\)", r"\1", " ".join(para.split()))
    plain = plain.replace('"', "'")
    return title.replace("`", ""), plain[:157] + ("..." if len(plain) > 157 else "")


def page(doc):
    """The manual page for docs/<doc>, front matter and all."""
    text = (DOCS / doc).read_text(encoding="utf-8")
    text = LINK.sub(lambda m: m.group(1) + rewrite(m.group(2), doc), text)
    title, description = front_matter(text)
    head = (
        "---\n"
        f'title: "{title}: petitcarnets manual"\n'
        f'headline: "{title}"\n'
        f'description: "{description}"\n'
        'layout: "page"\nlanguage: "en-GB"\nauthor: "Sebastien Rousseau"\n'
        'og_type: "article"\n'
        "---\n\n"
    )
    return title, head + text


def manual_index(titles):
    """The manual's contents page, one list per section."""
    lines = [
        "---",
        'title: "The petitcarnets manual"',
        'headline: "The petitcarnets manual"',
        'og_type: "article"',
        'description: "Guides, design, evidence and policies for petitcarnets, '
        'rendered from the repository\'s docs."',
        'layout: "page"', 'language: "en-GB"', 'author: "Sebastien Rousseau"',
        "---", "", "# The petitcarnets manual", "",
        "Every page here is a file of the repository's `docs/`, rendered as it is.",
    ]
    section = None
    for doc, sec in MANUAL:
        if sec != section:
            lines += ["", f"## {sec}", ""]
            section = sec
        lines.append(f"- [{titles[doc]}]({url_of(doc)})")
    return "\n".join(lines) + "\n"


def version():
    """The crate's version, from Cargo.toml: the one place it is written."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version = "([^"]+)"$', text, re.MULTILINE).group(1)


def assemble():
    if OUT.exists():
        shutil.rmtree(OUT)
    shutil.copytree(ROOT / "site" / "content", CONTENT)
    home = CONTENT / "index.md"
    home.write_text(home.read_text(encoding="utf-8").replace("@VERSION@", version()), encoding="utf-8")
    listed = {doc for doc, _ in MANUAL}
    missing = sorted(p.relative_to(DOCS).as_posix() for p in DOCS.rglob("*.md"))
    missing = [d for d in missing if d not in listed]
    if missing:
        sys.exit("site: docs not in the manual: " + ", ".join(missing))
    titles = {}
    for doc, _ in MANUAL:
        titles[doc], text = page(doc)
        dest = CONTENT / url_of(doc).strip("/")
        dest = dest.parent / (dest.name + ".md") if doc != "adr/README.md" else dest / "index.md"
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(text, encoding="utf-8")
    (CONTENT / "manual" / "index.md").write_text(manual_index(titles), encoding="utf-8")
    print(f"site: assembled {len(MANUAL)} manual pages")


SITE = "https://petitcarnets.com"

LLMS_HEAD = """# petitcarnets

> Bubble Tea v2 for Rust: terminal user interfaces in the Elm
> architecture (model, update, view), with no dependencies.

petitcarnets follows Bubble Tea v2.2.0 and Bubbles v2.2.2: the same names
(Program, Model, Msg, Cmd, View), key strings and behaviour. It has
thirteen Bubbles components behind the `bubbles` feature, needs Rust
1.85 or later, runs on Linux, macOS and FreeBSD (no Windows yet), and is
MIT OR Apache-2.0. Install: `cargo add petitcarnets`.
"""

LLMS_TAIL = """
## API

- [API reference](https://docs.rs/petitcarnets): every public item, with examples, on docs.rs

## Optional

- [Source](https://github.com/sebastienrousseau/petitcarnets): the repository, issues and releases
- [Changelog](https://github.com/sebastienrousseau/petitcarnets/blob/main/CHANGELOG.md): every release, breaking changes with migration notes
- [crates.io](https://crates.io/crates/petitcarnets): the published crate
"""


def llms_txt():
    """llms.txt: the manual's pages by section, with their descriptions."""
    lines = [LLMS_HEAD]
    section = None
    for doc, sec in MANUAL:
        if sec != section:
            lines += ["", f"## {sec}", ""]
            section = sec
        text = (DOCS / doc).read_text(encoding="utf-8")
        title, description = front_matter(text)
        lines.append(f"- [{title}]({SITE}{url_of(doc)}): {description}")
    return "\n".join(lines) + "\n" + LLMS_TAIL


THEME_INIT = re.compile(r"\s*<script\b[^>]*\bsrc=\"/theme-init\.[^\"]+\"[^>]*></script>")
CSP_SCRIPT = re.compile(r"<script (src=\"/_csp/[^\"]+\.js\")")


def unblock(text):
    """Take ssg's additions off the first paint's critical path. ssg adds
    its stylesheets at the end of the head, after the blocking theme-init
    script, so they are fetched one round trip late: theme-init moves to
    the end of the head, where it still runs before the first paint. Its
    search script is added without defer, though nothing needs it before
    the page is interactive. Neither change touches a file SRI covers."""
    found = THEME_INIT.search(text)
    if found:
        text = text[:found.start()] + text[found.end():]
        text = text.replace("</head>", found.group().strip() + "\n</head>", 1)
    return CSP_SCRIPT.sub(r"<script defer \1", text)


# The lab: copies of the home page, each with one thing taken out or put
# back, so PageSpeed can be pointed at each to find what holds its mobile
# first paint (the late paint does not reproduce locally). Not linked,
# not in the sitemap, noindex. Removed once the cause is found.
LAB_BLUR_CSS = """.topbar {
  background: color-mix(in srgb, var(--bg) 88%, transparent);
  backdrop-filter: saturate(1.4) blur(12px);
}
.hero::before { filter: blur(10px); }
"""
MAIN_CSS = re.compile(r"<link rel=\"stylesheet\" href=\"/styles\.[^>]*>")
ANY_CSS = re.compile(r"\s*<link rel=\"stylesheet\"[^>]*>")
ANY_SCRIPT = re.compile(r"\s*<script\b[^>]*\bsrc=[^>]*></script>")
VIDEO = re.compile(r"<video\b.*?</video>", re.S)
ROBOTS = re.compile(r"<meta name=\"robots\"[^>]*>")


def lab_blur_link():
    """A link to the blurs this release removed, with its SRI hash."""
    data = LAB_BLUR_CSS.encode()
    (PUBLIC / "lab").mkdir(exist_ok=True)
    (PUBLIC / "lab" / "blur.css").write_bytes(data)
    digest = base64.b64encode(hashlib.sha384(data).digest()).decode()
    return (f'<link rel="stylesheet" href="/lab/blur.css" '
            f'integrity="sha384-{digest}" crossorigin="anonymous">')


def lab():
    home = (PUBLIC / "index.html").read_text(encoding="utf-8")
    home = ROBOTS.sub('<meta name="robots" content="noindex">', home, 1)
    blur = lab_blur_link()
    variants = {
        "blur": MAIN_CSS.sub(lambda m: m.group() + "\n" + blur, home, 1),
        "no-video": VIDEO.sub("", home),
        "no-css": ANY_CSS.sub("", home),
        "no-js": ANY_SCRIPT.sub("", home),
    }
    for name, text in variants.items():
        (PUBLIC / "lab" / name).mkdir(parents=True, exist_ok=True)
        (PUBLIC / "lab" / name / "index.html").write_text(text, encoding="utf-8")


def publish():
    shutil.copytree(ROOT / "site" / "assets", PUBLIC / "assets", dirs_exist_ok=True)
    (PUBLIC / "llms.txt").write_text(llms_txt(), encoding="utf-8")
    for page_file in PUBLIC.rglob("*.html"):
        text = page_file.read_text(encoding="utf-8")
        page_file.write_text(unblock(text), encoding="utf-8")
    lab()
    print("site: published assets and llms.txt; theme-init last in the head, search deferred; lab built")


class Links(html.parser.HTMLParser):
    def __init__(self):
        super().__init__()
        self.hrefs = []

    def handle_starttag(self, tag, attrs):
        wanted = {"a": "href", "img": "src", "source": "src", "video": "poster", "link": "href"}
        self.hrefs.extend(v for k, v in attrs if k == wanted.get(tag) and v)


def broken_links(page_file):
    """Internal links in one built page that resolve to no file."""
    parser = Links()
    parser.feed(page_file.read_text(encoding="utf-8"))
    bad = []
    for href in parser.hrefs:
        if not href.startswith("/") or href.startswith("//"):
            continue
        path = href.split("#")[0]
        target = PUBLIC / path.lstrip("/")
        if not (target.is_file() or (target / "index.html").is_file()):
            bad.append(href)
    return bad


SRI = re.compile(r'<(?:script|link)\b[^>]*?(?:src|href)="(/[^"]+)"[^>]*?integrity="([^"]+)"')


def bad_integrity(text):
    """Same-origin assets in one page whose file does not match its SRI
    hash: a browser would refuse to run or apply them."""
    bad = []
    for url, integrity in SRI.findall(text):
        data = (PUBLIC / url.lstrip("/")).read_bytes()
        real = "sha384-" + base64.b64encode(hashlib.sha384(data).digest()).decode()
        if real != integrity:
            bad.append(url)
    return bad


BLOCKING_SCRIPT = re.compile(r"<script\b(?![^>]*\b(?:defer|async|type=))[^>]*\bsrc=\"([^\"]+)\"")
HEAD_TAG = re.compile(r"<(link|script)\b[^>]*?(?:href|src)=\"([^\"]+)\"")


def render_blockers(text):
    """Scripts that would hold back the first paint: any blocking script
    except theme-init, and theme-init itself when a stylesheet follows it
    in the head (the browser then fetches that stylesheet only after the
    script, one round trip later)."""
    bad = [u for u in BLOCKING_SCRIPT.findall(text) if "/theme-init." not in u]
    head = text.split("</head>", 1)[0]
    tags = [(kind, url) for kind, url in HEAD_TAG.findall(head)
            if kind == "script" or url.endswith(".css")]
    seen_init = False
    for kind, url in tags:
        if kind == "script" and "/theme-init." in url:
            seen_init = True
        elif seen_init and url.endswith(".css"):
            bad.append(f"{url} (after theme-init)")
    return bad


def check():
    problems = []
    pages = sorted(PUBLIC.rglob("*.html"))
    if not pages:
        sys.exit("site: nothing built; run make site")
    for p in pages:
        rel = p.relative_to(PUBLIC)
        text = p.read_text(encoding="utf-8")
        if AUTHOR not in text:
            problems.append(f"{rel}: no author link")
        if "@VERSION@" in text:
            problems.append(f"{rel}: @VERSION@ left unset")
        problems += [f"{rel}: broken link {h}" for h in broken_links(p)]
        problems += [f"{rel}: SRI hash does not match {u}" for u in bad_integrity(text)]
        problems += [f"{rel}: blocks the first paint: {u}" for u in render_blockers(text)]
    report = json.loads((PUBLIC / "accessibility-report.json").read_text())
    if report.get("total_issues", 1) != 0:
        problems.append(f"accessibility: {report.get('total_issues')} issue(s)")
    for line in problems:
        print("site:", line)
    if problems:
        sys.exit(f"site: {len(problems)} problem(s)")
    print(f"site: {len(pages)} pages, author link on each, no broken links, SRI hashes match, nothing blocks the first paint, 0 accessibility issues")


if __name__ == "__main__":
    {"assemble": assemble, "publish": publish, "check": check}[sys.argv[1]]()
