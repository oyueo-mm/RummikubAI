#!/bin/sh
# Gets the files that the jobs of a measure.yml run wrote from the ends of their logs. Usage: unpack.sh RUN DIR
set -eu
repo=repos/oyueo-mm/RummikubAI/actions
mkdir -p "$2"
gh api "$repo/runs/$1/jobs?per_page=100" --jq '.jobs[]|select(.name!="plan" and .conclusion=="success")|.id' | while read -r id; do
  gh api "$repo/jobs/$id/logs" | sed 's/^[^ ]*Z //' | sed -n '/^PACKED$/,/^END$/p' | sed '1d;$d' | base64 -d | tar xJ -C "$2" --strip-components=1
done
ls -l "$2"
