#!/usr/bin/env bash
# Takes the screenshots of the README and the user guide from a scripted
# scene, in a virtual X server (Linux):
#
#   scripts/site/screenshots.sh [--only main] [--hold] [--lang <locale>] [--out <dir>]
#
#   --only main  only the README image (main-screen.png)
#   --lang       the interface language, a locale tag of crates/fl-app/locales
#                (default en-US)
#   --out        where the images go: <dir>/main-screen.png and <dir>/guide/*.png
#                (default docs/images, the committed English set)
#   --hold       open the show, then keep the application running until killed
#                (to look around: the display is printed)
#
# It builds the release binary and the demo example, which makes an invented
# show with its sounds in a scratch FAUSTE_LIVE_HOME, starts Xvfb on a free
# display and the application there with its silent device
# (FAUSTE_LIVE_BACKEND=null), waits until every sound is analysed, and
# captures. Nothing is ever played on a sound card.
#
# Needs Xvfb, xdotool, ImageMagick (import, convert, identify), pgrep, python3 and ffmpeg.
# The work folder is SHOTS_WORK (default target/screenshots). The show is in
# SHOTS_HOME (default /tmp/fauste-live-demo, so that no picture shows the
# folder of a person), and is replaced on every run.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
only=all
hold=false
lang=en-US
out=
while [[ $# -gt 0 ]]; do
    case $1 in
        --only) only=${2:?--only needs a name}; shift 2 ;;
        --hold) hold=true; shift ;;
        --lang) lang=${2:?--lang needs a locale}; shift 2 ;;
        --out) out=${2:?--out needs a folder}; shift 2 ;;
        *) echo "usage: screenshots.sh [--only main] [--hold] [--lang <locale>] [--out <dir>]" >&2; exit 2 ;;
    esac
done
case $only in all | main) ;; *) echo "screenshots.sh: unknown --only $only" >&2; exit 2 ;; esac
[[ -f $root/crates/fl-app/locales/$lang/main.ftl ]] \
    || { echo "screenshots.sh: unknown locale $lang (see crates/fl-app/locales)" >&2; exit 2; }
for tool in Xvfb xdotool import convert identify pgrep python3 ffmpeg; do
    command -v "$tool" >/dev/null || { echo "screenshots.sh: $tool is needed" >&2; exit 1; }
done

readonly WIDE=1440 TALL=860
work=${SHOTS_WORK:-$root/target/screenshots}
mkdir -p "$work"
work=$(cd "$work" && pwd)
home=${SHOTS_HOME:-/tmp/fauste-live-demo}
images=${out:-$root/docs/images}
mkdir -p "$images"
images=$(cd "$images" && pwd)
app=$root/target/release/fauste-live
log() { echo "screenshots.sh: $*" >&2; }
die() { log "$*"; exit 1; }

display=
xvfb_pid=
app_pid=
win=
buttons=
box=
left=0
top=0

# Everything runs on the virtual display, with the scratch folder and with no
# sound server within reach.
run() {
    env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET DISPLAY=":$display" \
        FAUSTE_LIVE_HOME="$home" FAUSTE_LIVE_BACKEND=null LIBGL_ALWAYS_SOFTWARE=1 \
        PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=fauste-none \
        JACK_NO_START_SERVER=1 "$@"
}

# The engine is another process, and it ends only when it is asked to.
stop_app() {
    [[ -n $app_pid ]] || return 0
    run timeout 20 "$app" console <<<quit >/dev/null 2>&1 || true
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
    app_pid=
    # With something sounding it does not end by itself. Only that of the
    # scratch folder is ever killed.
    local engine
    for engine in $(pgrep -f 'fauste-live engine'); do
        if grep -qxzF "FAUSTE_LIVE_HOME=$home" "/proc/$engine/environ" 2>/dev/null; then
            kill "$engine" 2>/dev/null || true
        fi
    done
}

cleanup() {
    set +e
    stop_app
    [[ -n $xvfb_pid ]] && kill "$xvfb_pid" 2>/dev/null
}
trap cleanup EXIT
trap 'exit 130' INT TERM

wait_for() {
    local end=$((SECONDS + $1))
    shift
    until "$@" >/dev/null 2>&1; do
        [[ $SECONDS -ge $end ]] && return 1
        sleep 0.25
    done
}

