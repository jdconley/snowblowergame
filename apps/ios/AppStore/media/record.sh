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
xcrun simctl terminate $D $B
C=$(xcrun simctl get_app_container $D $B data)/Documents
cp $C/$N.f32 $C/$N.txt $OUT/
