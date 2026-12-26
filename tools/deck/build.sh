#!/usr/bin/env bash
# Draws everything in assets/src/deck (about two minutes, three processes), then `python3 tools/pack.py` embeds it.
set -e
cd "$(dirname "$0")"; export PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=1
python3 floors.py & a=$!; python3 props.py & b=$!; python3 folk.py; python3 gear.py; wait $a; wait $b
