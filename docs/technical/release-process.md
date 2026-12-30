# Release process

The process is the one of Fauste Player, without the stores.

## Versions

[Semantic Versioning](https://semver.org/spec/v2.0.0.html) from
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). Before
1.0.0 a feature or a breaking change raises the minor version, and a fix the
patch.

## How a release happens

1. Every push to `master` runs `release-please`, which keeps a pull request
   open, `chore: release X.Y.Z`, with the version in `Cargo.toml` and
   `Cargo.lock`, and `CHANGELOG.md`.
2. **Merging it publishes the release.** The maintainer decides when, after the
   list below.
3. The same run calls `release-build.yml`, which makes the packages, checks them
   and attaches them with their SHA-256.

CI does not run by itself on that pull request, because the token of the
workflow does not start others: close and open it again to run it.

A pull request that touches the packages or the dependencies runs
`release-build` too, without publishing anything.

## Packages

| System | Files | Script |
|---|---|---|
| Linux (x86_64, aarch64), glibc 2.35 or later | `.tar.gz`, `.deb`, `.rpm`, AppImage | `scripts/package/linux.sh <target>` |
| Windows (x86_64) | `.zip`, `.msi` | `scripts/package/windows.sh <target>` |
| macOS 11 or later | `.tar.gz` of each architecture, universal `.dmg` | `scripts/package/macos.sh` |
| Android 10 or later (arm64, x86_64) | `.apk`, `.aab` | `scripts/package/android.sh release` |

Those of the computers start from `scripts/package-release.sh`, which builds with `jack`,
checks that Linux needs no unusual library to start, and collects the licences
with `cargo-about`.

`scripts/package/check-processes.sh <command>` kills the interface of an
installed package and checks that the engine goes on and opens another (K2). CI
runs it on the `.deb`, the AppImage and the `.dmg`. In Windows it is not done
with the package: the tests of the processes run there, on the program.

An AppImage needs FUSE. Its `--appimage-extract-and-run` mode is not for a show:
it removes the files of the program when the first interface ends, and the
engine cannot open another.

There is no Flatpak, snap or store yet: a sandbox changes how processes live,
and none has been checked (K2).

The Android files are in a release only when it has the key of the maintainer, in the
secrets `ANDROID_KEYSTORE` (base64), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and
`ANDROID_KEY_PASSWORD`. Whoever installs the application can only update it with that same
key: it is made once and **must never be lost**.

## Unsigned installers

There are no certificates yet. The scripts sign when the secrets exist
(`WINDOWS_CERT_PFX`, `WINDOWS_CERT_PASSWORD`; `APPLE_CERT_P12`,
`APPLE_CERT_PASSWORD`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`).

- **Windows** warns of an unknown publisher: *More info*, *Run anyway*.
- **macOS** refuses the first start: *System Settings*, *Privacy & Security*,
  *Open Anyway*.

## Before a release

- The whole suite, the eight simulated hours and `cargo deny` are green.
- Two real hours on a real device, and the latency of GO, on each system
  ([testing](testing.md), [latency](latency.md)).
- The packages of the last `release-build` start on each system, and play.

## The website

[sanchezfauste.com/fauste-live](https://sanchezfauste.com/fauste-live/) is made as that of
Fauste Player: a landing page, a privacy policy and the user guide. It loads nothing from
other places and sets no cookies.

```sh
scripts/site/build.sh                        # to target/site
scripts/site/check-links.sh target/site
scripts/site/check-translations.sh target/site
python3 -m unittest discover -s scripts/site/tests -p 'test_*.py'
node --test 'scripts/site/tests/*.test.js'
```

- **The landing page and the policy** are `site/index.html` and `site/privacy.html`,
  filled by `scripts/site/landing.py` with the texts of `site/locales/<lang>.toml`.
  `en.toml` is the source. A pull request that changes a text there updates every other
  file too, with the `[source-hash]` that `python3 scripts/site/landing.py hash` prints;
  the check fails otherwise.
- **The guide** is an mdBook of `docs/user` (`docs/book.toml`; the version is pinned in
  `scripts/site/mdbook.sh`).
- **The downloads** are the files of the latest release, which `build.sh` asks `gh` for.
  While there is none, the page says so and leads to "Build from source".
- **Publishing.** The `pages` workflow builds and checks it on every pull request that
  touches it, publishes it from `master`, and again after a release. In *Settings*,
  *Pages*, *Source* is *GitHub Actions*.

### The screenshots

`scripts/site/screenshots.sh` takes them all (`main-screen.png` and `guide/*.png`), on Linux:
it builds the application, makes an invented show with its sounds
(`crates/fl-app/examples/demo`, with its words in every language of the guide), opens it on a
virtual display with the silent device, and presses, waits and captures. Nothing sounds, and
the folder of nobody is seen. `--lang <locale>` chooses the language, `--out <dir>` the folder,
and `--hold` leaves the application open. It needs `xvfb`, `xdotool`, ImageMagick and `ffmpeg`.

- **`docs/images`** holds the English ones, which a local build of the site shows.
- **The translations** are taken each time that the site is published, and never committed:
  `scripts/site/localized-screenshots.sh <dir>` makes `<dir>/<lang>/` for each language of the
  guide, with the locale that starts with its code, and `build.sh` receives them through
  `FAUSTE_SHOTS_DIR`. A picture that is missing leaves the English one. A pull request takes
  only the Spanish ones, to prove that they can be taken.
- **They are kept up to date** by `.github/workflows/screenshots.yml`: when a change of the
  interface arrives at `master`, it takes the English ones again and
  `scripts/site/compare-screenshots.sh` tells which ones changed. If any did, it opens or
  updates the pull request "docs: retake screenshots". Look at the images before merging it.
  Its checks do not start by themselves (close it and open it again), unless there is a secret
  `SCREENSHOTS_TOKEN` with write access to contents and pull requests.
- **What changes on every run**, such as the clock, the meters and the times, is covered before
  comparing, by the rectangles of `scripts/site/screenshot-masks.txt`. After a change of the
  layout, take them twice and compare both: nothing may differ.

A new picture is a `capture` in the scene of `screenshots.sh`, a link in `docs/user`, and the
image in `docs/images/guide`.

### The guide in other languages

The English guide in `docs/user` is the only source: pull requests change English only. The
translations are made with AI and made again before each release.

- `docs/i18n/<lang>/` mirrors `docs/user`: the same files, the same entries in `SUMMARY.md`
  and the English ids of the headings (`{#id}`). Image links are one level deeper.
- `translation.toml` holds the names of the language and the book, `source-commit` (the
  commit whose guide was translated), `source-version`, and the notice of every page.
- `docs/book-assets/` adds that notice and the language button. An English page sends a
  visitor to their language unless they chose another one before. Without JavaScript
  nothing moves.
- `check-translations.sh` compares each translation with `docs/user` at its
  `source-commit`, not at `HEAD`, so a change of the English guide stays green.

To make them again, on a `docs/…` branch before the release pull request is merged:

1. `python3 scripts/site/guide.py changed` lists the English pages that changed.
2. Translate them from `docs/user` at the commit the branch starts from. Use the exact
   texts of `crates/fl-app/locales/<tag>/main.ftl` for what the window shows, and give
   every heading below the title the id of its English one.
3. Set `source-commit` to that commit and `source-version` to `git describe --tags --always`
   of it, also in the notice of `README.md`.
4. Build and check, as above, and look at the pages.
