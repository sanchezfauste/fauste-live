# AGENTS.md

The canonical guide for AI agents working on this repository is
**[`CLAUDE.md`](CLAUDE.md)**. Read it before changing anything; this file only
repeats the essentials for agents that do not follow links.

- English for all code, comments, docs, specs, plans and commits; answer the
  maintainer in their language.
- Never name a third-party product, except dependencies, standards, systems,
  the tools needed to build, and legal notices.
- The show never fails: the rules of spec §4 are pure functions in
  `fl-model`, one test per rule. Nothing plays by itself.
- No `unsafe`. No `unwrap`, `expect` or `panic` outside tests.
- Code on the device callback never allocates, frees, locks, logs or panics.
- Test first (TDD). Before committing, run `cargo fmt --all`,
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace`.
- UI strings go through Fluent; `en-US` is the source.
- Conventional Commits and SemVer.

If this file and `CLAUDE.md` ever disagree, `CLAUDE.md` wins; fix this file.
