# CLAUDE.md

The canonical guide for AI agents and people working on Fauste Live, a
desktop application that fires sound cues, and pictures and videos, during live shows. The binding
design is
[`docs/superpowers/specs/2026-12-24-fauste-live-design.md`](docs/superpowers/specs/2026-12-24-fauste-live-design.md).

**It must not fail during the show.** Where a feature and reliability
conflict, reliability wins.

## Non-negotiable rules

1. **Language.** All code, identifiers, comments, docs, specs, plans and
   commit messages are in **English**. Answer the maintainer in the language
   they write in (usually Spanish).
2. **Product names.** Never name a third-party product anywhere: code,
   comments, docs, specs, plans, commits, branches, issues, PRs, releases,
   images or metadata. Describe behaviour in its own terms. The only
   exceptions, where they are needed: dependencies; standards, protocols and
   formats; operating systems, audio systems and stores; development tools
   needed to build or contribute; and legal notices, always complete. Other
   applications and hardware brands or models are never allowed. If the
   maintainer mentions one in a conversation, it does not reach a file.
3. **Conventions over invention.** Use established names: theatre (cue,
   standby, GO), audio (voice, send, output, patch), the Rust API guidelines,
   Conventional Commits, SemVer.
4. **No hardcoded product limits.** What an operator may want to change is a
   `Config` field (`crates/fl-model/src/config.rs`) with a default and a range
   in `Config::clamp`.
5. **Behaviour lives in `fl-model`.** The rules of spec §4 are pure functions,
   with at least one test per rule, named after it (`r7_…`). The engine and
   the interface only execute and display.
6. **Nothing plays by itself** after a start, a crash or the opening of a
   show, except a cue at its time of the day, which the operator accepted
   (R103). One GO never fires two cues.
7. **Real-time safety.** Code on the device callback never allocates, frees,
   locks, logs, does I/O or panics.
8. **The engine never waits for the interface**, and the interface never
   blocks.
9. **Safety lints.** `unsafe_code` is forbidden, except in `fl-mobile`, where each
   use is allowed one by one with a `// SAFETY:` comment. `unwrap`, `expect` and
   `panic` are denied outside tests. `fl-model` and the audio code deny
   `clippy::indexing_slicing`: use `get`.
10. **Never crash on bad data.** Show files and audio files are untrusted.
11. **Interface texts** are Fluent messages; `en-US` is the source, and every
    other file of `locales/` is translated with AI in the same change.
