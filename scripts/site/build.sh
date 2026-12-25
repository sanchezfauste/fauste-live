#!/bin/sh
# Builds the website into <out-dir> (default target/site): the landing page
# and the privacy policy (site/, rendered by scripts/site/landing.py in
# English and under <lang>/ in each translation of site/locales) with the
# download links filled from the latest release, the user
# guide under guide/ (each translation under guide/<lang>/) and the
# screenshots under images/.
#
# FAUSTE_SHOTS_DIR names a folder with screenshots taken in each language
# (<lang>/main-screen.png, <lang>/guide/*.png; see
# scripts/site/localized-screenshots.sh): each translated book then shows
# its own, and any it lacks keeps the English one from docs/images.
#
# The release comes from `gh release view --json tagName,url,assets`, or from
# the JSON file named by FAUSTE_RELEASE_JSON (tests, offline builds). Without
# a release with files the page is still built, and says that there is no
# version yet. The guide is built by scripts/site/guide.py (Python 3.11+).
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$root/target/site}

mdbook=$("$root/scripts/site/mdbook.sh")

# The output folder is replaced. Inside the repository only target/... and
# _site may be; outside it, only a missing or empty folder, or one this
# script built before (it holds the marker file).
marker=.fauste-site
parent=$(cd "$(dirname "$out")" 2>/dev/null && pwd) || {
    echo "build.sh: the parent of $out does not exist" >&2; exit 1; }
abs=${parent%/}/$(basename "$out")
case $abs in
  "$root"/target/?* | "$root"/_site) ;;
  "$root" | "$root"/*)
    echo "build.sh: refusing to replace $out (inside the repository, use target/... or _site)" >&2
    exit 1 ;;
  *)
    case $root/ in
      "$abs"/*) echo "build.sh: refusing to replace $out (a parent of the repository)" >&2; exit 1 ;;
    esac
    if [ -d "$abs" ] && [ ! -f "$abs/$marker" ] && [ -n "$(ls -A "$abs")" ]; then
        echo "build.sh: refusing to replace $out (not empty and not built by this script)" >&2
        exit 1
    fi ;;
esac
case $abs in
  */. | */..) echo "build.sh: refusing to replace $out" >&2; exit 1 ;;
esac
rm -rf "$abs"
mkdir -p "$abs"
out=$abs
: > "$out/$marker"

# The guide: English in guide/, each translation of docs/i18n in guide/<lang>/.
python3 "$root/scripts/site/guide.py" build "$mdbook" "$out/guide"
mkdir -p "$out/images"
cp -R "$root"/docs/images/. "$out/images/"
if [ -n "${FAUSTE_SHOTS_DIR:-}" ]; then
    python3 "$root/scripts/site/guide.py" images "$out" "$FAUSTE_SHOTS_DIR"
fi

# The landing page and the privacy policy: templates rendered in English and
# in each translation of site/locales (into <lang>/), after the screenshots
# so a translation shows its own main screen.
cp "$root"/site/*.css "$root"/site/*.js "$root/docs/book-assets/site-language.js" "$out/"
cp "$root/packaging/icons/fauste-live.svg" "$out/favicon.svg"
python3 "$root/scripts/site/landing.py" build "$out"

release=
if [ -n "${FAUSTE_RELEASE_JSON:-}" ]; then
    release=$(cat "$FAUSTE_RELEASE_JSON") || release=
elif command -v gh >/dev/null 2>&1; then
    release=$(gh release view --json tagName,url,assets 2>/dev/null) || release=
fi
if [ -z "$release" ]; then
    echo "build.sh: no release found; the page says that there is no version yet" >&2
fi

RELEASE_JSON=$release python3 "$root/scripts/site/landing.py" downloads "$out"

echo "Site built in $out"
