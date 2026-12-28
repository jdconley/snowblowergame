#!/bin/zsh
# make.sh <work dir>: cuts both previews and every screenshot from the recorded rounds.
# The work dir holds p82, p61 (iPhone) and t82, t61 (iPad) from record.sh, plus title-iphone.png,
# title-ipad.png and garage-ipad.png from `simctl io <id> screenshot --mask=ignored`.
# With v82, v61 and title-tall.png (iPhone held upright) it also cuts social.mp4 for TikTok, Reels and Shorts.
set -e
M=${0:a:h} W=${1:a}
export FONT=$M/../../App/Fonts/Overpass.ttf TOOLS=$W
swiftc -O $M/caps.swift -o $W/capsbin; swiftc -O $M/music.swift -o $W/musicbin; $W/musicbin $W/music.f32
# The crop loses the Dynamic Island, which simulator recordings paint in.
CROP=2390:1100:170:27 $M/cut.py $W p $W/title-iphone.png $W/preview-iphone.mp4 1920 886 82
$M/cut.py $W t $W/title-ipad.png $W/preview-ipad.mp4 1600 1200 88
CLAIM=100.25 CROP=2390:1099:170:27 $M/shots.py $W p $W/title-iphone.png - $M/../iphone 2622 1206 130
$M/shots.py $W t $W/title-ipad.png $W/garage-ipad.png $M/../ipad 2752 2064 170
if [[ -e $W/v82.mov ]]; then
  # Below the Dynamic Island, down to just above the Missions row on the title screen.
  ffmpeg -v error -y -i $W/title-tall.png -vf crop=1206:2144:0:160 $W/title-social.png
  CROP=1206:2144:0:160 $M/cut.py $W v $W/title-social.png $W/social.mp4 1080 1920 128
fi
