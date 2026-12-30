"""Every picture of the guide exists, is taken by the script and is used."""

import glob
import os
import re
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")


def read(*path):
    with open(os.path.join(ROOT, *path), encoding="utf-8") as f:
        return f.read()


class PicturesTest(unittest.TestCase):
    def setUp(self):
        folder = os.path.join(ROOT, "docs", "images", "guide")
        self.kept = {name[:-4] for name in os.listdir(folder)}

    def test_the_guide_uses_each_one(self):
        pages = "".join(read(page) for page in glob.glob(os.path.join(ROOT, "docs", "user", "*.md")))
        self.assertEqual(set(re.findall(r"images/guide/([\w-]+)\.png", pages)), self.kept)

    def test_the_script_takes_each_one(self):
        script = read("scripts", "site", "screenshots.sh")
        taken = set(re.findall(r"guide/([\w-]+)\.png", script))
        taken |= set(re.findall(r"^(?:details|section) ([\w-]+) \d+$", script, re.M))
        self.assertEqual(taken, self.kept)

    def test_the_masks_are_of_pictures_that_exist(self):
        for line in read("scripts", "site", "screenshot-masks.txt").splitlines():
            if line and not line.startswith("#"):
                self.assertTrue(os.path.isfile(os.path.join(ROOT, "docs", "images", line.split()[0])), line)


if __name__ == "__main__":
    unittest.main()
