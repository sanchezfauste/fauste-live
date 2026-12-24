# Security policy

## Reporting a vulnerability

Please report vulnerabilities **privately** through GitHub's
[*Report a vulnerability*](https://github.com/sanchezfauste/fauste-live/security/advisories/new)
form, not in a public issue. Include the version, the platform, and the
steps or file that trigger the problem. We aim to acknowledge reports within
a week.

There is no release yet. Afterwards, only the latest one gets fixes.

## Threat model

- Fauste Live is a local desktop application. It makes no internet
  connections and sends no telemetry.
- Show files and audio files are untrusted input. A malformed one gives a
  notice, never a crash.
- Its two processes talk through a connection local to the computer and the
  user. It opens no network port.
- The crates have no `unsafe` code. Dependencies are checked by `cargo deny`
  (advisories, licences, sources) in CI.
