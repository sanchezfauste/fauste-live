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

They all start from `scripts/package-release.sh`, which builds with `jack`,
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
