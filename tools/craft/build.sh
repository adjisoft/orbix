#!/bin/sh
# Rebuild every craft asset (about 40 s, two processes at a time), then check them.
set -e
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
python3 stations.py ring refinery & a=$!
python3 stations.py cylinder outpost
wait $a
python3 ships.py & a=$!
python3 objects.py
python3 icons.py
python3 appicon.py
wait $a
python3 verify.py
