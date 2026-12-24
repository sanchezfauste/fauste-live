#!/usr/bin/env bash
# PreToolUse (Edit|Write|NotebookEdit): files agents never edit by hand.
f=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty')
rel=${f#"$CLAUDE_PROJECT_DIR"/}
case "$rel" in
  CHANGELOG.md|.release-please-manifest.json)
    echo "Blocked: release-please owns $rel; never edit it by hand (CLAUDE.md, Commits and releases)." >&2
    exit 2 ;;
esac
exit 0
