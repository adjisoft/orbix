#!/usr/bin/env bash
# Draws all ground pictures (about ten minutes on one core) and checks them. Split up so that other jobs get their turn.
set -e
cd "$(dirname "$0")"; Q=../../scripts/queue.sh
for g in "regolith basalt dust dunes" "salt ice snow lava" "rust gravel mud" "moss grass" "sand crystal ash"; do $Q python3 soils.py $g; done
$Q python3 overlays.py
$Q python3 nature.py
$Q python3 places.py
python3 verify.py
