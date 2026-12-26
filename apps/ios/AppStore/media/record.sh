#!/bin/zsh
# record.sh <simulator id> <out dir> <name> <seed> <seconds>: films one self-played round, with its sound.
# Install a debug build on a fresh simulator first: a saved career changes how the round plays out.
set -e
D=$1 OUT=$2 N=$3 SEED=$4 SECS=$5 B=com.conleychaos.snowblower
mkdir -p $OUT
xcrun simctl terminate $D $B 2>/dev/null || true
xcrun simctl io $D recordVideo --codec h264 --force $OUT/$N.mov 2>$OUT/$N.rec & pid=$!
until grep -q started $OUT/$N.rec; do sleep 0.2; done
sleep 1.5
xcrun simctl launch $D $B -demo solo -seed $SEED -record $N -learned YES >/dev/null
sleep $SECS
kill -INT $pid; wait $pid || true
# A busy Mac can freeze the recording. The cuts would then show the wrong moments.
ffprobe -v error -select_streams v -show_entries packet=pts_time -of csv=p=0 $OUT/$N.mov | sort -n |
  awk '$1>12 && $1-p>2 {print "recording froze from", p, "to", $1; bad=1} {p=$1} END {exit bad}' || { echo "film $N again"; exit 1; }
xcrun simctl terminate $D $B
C=$(xcrun simctl get_app_container $D $B data)/Documents
cp $C/$N.f32 $C/$N.txt $OUT/
