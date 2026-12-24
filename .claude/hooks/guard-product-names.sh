#!/usr/bin/env bash
# PreToolUse (Bash): CLAUDE.md rule 2. The git hooks check commits, branches
# and pushes; this one makes sure they are on, and checks the text that `gh`
# sends (pull requests, issues, releases), which git never sees.
cmd=$(jq -r '.tool_input.command // empty')
case "$cmd" in
  *"git "*commit* | *"git "*push* | *"gh pr "* | *"gh issue "* | *"gh release "* | *"gh api "*) ;;
  *) exit 0 ;;
esac

cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
if [ "$(git config core.hooksPath)" != .githooks ]; then
  echo "Blocked: the git hooks are off, so product names are not checked. Run: git config core.hooksPath .githooks" >&2
  exit 2
fi
case "$cmd" in
  *--no-verify*)
    echo "Blocked by CLAUDE.md rule 2: --no-verify skips the check of product names." >&2
    exit 2 ;;
esac

{
  printf '%s\n' "$cmd"
  # Text handed over in a file (gh --body-file, git commit -F).
  for f in $(printf '%s\n' "$cmd" | grep -oE '(--body-file|--notes-file|--file|-F)[ =][^ ;&|]+' | sed -E 's/^[^ =]+[ =]//'); do
    [ -f "$f" ] && cat "$f"
  done
} | scripts/check_names.py text - >&2 && exit 0
echo "Blocked by CLAUDE.md rule 2: the text names a third-party product, or the check could not run (see above)." >&2
exit 2
