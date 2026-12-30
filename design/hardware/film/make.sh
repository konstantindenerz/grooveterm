#!/bin/sh
# Makes films 3 (track) and 4 (dark) from nothing into target/film/site. Takes hours on the GPU and picks up where it
# stopped. Films 1 (studio) and 2 (blackout) show the panel as it was before: their scripts are in commit 5321f4a.
set -e
cd "$(dirname "$0")"
sh ../../../crates/web/build.sh > /dev/null
W=${WORK:-$PWD/../../../target/film}
for f in track dark; do [ -f "$W/cap/$f.f32" ] || node perf.mjs $f; done
ANCHOR=1 blender -b --python film.py -- track 0 1 1 100 8 "$W/tmp" > /dev/null
bash run.sh dark 0 874 dark.log
bash finish.sh dark 874
bash run.sh track 0 1535 track.log
bash finish.sh track 1535
