#!/usr/bin/env bash
# Guards the mobile `unsafe` exception: fails when a
# desktop crate depends on fl-mobile, when a crate other than fl-mobile
# leaves the workspace lints (`unsafe_code = "forbid"`), or when fl-mobile
# allows `unsafe` crate-wide instead of denying it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "${root}"
status=0

# 1. No other workspace crate declares fl-mobile as a dependency (on any
# target, of any kind): fl-mobile is only ever the Android library itself.
dependents="$(cargo metadata --no-deps --format-version 1 | python3 -c '
import json, sys
meta = json.load(sys.stdin)
for package in meta["packages"]:
    if package["name"] == "fl-mobile":
        continue
    if any(d["name"] == "fl-mobile" for d in package["dependencies"]):
        print(package["name"])
')"
if [[ -n "${dependents}" ]]; then
  echo "check-mobile-isolation: these crates depend on fl-mobile: ${dependents//$'\n'/ }" >&2
  status=1
fi

# 2. Every other crate keeps the workspace lints.
for manifest in crates/*/Cargo.toml; do
  [[ "${manifest}" == crates/fl-mobile/Cargo.toml ]] && continue
  if ! awk '/^\[lints\]/{inside=1; next} /^\[/{inside=0} inside && /^workspace *= *true/{found=1} END{exit !found}' "${manifest}"; then
    echo "check-mobile-isolation: ${manifest} does not use the workspace lints" >&2
    status=1
  fi
done

# 3. fl-mobile denies unsafe code; each site opts in.
if ! grep -Eq '^unsafe_code *= *"deny"' crates/fl-mobile/Cargo.toml; then
  echo "check-mobile-isolation: fl-mobile must set unsafe_code = \"deny\"" >&2
  status=1
fi
if grep -rEn '#!\[allow\(unsafe_code\)\]' crates/fl-mobile/src >/dev/null; then
  echo "check-mobile-isolation: fl-mobile allows unsafe code crate-wide" >&2
  status=1
fi

if [[ ${status} -eq 0 ]]; then
  echo "check-mobile-isolation: ok"
fi
exit ${status}
