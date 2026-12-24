#!/usr/bin/env bash
# Renders the icons of packaging/icons/ from their source, fauste-live.svg:
# the PNG sizes and the .ico with several of them.
# Needs inkscape and ImageMagick (magick). Commit what it writes.
#
#   scripts/package/icons.sh
set -euo pipefail

dir="$(cd "$(dirname "$0")/../.." && pwd)/packaging/icons"
svg="${dir}/fauste-live.svg"

for tool in inkscape magick; do
  command -v "$tool" >/dev/null 2>&1 || { echo "error: '$tool' is required but not installed" >&2; exit 1; }
done

for n in 16 32 48 64 128 256 512 1024; do
  inkscape "$svg" --export-type=png --export-width="$n" --export-height="$n" \
    --export-filename="${dir}/fauste-live-${n}.png" >/dev/null 2>&1
done
magick "${dir}"/fauste-live-{16,32,48,64,128,256}.png "${dir}/fauste-live.ico"
echo "icons written to ${dir}"
