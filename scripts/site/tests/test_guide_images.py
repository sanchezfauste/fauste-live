"""A translated book shows its own pictures, the main one included."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import guide  # noqa: E402


class OwnImagesTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.site = folder.name
        os.makedirs(os.path.join(self.site, "images", "es", "guide"))
        os.makedirs(os.path.join(self.site, "guide", "es"))
        self.page = os.path.join(self.site, "guide", "es", "window.html")

    def picture(self, name):
        open(os.path.join(self.site, "images", "es", name), "w").close()

    def rewritten(self, src):
        with open(self.page, "w", encoding="utf-8") as f:
            f.write(f'<img src="{src}">')
        guide.own_images(self.site, "es")
        with open(self.page, encoding="utf-8") as f:
            return f.read()

    def test_the_main_picture_is_its_own(self):
        self.picture("main-screen.png")
        self.assertEqual(self.rewritten("../../images/main-screen.png"),
                         '<img src="../../images/es/main-screen.png">')

    def test_a_picture_of_the_guide_is_its_own(self):
        self.picture("guide/list.png")
        self.assertEqual(self.rewritten("../../images/guide/list.png"),
                         '<img src="../../images/es/guide/list.png">')

    def test_a_missing_picture_stays_in_english(self):
        for name in ("main-screen.png", "guide/list.png"):
            src = f"../../images/{name}"
            self.assertEqual(self.rewritten(src), f'<img src="{src}">')


if __name__ == "__main__":
    unittest.main()
