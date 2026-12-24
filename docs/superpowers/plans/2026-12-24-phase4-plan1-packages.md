# Phase 4, Plan 1: The Packages and the Release

**Goal:** every system has its packages, made and checked by CI, and a release
is one merge away.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §11.1 (K1–K4).

**Approaches considered:** a generator of packages for the three systems (less
to write, and other results than Fauste Player); the scripts of Fauste Player
with the names changed. The second one: the same method in the family.

## Tasks

- [x] Scripts and metadata of the packages, and the notices of the libraries.
- [x] `check-processes.sh`: the engine outlives its interface in the package.
- [x] The About page opens the notices, as `NOTICE` promises.
- [x] An update that replaces the program while it runs.
- [x] Workflows: `release-please`, `release-build`, and the check of its files.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: no Flatpak, snap or stores yet — a sandbox changes how processes live,
  and nothing has checked it — if wrong, fewer ways to install.
- Ruling: `release-build` also runs when the dependencies change, instead of a
  second job in `ci.yml` as in Fauste Player — the same check with less — if
  wrong, those pull requests take longer.
- Ruling: the maintainer field of the packages has no e-mail address — it is
  personal data — if wrong, one line.
- Found: after the file of the program was replaced, the engine could not open
  another interface. A test failed with it first
  (`p3_the_interface_returns_after_the_program_is_replaced`).
- The first `.release-please-manifest.json` was written by hand, because
  release-please needs one to start. After that it is only its own.
- Not done: installing the packages on Windows and macOS by hand.
