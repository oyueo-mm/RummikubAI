#!/bin/sh
# The weights in core/weights (shipped now and before) and core/pool (earlier training rounds) are stored encrypted (*.bin.enc). This writes the readable *.bin files next to them,
# which git ignores. Needs WEIGHTS_KEY. To store new weights: weights.sh close core/weights/NAME.bin
set -eu
cd "$(dirname "$0")/../.."
if [ "${1:-open}" = close ]; then
  shift
  for f; do cp "$f" "$f.enc"; sh scripts/harness/seal.sh close "$f.enc" || { rm -f "$f.enc"; exit 1; }; touch "$f"; done
  exit
fi
for f in core/weights/*.bin.enc core/pool/*.bin.enc; do
  [ -f "${f%.enc}" ] && [ ! "$f" -nt "${f%.enc}" ] && continue
  cp "$f" "${f%.enc}.part"; sh scripts/harness/seal.sh open "${f%.enc}.part" && mv "${f%.enc}.part" "${f%.enc}" || { rm -f "${f%.enc}.part"; exit 1; }
done
