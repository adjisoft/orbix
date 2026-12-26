#!/bin/sh
# Rebuild the fleet, one class at a time (about seven minutes in all; big ships carry pictures of small ones, so the order matters),
# then the turrets, then check everything.
set -e
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
for hull in drone fighter sloop freighter frigate destroyer cruiser battleship capital titan; do
    ../../scripts/queue.sh python3 make.py "$hull"
done
python3 turrets.py
python3 verify.py