free_display() {
    local n
    for n in $(seq 77 140); do
        [[ -e /tmp/.X11-unix/X$n || -e /tmp/.X$n-lock ]] || { echo "$n"; return; }
    done
    return 1
}

# The projection is another window with the same name, black while it shows
# nothing, so the main one is that of its own process.
window_id() {
    local pid
    pid=$(pgrep -P "$app_pid" -f "$app") || return 1
    run xdotool search --all --pid "$pid" --name '^Fauste Live' 2>/dev/null | tail -n1 | grep .
}

# The pointer moves first and rests, so that the window sees it before the press.
click() {
    run xdotool mousemove "$1" "$2"
    sleep 0.3
    run xdotool click "${3:-1}"
    sleep 0.8
}
# Out of the way: no tooltips.
park() { run xdotool mousemove 1437 857; sleep 0.4; }

# capture <file> [WxH+X+Y]: the window, or a part of it. A palette keeps the
# file small, and the window looks the same.
capture() {
    local file=$images/$1 raw=$work/raw.png
    mkdir -p "$(dirname "$file")"
    run import -window root "$raw"
    convert "$raw" -crop "${2:-${WIDE}x$TALL+0+0}" +repage -strip -dither None \
        -colors 256 "PNG8:$file"
    log "$1 ($(du -k "$file" | cut -f1) KB)"
}

# The box of the window or the menu that covers an empty point, also as the
# corner. Its size depends on the language, so it is looked for.
window() {
    local raw=$work/window.png
    run import -window root "$raw"
    box=$(python3 "$root/scripts/site/window_box.py" "$raw" "$@") || die "no window at $1,$2"
    IFS='x+' read -r _ _ left top <<<"$box"
}

# capture_window <file> <x> <y> <radius>
capture_window() {
    window "${@:2}"
    capture "$1" "$box"
}

