"""Tests of check_names.py, on a temporary repository and an invented name."""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "check_names.py"
NAME = "Zorblax"


class CheckNames(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.list = self.root / "names.txt"
        self.list.write_text(f"# comment\n\n{NAME}\n=Quibo\nTwo Words\n", encoding="utf-8")
        # Nothing of the developer's git reaches the test: not the config, nor
        # the GIT_DIR and GIT_INDEX_FILE that git sets when a hook runs this.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env |= {
            "HOME": str(self.root),
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_NOSYSTEM": "1",
            "FAUSTE_FORBIDDEN_NAMES": str(self.list),
        }
        self.git("init", "-q", "-b", "master")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.com")
        self.commit("chore: start", {"a.txt": "start\n"})

    def git(self, *args):
        done = subprocess.run(
            ["git", *args], cwd=self.repo, env=self.env, check=True, capture_output=True, text=True
        )
        return done.stdout.strip()

    def write(self, files):
        for path, text in files.items():
            target = self.repo / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        self.git("add", "-A")

    def commit(self, message, files):
        self.write(files)
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")

    def check(self, *args, text=None):
        return subprocess.run(
            [sys.executable, str(SCRIPT), *args],
            cwd=self.repo, env=self.env, input=text, capture_output=True, text=True,
        )

    def text(self, text):
        return self.check("text", "-", text=text).returncode

    def assert_found(self, done, where):
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(where, done.stdout + done.stderr)

    def test_finds_a_name_in_any_case(self):
        self.assertEqual(self.text("like ZORBLAX does"), 1)
        self.assertEqual(self.text("nothing here"), 0)

    def test_finds_a_name_of_two_words(self):
        self.assertEqual(self.text("the two words app"), 1)

    def test_an_equals_line_is_case_sensitive(self):
        self.assertEqual(self.text("a Quibo b"), 1)
        self.assertEqual(self.text("a quibo b"), 0)

    def test_whole_words_only(self):
        self.assertEqual(self.text("zorblaxian"), 0)
        self.assertEqual(self.text("(zorblax)"), 1)

    def test_an_underscore_separates_words(self):
        self.assertEqual(self.text("fn import_zorblax_list()"), 1)

    def test_never_prints_the_name(self):
        self.write({"b.txt": f"{NAME}\n", f"{NAME}.txt": "x\n"})
        done = self.check("staged")
        self.assertEqual(done.returncode, 1)
        self.assertNotIn(NAME.lower(), (done.stdout + done.stderr).lower())

    def test_staged_reports_file_and_line(self):
        self.write({"b.txt": f"one\ntwo\n{NAME}\n"})
        self.assert_found(self.check("staged"), "b.txt:3")

    def test_staged_ignores_lines_that_were_there(self):
        self.commit("chore: add", {"b.txt": f"{NAME}\n"})
        self.write({"b.txt": f"{NAME}\nmore\n"})
        self.assertEqual(self.check("staged").returncode, 0)

    def test_a_name_removed_by_a_later_commit_is_still_reported(self):
        base = self.git("rev-parse", "HEAD")
        self.commit("chore: add", {"b.txt": f"{NAME}\n"})
        self.commit("chore: remove", {"b.txt": "clean\n"})
        self.assert_found(self.check("range", f"{base}..HEAD"), "b.txt:1")

    def test_a_name_added_by_a_merge_is_reported(self):
        base = self.git("rev-parse", "HEAD")
        self.git("switch", "-qc", "side")
        self.commit("chore: side", {"side.txt": "x\n"})
        self.git("switch", "-q", "master")
        self.commit("chore: main", {"main.txt": "x\n"})
        self.git("merge", "-q", "--no-commit", "side")
        self.write({"merged.txt": f"{NAME}\n"})
        self.git("commit", "-q", "-m", "chore: merge")
        self.assert_found(self.check("range", f"{base}..HEAD"), "merged.txt:1")

    def test_a_name_in_a_path_is_reported(self):
        base = self.git("rev-parse", "HEAD")
        self.commit("chore: add", {f"docs/{NAME}.txt": "x\n"})
        self.assert_found(self.check("range", f"{base}..HEAD"), "path")

    def test_a_name_in_a_message_is_reported(self):
        base = self.git("rev-parse", "HEAD")
        head = self.commit(f"chore: add\n\nas {NAME} does", {"b.txt": "x\n"})
        self.assert_found(self.check("range", f"{base}..HEAD"), head[:8])

    def test_a_message_file_ignores_the_comments_git_adds(self):
        message = self.root / "message"
        message.write_text(f"chore: x\n\n# On branch {NAME}\n", encoding="utf-8")
        self.assertEqual(self.check("message", str(message)).returncode, 0)
        message.write_text(f"chore: {NAME}\n", encoding="utf-8")
        self.assertEqual(self.check("message", str(message)).returncode, 1)

    def test_a_name_in_a_branch_is_reported(self):
        self.assertEqual(self.check("ref", "feat/zorblax-import").returncode, 1)
        self.assertEqual(self.check("ref", "feat/import").returncode, 0)

    def test_no_list_fails_and_says_how(self):
        self.env["FAUSTE_FORBIDDEN_NAMES"] = str(self.root / "missing.txt")
        done = self.check("staged")
        self.assertEqual(done.returncode, 2)
        self.assertIn("FAUSTE_FORBIDDEN_NAMES", done.stderr)
        self.assertNotIn("Traceback", done.stderr)

    def test_an_empty_list_counts_as_no_list(self):
        self.list.write_text("# nothing\n", encoding="utf-8")
        self.assertEqual(self.check("staged").returncode, 2)

    def test_optional_without_a_list_passes_and_says_so(self):
        self.env["FAUSTE_FORBIDDEN_NAMES"] = str(self.root / "missing.txt")
        done = self.check("--optional", "staged")
        self.assertEqual(done.returncode, 0)
        self.assertIn("not checked", done.stdout)

    def test_vendor_is_skipped(self):
        self.write({"vendor/x/a.txt": f"{NAME}\n", "LICENSE": f"{NAME}\n"})
        self.assertEqual(self.check("staged").returncode, 0)

    def test_the_diff_prefixes_of_the_user_do_not_matter(self):
        self.git("config", "diff.mnemonicPrefix", "true")
        self.write({"vendor/x/a.txt": f"{NAME}\n"})
        self.assertEqual(self.check("staged").returncode, 0)
        self.git("config", "diff.noprefix", "true")
        self.write({"b/c.txt": f"{NAME}\n"})
        self.assert_found(self.check("staged"), "b/c.txt:1")

    def test_a_bad_range_is_an_error_not_a_pass(self):
        self.assertEqual(self.check("range", "nowhere..HEAD").returncode, 2)


if __name__ == "__main__":
    unittest.main()