12. **Shared code** lives in [Fauste Core](https://github.com/sanchezfauste/fauste-core).
    It enters when two applications use it, or when one uses it and others
    could reuse it as it is. Look there before writing something general with
    audio. [Its guide](https://github.com/sanchezfauste/fauste-core/blob/master/docs/technical/using.md)
    says how to use it, update it and bring code to it.
13. **Licence.** `GPL-3.0-or-later` plus the attribution term in `NOTICE`: the
    About window shows the author's attribution with its link. New crates
    inherit `license.workspace = true`.

## Commands

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                          # no audio device or display needed
cargo test -p <crate> --test it <file>::<name>  # focused run
cargo run -p fl-app                             # the window; `-- console` for the text interface
cargo deny check                                # after dependency changes
scripts/prune_target.py                         # free disk: old builds (`pre-push` runs it over 10 GB)
cargo test --release -p fl-engine --test it eight_hours -- --ignored  # after changes to the engine
python3 -m unittest discover -s scripts/tests   # script tests
scripts/site/build.sh [out]                     # the website: landing page + mdBook guide (default target/site)
scripts/site/check-links.sh <out>               # dead links in the built site
scripts/site/screenshots.sh [--lang <locale>] [--out <dir>]  # the pictures of the guide, from the real window
scripts/site/check-translations.sh [out]        # the guide of docs/i18n mirrors docs/user; site/locales match en.toml
python3 scripts/site/landing.py hash            # the [source-hash] of the landing page's English texts
python3 scripts/site/guide.py changed [lang]    # English guide pages changed since each translation
python3 -m unittest discover -s scripts/site/tests -p 'test_*.py' && node --test 'scripts/site/tests/*.test.js'
scripts/package/linux.sh x86_64-unknown-linux-gnu  # .deb, .rpm and AppImage in dist/
scripts/package/android.sh debug                # the Android APK (`ABIS=x86_64` for an emulator)
scripts/check-mobile-isolation.sh               # `unsafe` only in fl-mobile
scripts/check_names.py range origin/master..HEAD  # rule 2, on every commit of the branch
scripts/check-commits.sh origin/master          # commit subjects vs Conventional Commits
```

Only commit when fmt, clippy and the whole test suite pass.

## Workflow and skills

The project uses the **superpowers** skills in Claude Code:

| When | Skill |
|---|---|
| New feature, phase or behaviour change | `superpowers:brainstorming` → update the spec in `docs/superpowers/specs/` |
| Turning a spec into work | `superpowers:writing-plans` → `docs/superpowers/plans/YYYY-MM-DD-phaseN-planM-<topic>.md` |
| Implementing a plan | `superpowers:executing-plans` (inline, the default here) or `superpowers:subagent-driven-development` |
| Any code | `superpowers:test-driven-development`: watch every new test fail first |
| Any bug or unexpected output | `superpowers:systematic-debugging` |
| Before saying "done" | `superpowers:verification-before-completion` |
| End of a plan | `superpowers:requesting-code-review` with a fresh reviewer; fix Critical and Important findings test-first, and defer the Minor ones in the ledger |
| Merging | `superpowers:finishing-a-development-branch` |

Progress ledgers live in `.superpowers/sdd/<plan>/progress.md` (git-ignored).
Record every deviation from a plan as
`Ruling: <decision> — <why> — <cost if wrong>`.

### Hooks and project agents

- **Git hooks** (`.githooks`, on with `git config core.hooksPath .githooks`):
  `pre-commit`, `commit-msg` and `pre-push` run `scripts/check_names.py`
  (rule 2), and `commit-msg` checks Conventional Commits. They fail without
  the local list of names (see [CONTRIBUTING.md](CONTRIBUTING.md#product-names)).
- **Claude Code hooks** (`.claude/settings.json`, bash and `jq`):
  `rustfmt-on-edit.sh` formats edited Rust files; `guard-protected-files.sh`
  protects what release-please owns;
  `guard-product-names.sh` requires the git hooks to be on and checks the
  text that `gh` sends.
- **Review agent** (`.claude/agents/`, read-only): `docs-sync-checker` before
  a PR.

### Pull requests

Every change reaches `master` through a pull request.

1. Branch from an up-to-date `master`: `feat/…`, `fix/…`, `docs/…`, `ci/…`,
   `chore/…`.
2. Commit with fmt, clippy and the whole suite green.
3. Open the PR with `gh pr create`, following
   `.github/pull_request_template.md`. The title is a Conventional Commit.
4. Wait for CI (`gh pr checks --watch`). A red check is fixed on the branch,
   never bypassed.
5. When it is reviewed and green, `gh pr merge --merge --delete-branch`.

### Documentation is part of every change

A change is not done until everything that describes it says the same:

- `README.md` (with its roadmap);
- the user guide in `docs/user/`, in English only: the translations in
  `docs/i18n/` are made again with AI before each release, never in a feature
  pull request;
- the technical docs in `docs/technical/`;
- the spec when behaviour changes, and the plan;
- this file when the workflow, commands or layout change;
- the texts of the interface in every locale file;
- the texts of the landing page and the privacy policy in every `site/locales`
  file: `en.toml` is the source, and each translation takes its new
  `[source-hash]`.

How the website and the translations are made is in
[`release-process.md`](docs/technical/release-process.md#the-website).

## Commits and releases

- Conventional Commits: `type(scope)!: summary`. Scopes are crate or area
  names (`model`, `engine`, `store`, `link`, `control`, `app`, `ui`, `deps`, `ci`, `docs`). The body
  explains *why*. Agent commits end with the trailer the harness provides.
- SemVer. release-please keeps a release PR open; **merging it publishes a
  release, which only the maintainer decides**. See
  [`release-process.md`](docs/technical/release-process.md).

## Where things are

| Path | Content |
|---|---|
| `crates/fl-model` | The show, the rules of spec §4 (`live.rs`), editing and undo, the patch, configuration |
| `crates/fl-engine` | Preparing cues, the mixer (device callback), devices and their loss, the director thread |
| `crates/fl-store` | Show files, backups, patches, session, configuration, the saver thread |
| `crates/fl-video` | Pictures, and videos through the `ffmpeg` program |
| `crates/fl-link` | Messages between the processes, and their local socket or pipe. Other devices in `remote/` ([remote](docs/technical/remote.md)) |
| `crates/fl-control` | What arrives by MIDI and OSC, as orders for the engine, and the messages of the cues ([MIDI and OSC](docs/technical/control.md)) |
| `crates/fl-app` | The `fauste-live` binary: the engine process (`host.rs`), the window (`ui/`), the projection (`projector/`, held by `stage.rs`: [Projection](docs/technical/projection.md)) and the text interface (`console.rs`). Texts in `locales/` |
| `crates/fl-mobile`, `mobile/android` | The Android application: the calls to the system, and its activity and service in Kotlin ([Android](docs/technical/mobile.md)) |
| `packaging` | The icon and its sizes (`scripts/package/icons.sh`), and what the packages of each system need |
| `scripts/package` | Makes and checks the packages ([release process](docs/technical/release-process.md)) |
| `docs/technical` | Technical documentation |
| `docs/user`, `docs/images` | The user guide (English, the source; `SUMMARY.md` is its order) and its pictures |
| `docs/i18n/<lang>`, `docs/book-assets` | The AI translations of the guide, and its language menu and notice |
| `site` | The landing page and the privacy policy, with their texts in `site/locales/<lang>.toml` |
| `docs/superpowers` | Specs and plans |
| `fuzz` | Fuzz targets, outside the workspace ([testing](docs/technical/testing.md)) |
| `scripts` | The checks that CI and the hooks run |

The crates still to come are in spec §3.1.
