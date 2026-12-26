#!/usr/bin/env bash
# Checks without a monitor: the rule tests and two picture tours, side by side. Needs xvfb.
#   ./scripts/check.sh [folder]   pictures go to folder/high and folder/low
#   ORBIX_SCENES=hole,super       only these scenes
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="$(mkdir -p "${1:-target/check}" && cd "${1:-target/check}" && pwd)"
./scripts/queue.sh cargo build -q -j2 --release --tests --bins --message-format short
SCENES="${ORBIX_SCENES:-$(sed -n '/^const STEPS/,/^];/p' src/tour.rs | grep -o '"[^"]*"' | tr -d '"' | paste -sd,)}"
IFS=, read -ra ALL <<< "$SCENES"
PIDS=()
tour() { # name quality size; split over two processes, because one full tour takes too long
  mkdir -p "$OUT/$1"; rm -f "$OUT/$1"/[0-9][0-9]-*.png
  local k n=${#ALL[@]}
  for k in 0 1; do
    local part=("${ALL[@]:k*n/2:(k+1)*n/2-k*n/2}"); [ ${#part[@]} -gt 0 ] || continue
    mkdir -p "$OUT/$1/data$k"; echo "$2" > "$OUT/$1/data$k/orbix.set"
    LP_NUM_THREADS=1 ORBIX_SCENES="$(IFS=,; echo "${part[*]}")" ORBIX_DIR="$OUT/$1/data$k" ORBIX_SIZE="$3" ORBIX_SHOTS="$OUT/$1" \
      timeout 540 xvfb-run -a -s "-screen 0 $3x24" target/release/orbix-desktop > "$OUT/$1/log$k" 2>&1 & PIDS+=("$!:$OUT/$1/log$k")
  done
}
cargo test -q --release --test rules > "$OUT/tests.log" 2>&1 & T=$!
tour high High 1600x720
tour low Low 1600x720
R=0
wait $T || R=1; tail -4 "$OUT/tests.log"
for p in "${PIDS[@]}"; do wait "${p%%:*}" || { R=1; echo "Tour failed:"; tail -5 "${p#*:}"; }; done
N=$(find "$OUT/high" "$OUT/low" -maxdepth 1 -name '[0-9][0-9]-*.png' | wc -l)
echo "$N pictures of $((2 * ${#ALL[@]})) scenes"
[ "$N" -eq $((2 * ${#ALL[@]})) ] || R=1
exit $R
