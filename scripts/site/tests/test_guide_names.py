"""The guide calls the controls what the window calls them."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


class Names(unittest.TestCase):
    # Only English: the translations are made again before each release.
    def test_it_names_the_controls_as_the_window_does(self):
        texts = (ROOT / "crates/fl-app/locales/en-US/main.ftl").read_text("utf-8")
        shown = set(re.findall(r"^[a-z-]+ = (.+)$", texts, re.M))
        guide = "".join(page.read_text("utf-8") for page in (ROOT / "docs/user").glob("*.md"))
        # An ellipsis is only written for a control.
        names = set(re.findall(r"\*\*([^*]+…)\*\*", guide))
        self.assertTrue(names)
        for name in names:
            self.assertIn(" ".join(name.split()), shown)


if __name__ == "__main__":
    unittest.main()
