## What and why

<!-- One paragraph: the change and the reason. Link the spec and plan. -->

## How it was verified

<!-- Tests added (watched failing first), manual checks, platforms. -->

## Checklist

- [ ] Conventional Commit title; commits explain *why*; a breaking change has `!`
- [ ] `cargo fmt`, `cargo clippy -D warnings` and `cargo test --workspace` green locally
- [ ] New behaviour has tests that failed before the change
- [ ] Docs match the change: README, `docs/technical/`, spec/plan, `CLAUDE.md`
- [ ] Every rule of the spec that changed has its test, with its number
- [ ] UI strings in every locale file (`en-US` is the source)
- [ ] No third-party product names anywhere, except those that `CLAUDE.md` rule 2 allows
- [ ] CI green on Linux, Windows and macOS
