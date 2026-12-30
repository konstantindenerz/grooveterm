#!/bin/sh
# Makes both films from nothing into target/film/site. Takes hours on the GPU and picks up where it stopped.
set -e
cd "$(dirname "$0")"
sh ../../../crates/web/build.sh > /dev/null
W=${WORK:-$PWD/../../../target/film}
[ -f "$W/cap/studio.f32" ] && [ -f "$W/cap/blackout.f32" ] || node perf.mjs all
bash run.sh blackout 0 805 blackout.log
bash finish.sh blackout 852
bash run.sh studio 42 1578 studio.log
bash finish.sh studio 1578
node pics.mjs && cp site/index.html "$W/site/"
