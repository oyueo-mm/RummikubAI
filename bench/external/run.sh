#!/bin/sh
# Our default AI against programs written by other people. Usage: bench/external/run.sh NAME...
# Needs: core built with `cargo build --release --bin versus`, the repositories below cloned into
# $EXT at the commits in README.md, python with numpy and rummikub-master's rust/ package, esbuild.
# PAIRS and SEED were fixed before the confirmation run; screening used 70000000-70059999 only.
set -e
cd "$(dirname "$0")/../../core"
EXT=${EXT:-/home/claude/ext} PY=${PY:-/home/claude/venv/bin/python} ESBUILD=${ESBUILD:-/home/claude/tools/node_modules/esbuild}
OUT=${OUT:-/tmp/versus}; mkdir -p "$OUT"
master="ext:$PY -I ../bench/external/rummikub_master.py $EXT/ngh3651_rummikub-master"
for name; do
  case $name in
    hoarder99)   b="$master hoarder99";                          pairs=1500 seed=71000000 ;;
    tactician99) b="$master tactician99";                        pairs=1500 seed=71100000 ;;
    tactician)   b="$master tactician";                          pairs=500  seed=71200000 ;;
    m5)          b="$master 'value:models/m5.npz?t=24&det=1'";   pairs=200  seed=71300000 ;;
    filiphalys02) b="ext:node ../bench/external/filiphalys02.mjs $EXT/filiphalys02_Rummikub-AI"; pairs=200 seed=71400000 ;;
    rummi-online) b="ext:node ../bench/external/rummi_online.mjs $EXT/roman-luraschi_rummikub extreme $ESBUILD"; pairs=200 seed=71500000 ;;
    *) echo "unknown: $name" >&2; exit 1 ;;
  esac
  target/release/versus "${A:-net:weights/value.bin}" "$b" $pairs $seed "$OUT/$name.jsonl" | tee "$OUT/$name.txt"
done
