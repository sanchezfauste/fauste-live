#!/usr/bin/env python3
"""Keeps the names of third-party products out of the repository.

The list of names is local and never committed: $FAUSTE_FORBIDDEN_NAMES, else
~/.config/fauste/forbidden-names.txt. One name per line, matched as a whole
word in any case; a line that starts with "=" is matched with its exact case;
"#" starts a comment. A name found is never printed, because the logs of the
CI are public.

    check_names.py staged              what the next commit adds
    check_names.py message FILE        a commit message being written
    check_names.py range BASE..HEAD    every commit of a range
    check_names.py text FILE|-         any text
    check_names.py ref NAME            a branch name

Exit codes: 0 clean, 1 a name was found, 2 the check could not run. With
--optional a missing list is not an error (pull requests from forks).
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

# Third-party code and legal texts keep their names.
SKIPPED = re.compile(r"^(vendor/|LICENSE$|Cargo\.lock$)")
HUNK = re.compile(r"^@@+ .*\+(\d+)(?:,\d+)? @@+")


class CannotCheck(Exception):
    """The check could not run."""


def list_path():
    default = Path.home() / ".config/fauste/forbidden-names.txt"
    return Path(os.environ.get("FAUSTE_FORBIDDEN_NAMES") or default)


def load_patterns(path):
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return []
    patterns = []
    for line in map(str.strip, lines):
        if not line or line.startswith("#"):
            continue
        exact = line.startswith("=")
        name = re.escape(line.removeprefix("=").strip())
        # Not \b: in code, an underscore separates words.
        whole = rf"(?<![^\W_]){name}(?![^\W_])"
        patterns.append(re.compile(whole, 0 if exact else re.IGNORECASE))
    return patterns


def git(*args):
    done = subprocess.run(
        ["git", "-c", "core.quotePath=false", *args], capture_output=True, check=False
    )
    if done.returncode != 0:
        raise CannotCheck(done.stderr.decode("utf-8", "replace").strip())
    return done.stdout.decode("utf-8", "replace")


def text_lines(where, text):
    for number, line in enumerate(text.split("\n"), 1):
        yield f"{where}:{number}", line


def added_lines(diff, prefix=""):
    """The added lines and the new paths of a diff made with -U0."""
    path, number, in_hunk = None, 0, False
    for line in diff.split("\n"):
        if line.startswith("diff --git "):
            path, in_hunk = None, False
        elif not in_hunk and line.startswith("+++ "):
            path = line[4:].rstrip("\t").strip('"').removeprefix("b/")
            path = None if path == "/dev/null" or SKIPPED.match(path) else path
        elif hunk := HUNK.match(line):
            number, in_hunk = int(hunk[1]), True
        elif in_hunk and line.startswith("+") and path:
            yield f"{prefix}{path}:{number}", line[1:]
            number += 1


def new_paths(names, prefix=""):
    # The path itself may hold the name, so it is reported by its position.
    for number, path in enumerate(filter(None, names.split("\0")), 1):
        if not SKIPPED.match(path):
            yield f"{prefix}path of changed file {number}", path


DIFF = (
    *("-U0", "--no-color", "--no-ext-diff", "--no-textconv", "--no-renames"),
    *("--src-prefix=a/", "--dst-prefix=b/"),
)
NAMES = ("--name-only", "-z", "--no-renames", "--diff-filter=d")


def staged():
    yield from added_lines(git("diff", "--cached", *DIFF))
    yield from new_paths(git("diff", "--cached", *NAMES))


def commit_range(revisions):
    for commit in git("rev-list", revisions, "--").split():
        short = commit[:8]
        yield from text_lines(f"message of {short}", git("log", "-1", "--format=%B", commit))
        # For a merge, only what it adds over the automatic merge of its parents.
        show = ("show", "--format=", "--remerge-diff")
        yield from added_lines(git(*show, *DIFF, commit), f"{short} ")
        yield from new_paths(git(*show, *NAMES, commit), f"{short} ")


def message(path):
    text = Path(path).read_text(encoding="utf-8", errors="replace")
    text = text.split("# ------------------------ >8 ------------------------")[0]
    for where, line in text_lines("commit message", text):
        if not line.startswith("#"):
            yield where, line


def any_text(path):
    if path == "-":
        return text_lines("text", sys.stdin.read())
    return text_lines("text", Path(path).read_text(encoding="utf-8", errors="replace"))


def hide_names(where, patterns):
    for pattern in patterns:
        where = pattern.sub("***", where)
    return where


def main():
    parser = argparse.ArgumentParser(description="Looks for the names of third-party products.")
    parser.add_argument("--optional", action="store_true", help="a missing list is not an error")
    parser.add_argument("mode", choices=["staged", "message", "range", "text", "ref"])
    parser.add_argument("value", nargs="?")
    args = parser.parse_args()
    if (args.mode == "staged") != (args.value is None):
        parser.error(f"wrong number of arguments for {args.mode}")

    patterns = load_patterns(list_path())
    if not patterns:
        if args.optional:
            print("names: not checked: no list")
            return 0
        print(
            "names: there is no list of third-party product names.\n"
            "Write one name per line in ~/.config/fauste/forbidden-names.txt, or set\n"
            "FAUSTE_FORBIDDEN_NAMES to another file. The hooks are optional: they run only\n"
            "in a clone with core.hooksPath set. See CONTRIBUTING.md.",
            file=sys.stderr,
        )
        return 2

    sources = {
        "staged": staged,
        "message": lambda: message(args.value),
        "range": lambda: commit_range(args.value),
        "text": lambda: any_text(args.value),
        "ref": lambda: [("branch name", args.value)],
    }
    found = False
    try:
        for where, line in sources[args.mode]():
            if any(pattern.search(line) for pattern in patterns):
                found = True
                print(f"{hide_names(where, patterns)}: names a third-party product")
    except (CannotCheck, OSError) as error:
        print(f"names: the check could not run: {error}", file=sys.stderr)
        return 2
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
