#!/usr/bin/env bash
# Draws all parts (or the ones named), one at a time, then packs the sheet.
# Only the long ones go through the queue; the others need less than 20 seconds each.
cd "$(dirname "$0")" || exit 1
export PEOPLE_CACHE=${PEOPLE_CACHE:-../../target/people-cache}
long=" waves long flow bob locs afro "
queue=""
for n in ${@:-$(python3 build.py)}; do
    if [[ $long == *" $n "* ]]; then queue="$queue $n"; continue; fi
    timeout 300 nice -n 5 python3 build.py "$n" || echo "FAILED $n"
done
if [ -n "$queue" ]; then ../../scripts/queue.sh timeout 600 python3 build.py $queue || echo "FAILED $queue"; fi
python3 pack.py
