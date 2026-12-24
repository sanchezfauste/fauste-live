#!/usr/bin/env python3
"""Builds the website: the landing page and the user guide, in English at the
root and in Spanish under es/.

    build.py OUT        the site, in a new or empty folder
    build.py --check    only checks the texts and the guide

The download links come from the last release, that `gh` gives, or from the
JSON file in FAUSTE_RELEASE_JSON. Without a release the page says so.

Needs Python 3.11 or later.
"""

import html
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RELEASES = "https://github.com/sanchezfauste/fauste-live/releases"
# Each language: its folder in the site and the sources of its guide.
LANGUAGES = {"en": ("", "user"), "es": ("es", "i18n/es")}
TITLES = {"es": "Fauste Live — Guía de usuario"}
PLACEHOLDER = re.compile(r"\{\{ ([a-z-]+) \}\}")
ASSET = re.compile(r'<a data-asset="([^"]*)" href="#">(.*?)</a>')


class SiteError(Exception):
    """The site cannot be published as it is."""


def texts(lang):
    with open(ROOT / "site/locales" / f"{lang}.toml", "rb") as file:
        return tomllib.load(file)


def links(page, release):
    """Every file of the release gets its address. One that it does not have
    is only a name."""
    assets = release["assets"] if release else []

    def fill(match):
        pattern, name = match.groups()
        for asset in assets:
            if re.search(pattern, asset["name"]):
                return f'<a href="{html.escape(asset["url"])}">{name}</a>'
        return name

    return ASSET.sub(fill, page)


def landing(lang, release):
    """The landing page in one language."""
    other = "es" if lang == "en" else "en"
    values = {key: html.escape(value) for key, value in texts(lang).items()}
    no_release = values.pop("no-release")
    values |= {
        "lang": lang,
        "root": "" if lang == "en" else "../",
        "other-lang": other,
        "other": "es/" if lang == "en" else "../",
        "guide": "guide/",
        "shot": "main-screen.png" if lang == "en" else f"main-screen-{lang}.png",
        "version": html.escape(release["tagName"]) if release else "",
    }
    if not release:
        values["download-intro"] = no_release
    template = (ROOT / "site/index.html").read_text(encoding="utf-8")
    used = set(PLACEHOLDER.findall(template))
    if used != set(values):
        raise SiteError(f"{lang}: texts and page differ: {sorted(used ^ set(values))}")
    return links(PLACEHOLDER.sub(lambda m: values[m[1]], template), release)


def outline(text):
    """What a translation must share with its source: the headings by level,
    the rows of the tables, the lists and the images."""
    marks = re.findall(r"^(#+ |\||- |\d+\. |!\[)", text, re.M)
    return [re.sub(r"\d+", "1", mark) for mark in marks]


def check_guide():
    source, translation = ROOT / "docs/user", ROOT / "docs/i18n/es"
    names = {path.name for path in source.glob("*.md")}
    if names != {path.name for path in translation.glob("*.md")}:
        raise SiteError("the guide does not have the same pages in every language")
    for name in sorted(names):
        one, two = (outline((folder / name).read_text(encoding="utf-8")) for folder in (source, translation))
        if one != two:
            raise SiteError(f"{name}: the translation does not have the same parts")


class Page(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.ids, self.links = set(), []
        self.feed(text)

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name == "id":
                self.ids.add(value)
            elif name in ("href", "src") and value:
                self.links.append(value)


def broken_links(out):
    """The links inside the site that lead nowhere."""
    out = out.resolve()
    pages = {path: Page(path.read_text(encoding="utf-8")) for path in out.rglob("*.html")}
    broken = []
    for path, page in pages.items():
        # It is served at any address, so its links do not count.
        if path.name in ("404.html", "toc.html"):
            continue
        for link in page.links:
            if re.match(r"[a-z]+:|//", link):
                continue
            target, _, anchor = link.partition("#")
            place = (path.parent / target.split("?")[0]).resolve() if target else path.resolve()
            if place.is_dir():
                place /= "index.html"
            known = pages.get(place)
            if not place.is_file() or (anchor and known and anchor not in known.ids):
                broken.append(f"{path.relative_to(out)}: {link}")
    return broken


def last_release():
    given = os.environ.get("FAUSTE_RELEASE_JSON")
    if given:
        return json.loads(Path(given).read_text(encoding="utf-8"))
    command = ["gh", "release", "view", "--json", "tagName,assets"]
    try:
        found = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        # Only the lack of a release is expected: any other answer would
        # publish a page that says that there is none.
        if "release not found" in (getattr(error, "stderr", "") or ""):
            return None
        raise SiteError(f"the last release is not known: {getattr(error, 'stderr', error)}") from error
    return json.loads(found.stdout)


def build(out):
    if out.exists() and any(out.iterdir()):
        raise SiteError(f"{out} is not empty")
    release = last_release()
    mdbook = subprocess.run(
        [ROOT / "scripts/site/mdbook.sh"], capture_output=True, text=True, check=True
    ).stdout.strip()
    out.mkdir(parents=True, exist_ok=True)
    out = out.resolve()
    shutil.copytree(ROOT / "docs/images", out / "images")
    shutil.copy(ROOT / "packaging/icons/fauste-live.svg", out / "favicon.svg")
    for name in ("style.css", "download.js"):
        shutil.copy(ROOT / "site" / name, out)
    for lang, (folder, source) in LANGUAGES.items():
        place = out / folder
        place.mkdir(exist_ok=True)
        (place / "index.html").write_text(landing(lang, release), encoding="utf-8")
        settings = {"MDBOOK_BOOK__SRC": source, "MDBOOK_BOOK__LANGUAGE": lang}
        if lang in TITLES:
            settings["MDBOOK_BOOK__TITLE"] = TITLES[lang]
        book = place / "guide"
        subprocess.run([mdbook, "build", ROOT / "docs", "-d", book], env=os.environ | settings, check=True)
        # The images are outside the sources of the book: every page of it
        # reaches those of the site.
        up = "../" if lang == "en" else "../../"
        for page in book.rglob("*.html"):
            text = page.read_text(encoding="utf-8")
            page.write_text(re.sub(r'src="(?:\.\./)+images/', f'src="{up}images/', text), encoding="utf-8")
    if broken := broken_links(out):
        raise SiteError("links that lead nowhere:\n" + "\n".join(broken))


def main(arguments):
    if len(arguments) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        check_guide()
        for lang in LANGUAGES:
            landing(lang, None)
        if arguments[0] != "--check":
            build(Path(arguments[0]))
    except SiteError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
