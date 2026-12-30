#!/bin/sh
# The programs of other people at the commits of README.md, in $EXT, and what they need. Used by versus.yml.
set -eu
mkdir -p "$EXT" "$TOOLS"
while read -r repo commit; do
  d=$EXT/$(echo "$repo" | tr / _); git clone -q "https://github.com/$repo" "$d"; git -C "$d" -c advice.detachedHead=false checkout -q "$commit"
done <<L
ngh3651/rummikub-master b0fd779
filiphalys02/Rummikub-AI 1faae78
roman-luraschi/rummikub 3e5d3dc
mwell45r/rummikub-strategy-lab 6b2a4ed
MarcosPTProenca/rummikub 2f4eeda
luvagu/rummikub-online 0c1e1a2
KeneQuirosM/Rummikub 1adeede
MonashDeepNeuron/Rummikub-Simulation-with-RL 2e4ef23
L
python3 -m venv "$TOOLS/venv"
"$TOOLS/venv/bin/pip" -q install maturin==1.17.3 numpy==2.6.0 pydantic==2.14.4 torch==2.16.0 ortools==9.15.6755
(cd "$EXT/ngh3651_rummikub-master/rust" && PATH="$TOOLS/venv/bin:$PATH" VIRTUAL_ENV="$TOOLS/venv" maturin develop -q --release)
npm install --silent --no-audit --no-fund --prefix "$TOOLS" esbuild@0.28.2
