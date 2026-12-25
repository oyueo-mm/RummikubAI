#!/bin/sh
# Our default AI against programs written by other people. Usage: ROUND=4 bench/external/run.sh NAME...
# Needs: core built with `cargo build --release --bin versus`, the repositories below cloned into
# $EXT at the commits in README.md, python with numpy and rummikub-master's rust/ package, esbuild.
# Every round has its own seeds and agent, committed before it ran. Never reuse a round's seeds
# for another model; add a round. Checks and screening used 70000000-70059999.
set -e
cd "$(dirname "$0")/../../core"
EXT=${EXT:-/home/claude/ext} PY=${PY:-/home/claude/venv/bin/python} ESBUILD=${ESBUILD:-/home/claude/tools/node_modules/esbuild}
OUT=${OUT:-/tmp/versus}
case ${ROUND:-4} in
  1) agent=net:weights/value.bin base=71000000 ;;        # r2l60
  2) agent=safe:weights/value.bin:64:8 base=73000000 ;;  # r2l60 with the go-out check
  3) agent=safe:weights/value.bin:64:8 base=74000000 ;;  # r5half with the go-out check
  4) agent=safe:weights/value.bin:64:8:8 base=75000000 ;; # r6pool, also looks ahead once the bag is empty
  *) echo "unknown round" >&2; exit 1 ;;
esac
OUT=$OUT/round${ROUND:-4}; mkdir -p "$OUT"
# m5 multiplies matrices with numpy, whose threads fight with the games running side by side.
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
master="ext:$PY -I ../bench/external/rummikub_master.py $EXT/ngh3651_rummikub-master"
failed=
for name; do
  case $name in  # pairs of round 1, pairs of later rounds, seed offset
    hoarder99)   b="$master hoarder99";                          n="1500 1000 0" ;;
    tactician99) b="$master tactician99";                        n="1500 1000 100000" ;;
    tactician)   b="$master tactician";                          n="500 300 200000" ;;
    m5)          b="$master 'value:models/m5.npz?t=24&det=1'";   n="200 400 300000" ;;
    filiphalys02) b="ext:node ../bench/external/filiphalys02.mjs $EXT/filiphalys02_Rummikub-AI"; n="200 200 400000" ;;
    rummi-online) b="ext:node ../bench/external/rummi_online.mjs $EXT/roman-luraschi_rummikub extreme $ESBUILD"; n="200 200 500000" ;;
    # The same AIs with more threat worlds, options and candidates, or simulations, so that they think
    # at least as long as ours on average. filiphalys02 already does; the rule bots cannot use time.
    m5-time)     b="$master 'value:models/m5.npz?t=400&tk=24&n=96&det=1'"; n="400 400 900000" ;;
    rummi-online-time) b="ext:node ../bench/external/rummi_online.mjs $EXT/roman-luraschi_rummikub extreme $ESBUILD 192"; n="200 200 910000" ;;
    held-mixed)  b=held-mixed; n="1000 1000 600000" ;;
    held-late)   b=held-late;  n="1000 1000 700000" ;;
    held-big)    b=held-big;   n="1000 1000 800000" ;;
    *) echo "unknown: $name" >&2; exit 1 ;;
  esac
  set -- $n
  [ "${ROUND:-4}" = 1 ] && pairs=$1 || pairs=$2
  # A run that was cut off goes on after the games in its log. Two more tries, then the next name.
  try=1
  until target/release/versus "$agent" "$b" "$pairs" $((base + $3)) "$OUT/$name.jsonl" > "$OUT/$name.part"; do
    echo "$name stopped, try $try" >&2
    [ $try -lt 3 ] || { failed="$failed $name"; continue 2; }
    try=$((try + 1))
  done
  mv "$OUT/$name.part" "$OUT/$name.txt"; cat "$OUT/$name.txt"
done
[ -z "$failed" ] || { echo "not finished:$failed" >&2; exit 1; }