# The centres of the buttons at the right end of the bar, which move with the
# language: the last five are the check, the mixer, the outputs, the panel and
# the settings. The first row with long runs of another colour is their border.
bar_buttons() {
    local raw=$work/bar.png
    run import -window root "$raw"
    convert "$raw" -crop 1020x16+420+0 +repage -depth 8 txt:- | python3 -c '
import re, sys
rows = {}
for line in sys.stdin:
    m = re.match(r"(\d+),(\d+):.*(#[0-9A-Fa-f]{6})", line)
    if m:
        rows.setdefault(int(m[2]), []).append(m[3])
for y in sorted(rows):
    row, runs, start = rows[y], [], None
    bar = row[0]
    for x, colour in enumerate(row + [bar]):
        if colour != bar and start is None:
            start = x
        elif colour == bar and start is not None:
            if x - start >= 20:
                runs.append((start + x) // 2 + 420)
            start = None
    if len(runs) >= 5:
        print(*runs[-5:])
        break
'
}

painted() {
    buttons=$(bar_buttons)
    [[ -n $buttons ]]
}

# labels <x0> <x1> <y0> <y1>: the centres of the labels on a strip of the
# window. Its most common colour is the background, and what is less than 14
# pixels apart is one label.
labels() {
    local raw=$work/strip.png
    run import -window root "$raw"
    convert "$raw" -crop "$(($2 - $1))x$(($4 - $3))+$1+$3" +repage -depth 8 txt:- | python3 -c '
import re, sys
from collections import Counter
columns = {}
for line in sys.stdin:
    m = re.match(r"(\d+),(\d+):.*(#[0-9A-Fa-f]{6})", line)
    if m:
        columns.setdefault(int(m[1]), []).append(m[3])
ground = Counter(c for column in columns.values() for c in column).most_common(1)[0][0]
found = []
for x in sorted(columns):
    if all(c == ground for c in columns[x]):
        continue
    if found and x - found[-1][1] < 14:
        found[-1][1] = x
    else:
        found.append([x, x])
print(*[int(sys.argv[1]) + (a + b) // 2 for a, b in found])
' "$1"
}

# Whether the window of the projection is there: it would cover the main one.
projecting() { [[ $(run xdotool search --onlyvisible --name '^Fauste Live' | wc -l) -ge 2 ]]; }

# Whether every sound of the show was analysed: its waveform is kept.
analysed() {
    local sounds kept
    sounds=$(find "$home/audio" -name '*.wav' | wc -l)
    kept=$(find "$home/data/analysis" -type f | wc -l)
    [[ $kept -ge $sounds ]]
}

write_home() {
    # Only a folder that this script made is ever replaced.
    if [[ -e $home && ! -e $home/.screenshots-home ]]; then
        die "$home was not made by this script; refusing to replace it"
    fi
    rm -rf "$home"
    mkdir -p "$home"
    touch "$home/.screenshots-home"
    "$root/target/release/examples/demo" "$home" "$lang"
}

start_app() {
    display=$(free_display) || die "no free display"
    Xvfb ":$display" -screen 0 "${WIDE}x${TALL}x24" -nolisten tcp >/dev/null 2>&1 &
    xvfb_pid=$!
    wait_for 10 run xdotool getdisplaygeometry || die "Xvfb did not start"
    run "$app" >"$work/app.out" 2>&1 &
    app_pid=$!
    if ! wait_for 30 window_id; then
        # What it said and what runs, as in CI nothing else is left of it.
        kill -0 "$app_pid" 2>/dev/null && log "the application still runs" || log "the application ended"
        sed 's/^/app.out: /' "$work/app.out" >&2
        ps -eo pid,ppid,etimes,stat,args | grep 'release/[f]auste-live' | cut -c1-160 >&2 || true
        die "no window"
    fi
    win=$(window_id)
    run xdotool windowmove "$win" 0 0 windowsize "$win" "$WIDE" "$TALL"
    wait_for 30 projecting || die "the projection did not open"
    run xdotool windowraise "$win"
    wait_for 90 analysed || die "the sounds were not analysed"
    wait_for 30 painted || die "no buttons in the bar"
    sleep 3
}

log "building"
(cd "$root" && cargo build -q --release -p fl-app --bin fauste-live --example demo)
write_home
start_app
if $hold; then
    log "display :$display, folder $home; stop it with Ctrl+C"
    wait "$app_pid"
    exit
fi

# ------------------------------------------------------------------ scene
# The rows of the list are 34 points high, in the order of the demo.
row() { echo $((270 + 34 * $1)); }
read -r check mixer _ panel settings <<<"$buttons"

# The forest on the screen, the overture, and the rain that waits. What moves
# with time comes first, before the rain starts.
click 140 120
sleep 3
park
capture main-screen.png
[[ $only == main ]] && exit 0
capture guide/panel.png 438x352+645+224
capture guide/sounding.png 335x368+1094+224
click "$panel" 19
park
capture guide/list.png 1071x556+12+224
click "$mixer" 19
park
capture_window guide/mixer.png 700 330 6
click "$mixer" 19

# The details of a cue at the side, its menu, and those of other kinds.
readonly DETAILS=352x586+731+224
details() {
    click 400 "$(row "$2")"
    sleep 1
    park
    capture "guide/$1.png" "$DETAILS"
}
details details 6
click 400 "$(row 6)" 3
park
capture_window guide/cue-menu.png 402 "$(($(row 6) + 3))" 2
run xdotool key Escape
sleep 0.5

# Its window: the part, and then the level and the outputs.
click 791 284
sleep 1
park
capture_window guide/cue-window.png 500 700 6
read -r _ levels _ < <(labels 24 690 282 297) || die "no pages in the window of the cue"
click "$levels" 289
park
capture_window guide/cue-outputs.png 500 700 6
click 653 251

details group 7
details fade 10
details picture 4
# The first scene folds, and the last cue is seen.
click 100 "$(row 0)"
details message 12
click 100 "$(row 0)"

# A button of the panel.
click 1049 251
click "$panel" 19
click 700 342 3
click 730 360
sleep 1
# What is only of a button is under the rest.
run xdotool mousemove 250 720 click --repeat 12 5
sleep 0.5
park
capture_window guide/panel-button.png 250 700 6
click "$panel" 19

# The settings: each section in its place of the list.
click "$settings" 19
section() {
    click 200 $((289 + 29 * $2))
    park
    capture_window "guide/$1.png" 200 700 6
}
section outputs 0
section settings 2
section matching 5
section projection 6
section keys 7
section destinations 8
click "$settings" 19

# The check, with something to say: an output that is muted.
click "$mixer" 19
park
window 700 330 6
click $((left + 60)) $((top + 451))
click "$mixer" 19
click "$check" 19
sleep 2
park
capture_window guide/check.png 600 600 6
