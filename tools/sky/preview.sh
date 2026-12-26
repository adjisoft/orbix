#!/bin/sh
# preview.sh out.png  planets as the game shows them: planet + shade + air + squashed ring
d=$(dirname "$0")/../../assets/src/sky; t=$(mktemp -d); i=0
one() { # planet tint ring angle
  convert -size 760x760 xc:'#05070c' "$t/bg.png"
  convert "$d/$1.png" "$d/shade.png" -composite "$t/p.png"
  convert "$d/air.png" -fill "$2" -colorize 100 -resize 614x614 "$t/a.png"
  o="$t/bg.png"
  if [ -n "$3" ]; then
    convert "$d/$3.png" -resize 1160x1160 -resize '100%x30%' "$t/r.png"
    convert "$t/r.png" -gravity north -crop '100%x50%+0+0' +repage "$t/r1.png"; convert "$t/r.png" -gravity south -crop '100%x50%+0+0' +repage "$t/r2.png"
    convert -size 1240x760 xc:'#05070c' -gravity center "$t/r.png" -composite "$t/p.png" -composite "$t/bg2.png"
    h=$(identify -format %h "$t/r2.png")
    convert "$t/bg2.png" -gravity north "$t/r2.png" -geometry +0+380 -composite PNG24:"$t/o$i.png"
  else
    convert "$t/bg.png" -gravity center "$t/p.png" -composite "$t/a.png" -composite PNG24:"$t/o$i.png"
  fi
  i=$((i+1)); }
one earth '#6fb4ff'; one mars '#e8a679'; one saturn '#e8d8b0' ring_saturn; one uranus '#a0e0e8' ring_uranus; one gas4 '#d0a080' ring_dust; one minnep1 '#90d0e8' ring_ice
montage "$t"/o?.png -background black -geometry 620x+4+4 -tile 3x "PNG24:$1"
