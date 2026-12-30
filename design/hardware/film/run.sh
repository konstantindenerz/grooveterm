# run.sh film from to log : renders what is missing, a fresh Blender every 80 frames, until nothing is missing
S=$(cd "$(dirname "$0")" && pwd); export WORK=${WORK:-$S/../../../target/film}; mkdir -p "$WORK"; cd "$WORK"; want=$(($3-$2)); t=0
while :; do have=0; for i in $(seq $2 $(($3-1))); do [ -f out/$1/$(printf %04d $i).png ] && have=$((have+1)); done
 [ $have -ge $want ] && { echo COMPLETE $1 $have; exit 0; }; t=$((t+1)); [ $t -gt 60 ] && { echo GAVE UP $1 $have; exit 1; }
 blender -b --python $S/film.py -- $1 $2 $3 1 100 16 $PWD/out/$1 >> $4 2>&1; done
