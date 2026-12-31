# finish.sh film frames [x enc] : grade in 3 parts, add sound, encode master and a version under 10 MB. With enc it only encodes
# COVER=<picture> puts it in place of the first frame, because lists of videos show that one, and adds -cover to the names
S=$(cd "$(dirname "$0")" && pwd); export WORK=${WORK:-$S/../../../target/film}; mkdir -p "$WORK/tmp" "$WORK/site"; cd "$WORK"; n=$1; F=$2; a=$((F/3)); b=$((2*F/3)); case $n in studio) TOT=52.6; DB=5.5;; blackout) TOT=29; DB=5.5;; track) TOT=51.17; DB=5.5;; dark) TOT=30.25; DB=5.5;; esac
if [ "$4" != enc ]; then rm -rf post/$n; for r in 0-$a $a-$b $b-$F; do node $S/post.mjs $n $r & done; wait; fi
echo graded $(printf '%s\n' post/$n/*.jpg | wc -l)
ffmpeg -y -loglevel error -f f32le -ar 48000 -ac 1 -i cap/$n.f32 -af "volume=${DB}dB,alimiter=limit=0.76:attack=2:release=60:level=0,apad=whole_dur=$TOT,aresample=48000" -c:a pcm_s16le cap/$n-m.wav
P=post/$n; O=$n; if [ -n "$COVER" ]; then O=$n-cover; P=post/$O; rm -rf "$P"; mkdir -p "$P"; ln -s "$WORK/post/$n/"*.jpg "$P/"; rm "$P/0000.jpg"; ffmpeg -y -loglevel error -nostdin -i "$COVER" -vf scale=1920:1080:flags=lanczos -pix_fmt yuvj444p -q:v 1 "$P/0000.jpg"; fi
IN="-framerate 30 -i $P/%04d.jpg -i cap/$n-m.wav -t $TOT -map 0:v -map 1:a -pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv"
SC="scale=out_color_matrix=bt709:out_range=tv"
ffmpeg -y -loglevel error -nostdin $IN -vf "$SC,noise=c0s=5:c0f=t" -c:v libx264 -preset slow -crf 17 -maxrate 4400k -bufsize 8800k -c:a aac_at -b:a 192k -movflags +faststart site/grooveterm-$O.mp4 &
R=$(node -p "Math.floor(9.4e6*8/$TOT/1000-165)"); [ $R -gt 3500 ] && R=2650
(ffmpeg -y -loglevel error -nostdin $IN -vf "$SC" -c:v libx264 -preset slower -b:v ${R}k -pass 1 -passlogfile tmp/$O -an -f null /dev/null && ffmpeg -y -loglevel error -nostdin $IN -vf "$SC" -c:v libx264 -preset slower -b:v ${R}k -pass 2 -passlogfile tmp/$O -c:a aac_at -b:a 160k -movflags +faststart site/grooveterm-$O-readme.mp4) & wait
ls -l site/grooveterm-$O*.mp4
