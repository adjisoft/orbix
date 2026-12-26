#!/bin/sh
# Draw every sky picture at full quality, two processes at a time (about 16 minutes), then verify.
# One picture: python3 <script>.py <name>.  Fast draft: SKY_SS=1 python3 <script>.py <name>
cd "$(dirname "$0")" || exit 1
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
printf '%s\n' \
  "planets_inner.py mercury venus" "planets_inner.py earth" "planets_inner.py moon mars" \
  "planets_outer.py jupiter" "planets_outer.py saturn uranus neptune" "planets_outer.py io europa" "planets_outer.py ganymede callisto titan" "planets_outer.py triton pluto ceres" \
  "exoplanets.py rock1 rock2 rock3" "exoplanets.py desert1 desert2 lava1" "exoplanets.py lava2 ice1 ice2" "exoplanets.py ocean1 terra1" "exoplanets.py terra2 terra3" \
  "exoplanets.py gas1 gas2" "exoplanets.py gas3 gas4" "exoplanets.py hotjup1 minnep1 minnep2" \
  "rings_shade.py" "stars.py star_o star_b star_a star_f star_g" "stars.py star_k star_m star_l star_d corona" \
  "compact.py blackhole" "compact.py neutron comet asteroid1 asteroid2" "compact.py asteroid3 asteroid4 asteroid5 asteroid6" "backgrounds.py" "galaxy_top.py" |
  xargs -P 2 -I{} sh -c 'python3 {}' || exit 1
python3 verify.py
