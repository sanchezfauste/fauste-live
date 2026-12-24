"""The checks of the website (scripts/site/build.py)."""

import importlib.util
import re
import tempfile
import unittest
from pathlib import Path

PATH = Path(__file__).resolve().parents[1] / "site/build.py"
SPEC = importlib.util.spec_from_file_location("site_build", PATH)
site = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(site)

RELEASE = {
    "tagName": "v1.2.3",
    "assets": [
        {"name": "fauste-live_1.2.3_amd64.deb.sha256", "url": "https://x/deb.sha256"},
        {"name": "fauste-live_1.2.3_amd64.deb", "url": "https://x/deb"},
        {"name": "fauste-live-1.2.3-x86_64-pc-windows-msvc.msi", "url": "https://x/msi"},
    ],
}


class Landing(unittest.TestCase):
    def test_the_files_of_the_release_are_linked_and_the_others_are_not(self):
        for lang in site.LANGUAGES:
            page = site.landing(lang, RELEASE)
            self.assertIn('href="https://x/deb"', page)
            self.assertIn('href="https://x/msi"', page)
            self.assertNotIn("sha256\"", page)
            self.assertIn("v1.2.3", page)
            self.assertNotIn("data-asset", page)
            self.assertNotIn("{{", page)

    def test_without_a_release_the_page_says_so(self):
        self.assertIn("There is no release yet", site.landing("en", None))
        self.assertIn("Aún no hay ninguna versión", site.landing("es", None))
        self.assertNotIn('href="#"', site.landing("en", None))

    def test_a_text_that_is_missing_is_an_error(self):
        whole = site.texts
        site.texts = lambda lang: {k: v for k, v in whole(lang).items() if k != "pitch"}
        self.addCleanup(setattr, site, "texts", whole)
        with self.assertRaises(site.SiteError):
            site.landing("en", None)


class Guide(unittest.TestCase):
    def test_it_has_the_same_parts_in_every_language(self):
        site.check_guide()

    def test_a_part_that_was_not_translated_is_seen(self):
        one = "# A\n\n1. b\n2. c\n\n## D\n"
        self.assertEqual(site.outline(one), site.outline("# X\n\n1. y\n2. z\n\n## W\n"))
        self.assertNotEqual(site.outline(one), site.outline("# X\n\n1. y\n\n## W\n"))

    def test_it_names_the_controls_as_the_window_does(self):
        # What is in bold and starts a control of the window, in its language.
        for lang, folder in (("en-US", "docs/user"), ("es-ES", "docs/i18n/es")):
            texts = (site.ROOT / f"crates/fl-app/locales/{lang}/main.ftl").read_text("utf-8")
            shown = set(re.findall(r"^[a-z-]+ = (.+)$", texts, re.M))
            guide = "".join(p.read_text("utf-8") for p in (site.ROOT / folder).glob("*.md"))
            # An ellipsis is only written for a control.
            for name in set(re.findall(r"\*\*([^*]+…)\*\*", guide)):
                self.assertIn(" ".join(name.split()), shown, lang)


class Links(unittest.TestCase):
    def test_a_link_that_leads_nowhere_is_found(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            (out / "a.html").write_text('<a href="b.html#yes">1</a><a href="b.html#no">2</a><img src="c.png">')
            (out / "b.html").write_text('<p id="yes"><a href="https://example.org/">3</a></p>')
            self.assertEqual(site.broken_links(out), ["a.html: b.html#no", "a.html: c.png"])


if __name__ == "__main__":
    unittest.main()
