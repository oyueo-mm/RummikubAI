#!/bin/sh
# One worker of fleet.yml shares its weights and fetches those of the others, through the assets of a prerelease.
# Needs TAG, NAME, WORKER, WORKERS, GITHUB_REPOSITORY and GH_TOKEN. Assets that are missing or late are skipped.
mkdir -p peers up
cp value.bin "up/$NAME-$WORKER.bin"
if sh scripts/harness/seal.sh close "up/$NAME-$WORKER.bin"; then
  timeout 60 gh release upload "$TAG" "up/$NAME-$WORKER.bin" --clobber || echo "upload failed"
else echo "not shared: encryption failed"; fi
i=0
while [ "$i" -lt "$WORKERS" ]; do
  # Plain downloads do not count against the API limit of the workflow token. A failed one keeps no stale file.
  if [ "$i" != "$WORKER" ]; then
    curl -sfL --max-time 30 -o peers/new "https://github.com/$GITHUB_REPOSITORY/releases/download/$TAG/$NAME-$i.bin" && sh scripts/harness/seal.sh open peers/new && mv peers/new "peers/$i.bin" || rm -f "peers/$i.bin" peers/new
  fi
  i=$((i+1))
done
