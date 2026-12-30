# preview.sh film "bars" name cols : small stills at these bars on one sheet, pv/name.jpg in the work folder
#   sh preview.sh studio "2 5 16.5" test 3x1
S=$(cd "$(dirname "$0")" && pwd); export WORK=${WORK:-$S/../../../target/film}; mkdir -p "$WORK/pv"; cd "$WORK"; L=$(node -p 'const d=JSON.parse(require("fs").readFileSync("cap/'$1'.json"));"'"$2"'".split(" ").map(b=>Math.round((d.start+b*d.bar)*30)).join()')
rm -rf pv/$3; A=$(echo $L|tr , '\n'|awk 'NR%2'|paste -sd, -); B=$(echo $L|tr , '\n'|awk 'NR%2==0'|paste -sd, -)
for q in $A $B; do blender -b --python $S/film.py -- $1 0 1 1 ${5:-33} 24 $PWD/pv/$3 $q 2>&1 | grep -E "Error|line |DONE" & done; wait
ffmpeg -y -loglevel error -pattern_type glob -i "pv/$3/*.jpg" -vf "tile=$4:padding=4" -frames:v 1 pv/$3.jpg
