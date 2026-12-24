#!/usr/bin/env bash
# Builds the Android app: the Rust library for arm64-v8a and x86_64 into
# mobile/android/app/src/main/jniLibs, then the APK with Gradle.
#
#   scripts/package/android.sh <debug|release>
#   scripts/package/android.sh --self-test   # checks version_code
#   scripts/package/android.sh --version-code <version>   # prints it
#
# Needs the Android SDK (ANDROID_HOME, or sdk.dir in
# mobile/android/local.properties) with NDK r27 (ANDROID_NDK_HOME, or the
# newest ndk/27.* under the SDK), the Rust targets aarch64-linux-android and
# x86_64-linux-android, cargo-ndk and a JDK 17 or newer; a release build
# also needs cargo-about for the third-party
# notices it ships as an asset. The APK lands in
# mobile/android/app/build/outputs/apk/<profile>/. Judge audio only on
# release builds: debug builds drop out.
set -euo pipefail

# Android's versionCode from a SemVer version: major × 1 000 000 + minor ×
# 1 000 + patch, so every release is higher than the one before. A
# pre-release (`-rc.1`) shares its release's code: only releases are
# published. A minor or patch of 1000 would collide with the next release.
version_code() {
  local core="${1%%-*}" major minor patch
  IFS=. read -r major minor patch <<< "${core}"
  if ! [[ "${major}" =~ ^[0-9]{1,4}$ && "${minor}" =~ ^[0-9]{1,3}$ && "${patch}" =~ ^[0-9]{1,3}$ ]]; then
    echo "android.sh: no versionCode for version ${1}" >&2
    return 1
  fi
  echo $(( 10#${major} * 1000000 + 10#${minor} * 1000 + 10#${patch} ))
}

if [[ "${1:-}" == --version-code ]]; then
  version_code "${2:?usage: android.sh --version-code <version>}"
  exit
fi

if [[ "${1:-}" == --self-test ]]; then
  failed=0
  for case in 0.12.0=12000 1.2.3=1002003 0.13.0-rc.1=13000 10.0.25=10000025; do
    got="$(version_code "${case%%=*}")"
    if [[ "${got}" != "${case#*=}" ]]; then
      echo "version_code ${case%%=*}: ${got}, expected ${case#*=}" >&2
      failed=1
    fi
  done
  # Codes that would collide with another release, or are no number.
  for bad in 0.1.1000 0.1000.0 1.x.0 1.2; do
    if (version_code "${bad}") > /dev/null 2>&1; then
      echo "version_code ${bad}: accepted, expected an error" >&2
      failed=1
    fi
  done
  [[ "${failed}" == 0 ]] && echo "android.sh self-test: ok"
  exit "${failed}"
fi

profile="${1:?usage: android.sh <debug|release>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
app="${root}/mobile/android"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "${root}/Cargo.toml" | head -n1)"
code="$(version_code "${version}")"
# Before the first release the version is 0.0.0, and Android refuses a 0.
(( code > 0 )) || code=1

case "${profile}" in
  debug) cargo_profile=(); gradle_tasks=(assembleDebug) ;;
  # The APK for the release page, the AAB for a store.
  release) cargo_profile=(--release); gradle_tasks=(assembleRelease bundleRelease) ;;
  *) echo "android.sh: unknown profile ${profile} (debug or release)" >&2; exit 2 ;;
esac

sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-${HOME}/Android/Sdk}}"
if [[ ! -f "${app}/local.properties" ]]; then
  export ANDROID_HOME="${sdk}"
fi
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  ndk="$(ls -d "${sdk}"/ndk/27.* 2>/dev/null | sort -V | tail -n1 || true)"
  if [[ -z "${ndk}" ]]; then
    echo "android.sh: no NDK r27 found; set ANDROID_NDK_HOME" >&2
    exit 1
  fi
  export ANDROID_NDK_HOME="${ndk}"
fi

# Only one of them is faster for a test: ABIS=x86_64.
abis=()
for abi in ${ABIS:-arm64-v8a x86_64}; do abis+=(-t "${abi}"); done

# cargo-ndk leaves a library already in jniLibs in place (a debug build's
# would ship in a release APK): start from an empty folder.
rm -rf "${app}/app/src/main/jniLibs"

# API 29: the newer calls of AAudio need it.
(cd "${root}" && cargo ndk -P 29 "${abis[@]}" \
  -o "${app}/app/src/main/jniLibs" build "${cargo_profile[@]}" -p fl-mobile)

# The notices ship in a release APK only; a debug APK's About says they
# are missing.
notices="${app}/app/src/main/assets/licenses"
rm -rf "${notices}"
if [[ "${profile}" == release ]]; then
  mkdir -p "${notices}"
  cargo about generate --locked -m "${root}/crates/fl-mobile/Cargo.toml" \
    -c "${root}/about.toml" -o "${notices}/THIRD-PARTY.html" "${root}/about.hbs"
fi

(cd "${app}" && ./gradlew --no-daemon -q "${gradle_tasks[@]}" \
  -PversionName="${version}" -PversionCode="${code}")
find "${app}/app/build/outputs/apk/${profile}" -name '*.apk' -print
if [[ "${profile}" == release ]]; then
  find "${app}/app/build/outputs/bundle/release" -name '*.aab' -print
  for apk in "${app}"/app/build/outputs/apk/release/*.apk; do
    # The listing first: `grep -q` stops reading early, and pipefail would
    # count the listing cut short as a failure.
    listing="$(unzip -l "${apk}")"
    if ! grep -q ' assets/licenses/THIRD-PARTY.html$' <<< "${listing}"; then
      echo "android.sh: ${apk} lacks assets/licenses/THIRD-PARTY.html" >&2
      exit 1
    fi
  done
fi
