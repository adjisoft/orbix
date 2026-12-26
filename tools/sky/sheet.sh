#!/bin/sh
# sheet.sh out.png size name...  contact sheet on a dark background
o=$1; s=$2; shift 2; d=$(dirname "$0")/../../assets/src/sky; l=""
for n in "$@"; do l="$l $d/$n.png"; done
montage $l -background '#0a0d14' -geometry "${s}x${s}+6+6" -tile "${COLS:-3}x" "PNG24:$o"
