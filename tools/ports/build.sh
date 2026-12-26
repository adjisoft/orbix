#!/bin/sh
# Rebuild assets/src/ports: stations one at a time through the queue (about a minute each), objects, icons; then check.
set -e
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
Q=../../scripts/queue.sh
for f in human augmented synthetic; do
    for m in ring cylinder outpost refinery; do $Q python3 "$PWD/stations.py" "${m}_$f"; done
done
for o in yard gate derelict; do $Q python3 "$PWD/objects.py" $o; done
python3 iconset.py
python3 verify.py
