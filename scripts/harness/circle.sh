#!/bin/sh
# Prepare the networks of core/experiments/circle.json for CircleCI: copies in core/circle, locked with CIRCLE_KEY.
# Usage: circle.sh NAME=FILE...   e.g. circle.sh new=core/pool/r21.bin web=core/weights/value.bin
# (the matches then name circle/new.bin and circle/web.bin). FILE is readable: run weights.sh first.
set -eu
[ "${#CIRCLE_KEY}" -ge 32 ] || { echo "CIRCLE_KEY is too short" >&2; exit 1; }
[ "$CIRCLE_KEY" != "${WEIGHTS_KEY:-}" ] || { echo "CIRCLE_KEY must not be WEIGHTS_KEY" >&2; exit 1; }
mkdir -p core/circle
for x; do
  to="core/circle/${x%%=*}.bin"
  cp "${x#*=}" "$to.part"
  if [ "$(head -c 8 "$to.part" | tr -d '\0')" = Salted__ ]; then rm "$to.part"; echo "${x#*=} is locked" >&2; exit 1; fi
  WEIGHTS_KEY="$CIRCLE_KEY" sh scripts/harness/seal.sh close "$to.part" || { rm -f "$to.part"; exit 1; }
  mv "$to.part" "$to"
done
