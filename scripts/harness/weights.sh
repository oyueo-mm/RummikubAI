#!/bin/sh
# The weights in core/weights (shipped now and before) and core/pool (earlier training rounds) are stored encrypted (*.bin.enc). This writes the readable *.bin files next to them,
# which git ignores. Needs WEIGHTS_KEY. To store new weights: weights.sh close core/weights/NAME.bin
# To lock every file with a new key: NEW_WEIGHTS_KEY=... weights.sh rekey (see SECURITY.md)
set -eu
cd "$(dirname "$0")/../.."
if [ "${1:-open}" = close ]; then
  shift
  for f; do cp "$f" "$f.enc"; sh scripts/harness/seal.sh close "$f.enc" || { rm -f "$f.enc"; exit 1; }; touch "$f"; done
  exit
fi
if [ "${1:-open}" = rekey ]; then
  [ "${#NEW_WEIGHTS_KEY}" -ge 32 ] || { echo "NEW_WEIGHTS_KEY is too short" >&2; exit 1; }
  new=$(mktemp -d); trap 'rm -rf "$new"' EXIT
  # Every file is locked again and compared before the first one is replaced, so a failure leaves all of them as they were.
  for f in core/weights/*.bin.enc core/pool/*.bin.enc; do
    n="$new/$(echo "$f" | tr / _)"; cp "$f" "$n"; sh scripts/harness/seal.sh open "$n"; cp "$n" "$n.back"
    WEIGHTS_KEY=$NEW_WEIGHTS_KEY sh scripts/harness/seal.sh close "$n.back"; cp "$n.back" "$n.sealed"
    WEIGHTS_KEY=$NEW_WEIGHTS_KEY sh scripts/harness/seal.sh open "$n.back"; cmp "$n" "$n.back"
  done
  for f in core/weights/*.bin.enc core/pool/*.bin.enc; do cp "$new/$(echo "$f" | tr / _).sealed" "$f"; done
  echo "All files are locked with the new key"; exit
fi
for f in core/weights/*.bin.enc core/pool/*.bin.enc; do
  [ -f "${f%.enc}" ] && [ ! "$f" -nt "${f%.enc}" ] && continue
  cp "$f" "${f%.enc}.part"; sh scripts/harness/seal.sh open "${f%.enc}.part" && mv "${f%.enc}.part" "${f%.enc}" || { rm -f "${f%.enc}.part"; exit 1; }
done
