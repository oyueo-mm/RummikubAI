#!/bin/sh
# Our default AI against programs written by other people. Usage: ROUND=9 bench/external/run.sh NAME...
# Needs: the weights (AGENTS.md), core built with `cargo build --release --bin versus`, the repositories below cloned into
# $EXT at the commits in README.md, python with numpy and rummikub-master's rust/ package, esbuild;
# for the opponents of round 5 also python with pydantic, torch and ortools.
# Round 10 needs setup_solvers.sh instead.
# LEFT~RIGHT@PAIRS@OFFSET plays two of the names below against each other (the Elo table, rounds 14 and 15).
# Every round has its own seeds and agent, committed before it ran. Never reuse a round's seeds
# for another model; add a round. Checks and screening used 70000000-70059999.
set -e
cd "$(dirname "$0")/../../core"
EXT=${EXT:-/home/claude/ext} PY=${PY:-/home/claude/venv/bin/python} ESBUILD=${ESBUILD:-/home/claude/tools/node_modules/esbuild}
OUT=${OUT:-/tmp/versus} TOOLS=${TOOLS:-/opt/versus/tools}
case ${ROUND:-9} in
  1) agent=net:weights/value.bin base=71000000 ;;        # r2l60
  2) agent=safe:weights/value.bin:64:8 base=73000000 ;;  # r2l60 with the go-out check
  3) agent=safe:weights/value.bin:64:8 base=74000000 ;;  # r5half with the go-out check
  4) agent=safe:weights/value.bin:64:8:8 base=75000000 ;; # r6pool, also looks ahead once the bag is empty
  5) agent=safe:weights/value.bin:64:8:8 base=76000000 ;; # the same as round 4, against AIs found later
  6) agent=safe:weights/value.bin:64:8:8 base=77000000 ;; # mean of r6pool, r10fleet and r14fleet, against the AIs of round 4
  7) agent=safe:weights/value.bin:64:8:8 base=78000000 ;; # the same as round 6, against the AIs of round 5
  8) agent=prove:weights/value.bin:5-2:300000:1000000:8000000 base=94000000 ;; # mean of ten networks and the prover of 0a5d50d, against the AIs of round 4 and the bots of this repository
  9) agent=prove:weights/value.bin:5-2:300000:1000000:8000000 base=95000000 ;; # the same as round 8, against the AIs of round 5
  10) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=96000000 ;; # the web AI of 30 December, evening, against one-turn solvers
  11) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=97000000 ;; # the same AI: only to choose the settings of strong:
  13) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=97100000 ;; # the second and last choice of settings
  12) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=97500000 ;; # the same AI against opponents made stronger
  14) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=98000000 ;; # the same AI; the outside AIs play each other, only to choose who meets whom
  15) agent=prove:weights/value.bin:5-2:300000:1000000:16000000 base=98100000 ;; # the games of the Elo table
  16) agent=ends:prove=1500000,extra=12000000,mix=3,by=5,most=3:0:prove:weights/value.bin:5-2:300000:1000000:16000000 base=99000000 ;; # the web AI of 31 December, against the opponents of round 8
  17) agent=ends:prove=1500000,extra=12000000,mix=3,by=5,most=3:0:prove:weights/value.bin:5-2:300000:1000000:16000000 base=100000000 ;; # the same, against the opponents of round 9
  0) agent=prove:weights/value.bin:5-2:300000:1000000:8000000 base=70050000 ;; # checks, with PAIRS=2
  *) echo "unknown round" >&2; exit 1 ;;
