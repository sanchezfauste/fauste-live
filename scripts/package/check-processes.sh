#!/usr/bin/env bash
# Checks a packaged application as it is installed: its engine goes on when
# the interface is killed, and starts another one (spec P3). A package may
# break it, for example one that removes its files when its first process ends.
#
#   scripts/package/check-processes.sh <command> [argument...]
#
# It makes no sound and uses a folder of its own.
set -euo pipefail
[ "$#" -gt 0 ] || { echo "usage: check-processes.sh <command> [argument...]" >&2; exit 2; }

home="$(mktemp -d)"
export FAUSTE_LIVE_HOME="${home}" FAUSTE_LIVE_BACKEND=null
command=("$@")
finish() {
  # Without this file the interface knows that the engine was closed, and
  # does not start another.
  rm -f "${home}/data/engine.json"
  local second engine
  for second in $(sed -n 's/.*started again pid=\([0-9]*\).*/\1/p' "${home}"/logs/engine* 2>/dev/null); do
    engine="$(ps -o ppid= -p "${second}" | tr -d ' ')"
    # The engine is the one that started it, and never the first process.
    if [ "${engine:-1}" -gt 1 ]; then kill "${engine}" 2>/dev/null || true; fi
    kill "${second}" 2>/dev/null || true
  done
  exec 3>&- || true
  rm -rf "${home}" 2>/dev/null || true
}
trap finish EXIT

# Waits until the log of the engine has <count> lines with <text>.
wait_for() {
  local text="$1" count="$2" found
  for _ in $(seq 100); do
    found="$(cat "${home}"/logs/engine* 2>/dev/null | grep -c "${text}" || true)"
    if [ "${found}" -ge "${count}" ]; then return 0; fi
    sleep 0.2
  done
  echo "the engine never said ${count} times: ${text}" >&2
  cat "${home}"/logs/* >&2 || true
  return 1
}

# Something that never ends as its input, so that it does not close.
mkfifo "${home}/input"
exec 3<>"${home}/input"
"${command[@]}" console <&3 >/dev/null 2>&1 &
interface=$!
wait_for "an interface is connected" 1
kill -9 "${interface}"
wait "${interface}" 2>/dev/null || true
wait_for "the interface is started again" 1
wait_for "an interface is connected" 2
echo "the engine goes on without its interface: ${command[*]}"
