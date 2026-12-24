# Contributing

Thank you for helping. This page is the short version; [`CLAUDE.md`](CLAUDE.md)
has the full rules, which apply to people and agents alike.

## Workflow

1. **Discuss first** for anything beyond a small fix: open an issue with the
   *Feature request* template. Behaviour changes update the
   [design spec](docs/superpowers/specs/2026-12-24-fauste-live-design.md).
2. **Branch** from `master`: `feat/<topic>`, `fix/<topic>`, `docs/<topic>`.
3. **Test first.** Write the failing test, watch it fail for the right
   reason, then make it pass.
4. **Check locally:**
   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check        # when dependencies change
   ```
5. **Update the docs** in the same PR.
6. **Commit** with [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
7. **Open a PR.** Its title is a Conventional Commit too. It is merged once CI
   is green on Linux, Windows and macOS.

## Product names

Never name a third-party product in code, docs, commits, branches, issues or
pull requests. Describe the behaviour instead. Only dependencies, standards,
protocols and formats, operating and audio systems, the tools needed to
build, and legal notices are named.

The maintainer's list of names is private. The git hooks that check it are
optional for contributors, since the maintainer checks every pull request:

```sh
git config core.hooksPath .githooks
```

They need a list in `~/.config/fauste/forbidden-names.txt`, or in the file
that `FAUSTE_FORBIDDEN_NAMES` names: one name per line, matched as a whole
word in any case; `=` at the start makes it case-sensitive; `#` starts a
comment.

## Licence of contributions

Fauste Live is licensed under the GNU General Public License version 3 or (at
your option) any later version, with the attribution term in
[`NOTICE`](NOTICE). By submitting a contribution you agree that it is
distributed under the same licence.
