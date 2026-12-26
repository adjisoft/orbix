#!/usr/bin/env bash
# Runs one heavy command at a time (compiling, large renders). Where systemd allows it, memory is capped at 3 GB.
#   ./scripts/queue.sh cargo test --release
CAP=(systemd-run --scope -q -p MemoryMax=3G -p CPUWeight=50)
"${CAP[@]}" true 2>/dev/null </dev/null || CAP=()
exec flock /tmp/orbix-queue.lock "${CAP[@]}" "$@"
