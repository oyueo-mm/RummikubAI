#!/bin/sh
# RummySolver alone (part of setup_solvers.sh; versus.yml uses it too). Ubuntu 24.04, as root or with sudo.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=; [ "$(id -u)" = 0 ] || root=sudo
$root apt-get install -y -q libboost-program-options-dev libboost-filesystem-dev python3-venv cmake g++
[ -d "$TOOLS/solvers" ] || python3 -m venv "$TOOLS/solvers"
d=$EXT/nachogoro_RummySolver
git clone -q https://github.com/nachogoro/RummySolver "$d"; git -C "$d" -c advice.detachedHead=false checkout -q dd2d5de
python3 "$here/rummy_solver_patch.py" "$d"
cmake -S "$d" -B "$d/bin" -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="-include cstdint -include algorithm -include iterator"
make -C "$d/bin"