esac
OUT=$OUT/round${ROUND:-9}; mkdir -p "$OUT"
# m5 multiplies matrices with numpy, whose threads fight with the games running side by side.
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
master="ext:$PY -I ../bench/external/rummikub_master.py $EXT/ngh3651_rummikub-master"
marcos="ext:$PY -I ../bench/external/marcospt.py $EXT/MarcosPTProenca_rummikub"
bots="ext:node ../bench/external/table_bots.mjs"
solvers="ext:$TOOLS/solvers/bin/python -W ignore -I ../bench/external/move_solvers.py"
# Sets the program (b), its pairs and offset (n), and our agent for this opponent (quick).
look() {
  quick=
  case $1 in  # pairs of round 1, pairs of later rounds, seed offset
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
    # Found for round 5.
    adaptive-hoarder) b="$bots mwell45r $EXT/mwell45r_rummikub-strategy-lab AH"; n="1000 1000 0" ;;
    # Ours looks at 2 moves and proves nothing once the bag is empty, so that it thinks less than this bot.
    adaptive-hoarder-quick) b="$bots mwell45r $EXT/mwell45r_rummikub-strategy-lab AH"; n="200 200 900000"; quick=safe:weights/value.bin:64:8:2 ;;
    lab-hoarder) b="$bots mwell45r $EXT/mwell45r_rummikub-strategy-lab H"; n="200 200 100000" ;;
    lab-hybrid)  b="$bots mwell45r $EXT/mwell45r_rummikub-strategy-lab B"; n="200 200 200000" ;;
    marcos-saver) b="$marcos poupar_descarta";  n="200 200 300000" ;;
    marcos-net)  b="$marcos rede_curriculo";    n="200 200 400000" ;;
    marcos-pimc) b="$marcos pimc:4:5";          n="100 100 500000" ;;
    luvagu)      b="$bots luvagu $EXT/luvagu_rummikub-online 5"; n="200 200 610000" ;;
    kenequirosm) b="$bots kenequirosm $EXT/KeneQuirosM_Rummikub hard $ESBUILD"; n="200 200 620000" ;;
    monash)      b="ext:$PY -I ../bench/external/monash.py $EXT/MonashDeepNeuron_Rummikub-Simulation-with-RL"; n="100 100 630000" ;;
    # Solvers of one turn, for round 10 (setup_solvers.sh).
    gregorias)   b="$solvers gregorias $TOOLS/gregorias"; n="500 500 0" ;;
    ollie-tiles) b="$solvers ollie $EXT/Ollie-Hooper_RummikubSolver tiles"; n="500 500 10000" ;;
    ollie-value) b="$solvers ollie $EXT/Ollie-Hooper_RummikubSolver value"; n="500 500 20000" ;;
    rostskadat)  b="$solvers rostskadat $EXT/rostskadat_rummikub all-in"; n="200 200 30000" ;;
    # As long as its own default. How its turns ended goes to a file.
    nachogoro-long) b="$solvers nachogoro $EXT/nachogoro_RummySolver/bin/RummySolver 120 2>>$OUT/nachogoro-long.err"; n="200 200 50000" ;;
    # Adaptive Hoarder made stronger (core/src/rival.rs).
    strong:*)    b=$1; n="200 200 0"; [ "$ROUND" != 12 ] || n="1000 1000 0" ;;
    nachogoro)   b="$solvers nachogoro $EXT/nachogoro_RummySolver/bin/RummySolver 5 2>>$OUT/nachogoro.err"; n="50 50 40000" ;;
    # Names for the Elo table: our web AI, and the two opponents of round 12.
    web)         b=$agent; n="0 0 0" ;;
    rival-late)  b=strong:open=40,prove=1000000,extra=16000000; n="0 0 0" ;;
    rival-prove) b=strong:prove=1000000,extra=16000000; n="0 0 0" ;;
    # The bots of this repository.
    greedy)      b=greedy;  n="1000 1000 640000" ;;
    hoarder)     b=hoarder; n="1000 1000 650000" ;;
    patient)     b=patient; n="1000 1000 660000" ;;
    held-mixed)  b=held-mixed; n="1000 1000 600000" ;;
    held-late)   b=held-late;  n="1000 1000 700000" ;;
    held-big)    b=held-big;   n="1000 1000 800000" ;;
    *) echo "unknown: $1" >&2; exit 1 ;;
  esac
}
failed=
for name; do
  case $name in
    *~*@*@*)
      match=${name%%@*} rest=${name#*@}
      look "${match%~*}"; left=$b
      look "${match#*~}"; quick=$left n="0 ${rest%@*} ${rest#*@}" name=$match ;;
    *) look "$name" ;;
  esac
  set -- $n
  [ "${ROUND:-9}" = 1 ] && pairs=$1 || pairs=${PAIRS:-$2}
  # SHARD=2/10 plays the third tenth of the deals.
  [ -z "$SHARD" ] || { pairs=$((pairs / ${SHARD#*/})); set -- 0 0 $(($3 + pairs * ${SHARD%/*})); }
  # A run that was cut off goes on after the games in its log. Two more tries, then the next name.
  try=1
  until target/release/versus "${quick:-$agent}" "$b" "$pairs" $((base + $3)) "$OUT/$name.jsonl" > "$OUT/$name.part"; do
    echo "$name stopped, try $try" >&2
    [ $try -lt 3 ] || { failed="$failed $name"; continue 2; }
    try=$((try + 1))
  done
  mv "$OUT/$name.part" "$OUT/$name.txt"; cat "$OUT/$name.txt"
done
[ -z "$failed" ] || { echo "not finished:$failed" >&2; exit 1; }
