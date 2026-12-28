#!/bin/sh
# Linux machines outside GitHub (a trial VM of any cloud) join a running fleet.yml.
# They get no secret from us: a machine makes its own key pair and shows the public half at PORT/pub.
# Worker 0 locks the key of one training with it. That key comes from WEIGHTS_KEY (one way) and opens only the networks
# of that training, so a machine that is lost gives away nothing about other trainings.
#
# On the machine:   ID=0 HOURS=200 sh outside.sh join      (as root; nothing in it is secret)
#   Waits for trainings, takes part in each, serves its weights (locked) on PORT (8000), and switches the machine off
#   after HOURS. ID is its place in the list `outside` of fleet.json, which also pins the public key:
#   "outside": ["http://203.0.113.7:8000#<first 16 digits of the sha256 of pub>"]   (join prints it)
# On worker 0 of fleet.yml:  outside.sh invite | fetch | offer   (called by fleet.yml and fleet-sync.sh)
set -eu
REPO=${GITHUB_REPOSITORY:-oyueo-mm/RummikubAI}
WEB=${WEB:-https://github.com/$REPO/releases/download}
case $1 in invite|fetch|offer)
  [ "${#WEIGHTS_KEY}" -ge 32 ] || { echo "WEIGHTS_KEY is missing" >&2; exit 1; }
  OUTSIDE_KEY=$(printf 'outside %s' "$TAG" | openssl dgst -sha256 -hmac "$WEIGHTS_KEY" -r | cut -c1-64); export OUTSIDE_KEY ;;
esac
# The code after the lock covers the training and the kind of file, so that nothing old or foreign is averaged in.
mac() { { printf '%s\n' "$1"; cat "$2"; } | openssl dgst -sha256 -hmac "$OUTSIDE_KEY" -r | cut -c1-64; }
lock() { # LABEL IN OUT
  openssl enc -aes-256-cbc -pbkdf2 -iter 200000 -salt -pass env:OUTSIDE_KEY -in "$2" -out "$3.part"
  mac "$1" "$3.part" >> "$3.part"; mv "$3.part" "$3"
}
unlock() { # LABEL IN OUT
  n=$(($(wc -c < "$2") - 65)); [ "$n" -gt 0 ] || return 1
  head -c "$n" "$2" > "$3.part"
  [ "$(tail -c 65 "$2")" = "$(mac "$1" "$3.part")" ] || { rm -f "$3.part"; echo "$1: wrong code" >&2; return 1; }
  openssl enc -d -aes-256-cbc -pbkdf2 -iter 200000 -pass env:OUTSIDE_KEY -in "$3.part" -out "$3" && rm "$3.part"
}
invite_machines() { # each gets the key of this training once; one that comes later gets it at the next sync
  j=0
  for x in $OUTSIDE; do
    if [ -f "up/outside-key-$j" ]; then :
    elif curl -sfL --max-time 30 --max-filesize 5000 -o up/pub "${x%%#*}/pub" && [ "$(sha256sum up/pub | cut -c1-16)" = "${x##*#}" ]; then
      printf %s "$OUTSIDE_KEY" | openssl pkeyutl -encrypt -pubin -inkey up/pub -pkeyopt rsa_padding_mode:oaep -pkeyopt rsa_oaep_md:sha256 -out up/key
      cp up/key "up/outside-key-$j"; put "up/outside-key-$j" || rm -f "up/outside-key-$j"
    else echo "outside machine $j: not there, or another public key"; fi
    j=$((j+1))
  done
}
put() { timeout 60 gh release upload "$TAG" "$1" --clobber; }

case $1 in
invite) # the networks and settings of this training
  mkdir -p up; d=$(mktemp -d)
  git rev-parse HEAD > "$d/rev"; date +%s > "$d/start"; cp core/experiments/fleet.json "$d/"
  for f in $(jq -r '.init, .mid, .end, (.opp // "" | split(",")[]), (.guides // "" | split("+")[]) | select(. != null)' core/experiments/fleet.json | sort -u); do
    [ ! -f "$f" ] || { mkdir -p "$d/$(dirname "$f")"; cp "$f" "$d/$f"; }
  done
  tar -czf "$d.tgz" -C "$d" .; lock "$TAG start" "$d.tgz" up/outside-start.sealed; rm -r "$d" "$d.tgz"
  put up/outside-start.sealed
  invite_machines ;;
fetch)
  mkdir -p up; invite_machines
  i=$WORKERS
  for url in $OUTSIDE; do
    f="up/$NAME-$i.bin"
    if curl -sfL --max-time 30 --max-filesize 50000000 -o up/new "${url%%#*}/$TAG.sealed" && unlock "$TAG machine $((i - WORKERS))" up/new "$f" && [ "$(wc -c < "$f")" = "$(wc -c < value.bin)" ]; then
      sh scripts/harness/seal.sh close "$f"; put "$f" || true
    else # its last weights must not hold the others back
      echo "outside machine $((i - WORKERS)): nothing"; gh release delete-asset "$TAG" "$NAME-$i.bin" -y 2>/dev/null || true
    fi
    rm -f up/new "$f"; i=$((i+1))
  done ;;
offer) # the mean of everybody, in one file
  ./core/target/release/average up/mean value.bin $(ls peers/*.bin 2>/dev/null)
  lock "$TAG mean" up/mean up/outside-mean.sealed; rm up/mean; put up/outside-mean.sealed ;;
share) # on the machine, as SYNC of train: serve our weights and fetch the mean
  lock "$TAG machine $ID" value.bin "$SHARE/$TAG.sealed"
  rm -rf peers; mkdir peers
  if curl -sfL --max-time 60 -o mean.sealed "$WEB/$TAG/outside-mean.sealed" && unlock "$TAG mean" mean.sealed mean; then
    i=0; while [ "$i" -lt "$WORKERS" ]; do cp mean "peers/$i.bin"; i=$((i+1)); done # the mean stands for so many
  fi ;;
join)
  : "${ID:?}" "${HOURS:?}"
  export HOME="${HOME:-/root}" # start scripts of clouds may have none
  export ID PORT="${PORT:-8000}" PATH="$HOME/.cargo/bin:$PATH" WEB
  home=${OUTSIDE_HOME:-$HOME/outside}; export SHARE="$home/share"; mkdir -p "$SHARE"; cd "$home"
  end=$(($(date +%s) + HOURS * 3600))
  # The machine costs credit until it is off, whatever happens to this script.
  [ -n "${STAY_ON:-}" ] || shutdown -h "+$((HOURS * 60))"
  need=; for c in curl jq git openssl cc python3; do command -v $c >/dev/null || need=1; done
  [ -z "$need" ] || { apt-get update -q && apt-get install -yq curl jq git openssl build-essential python3; }
  command -v cargo >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  python3 -m http.server "$PORT" --directory "$SHARE" >/dev/null 2>&1 &
  server=$!; [ -f key ] || (umask 077; openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out key 2>/dev/null)
  openssl pkey -in key -pubout -out "$SHARE/pub"; echo "public key $(sha256sum "$SHARE/pub" | cut -c1-16)"
  trap 'kill $server 2>/dev/null || true' EXIT
  while [ "$(date +%s)" -lt "$end" ]; do
    # Newest first. A training that is over, or that did not invite us, is skipped.
    for TAG in ${TAGS:-$(curl -sf "https://api.github.com/repos/$REPO/releases?per_page=10" | jq -r '.[].tag_name | select(test("^fleet-[0-9]+$"))')}; do
      [ ! -e "done-$TAG" ] || continue
      export TAG
      curl -sfL --max-time 30 -o locked "$WEB/$TAG/outside-key-$ID" || continue
      OUTSIDE_KEY=$(openssl pkeyutl -decrypt -inkey key -pkeyopt rsa_padding_mode:oaep -pkeyopt rsa_oaep_md:sha256 -in locked) || continue
      export OUTSIDE_KEY
      curl -sfL --max-time 120 -o start.sealed "$WEB/$TAG/outside-start.sealed" || continue
      unlock "$TAG start" start.sealed start.tgz || continue
      rm -rf start; mkdir start; tar -xzf start.tgz -C start
      get() { jq -r ".$1 // \"${2:-}\"" "$home/start/fleet.json"; }
      late=$((($(date +%s) - $(cat start/start)) / 60)); minutes=$(get minutes)
      if [ $((minutes - late)) -lt "${LEFT:-5}" ]; then touch "done-$TAG"; continue; fi
      rm -rf repo
      git clone -q "${SOURCE:-https://github.com/$REPO}" repo && git -C repo checkout -q "$(cat start/rev)" || continue
      cp -r start/core repo/
      (cd repo/core && CARGO_TARGET_DIR="$home/target" RUSTFLAGS="-C target-cpu=native" cargo build --release --bin train) || continue
      # Join at the present state of the training, not at its beginning.
      init=$(get init -)
      if curl -sfL --max-time 60 -o mean.sealed "$WEB/$TAG/outside-mean.sealed" && unlock "$TAG mean" mean.sealed repo/joined.bin; then init=joined.bin; fi
      late=$((($(date +%s) - $(cat start/start)) / 60))
      cores=$(nproc); seed=$(($(get seed) + (1000 + ID) * 100000000 + late * 100000))
      echo "$TAG: joining $late minutes late with $cores threads"
      (cd repo && export T="$cores" LATE="$late" WORKERS="$(get workers)" LAMBDA="$(get lambda 0.6)" LR="$(get lr 0.001)" OPP="$(get opp -)" GUIDES="$(get guides -)" \
        MIX="$(get mix 0)" SAFE="$(get safe 0)" LOOK="$(get look 0)" REPLAY="$(get replay 6)" LR_END="$(get lr_end 0.1)" BRANCH="$(get branch 0)" MID="$(get mid -)" TIMES="$(get times 4)" STRAP="$(get strap 0)" DEEP="$(get deep 0)" END="$(get end -)" PROVE="$(get prove 0)" EPS="$(get eps 0.06)" \
        SYNC="sh $(cd .. && pwd)/repo/scripts/harness/outside.sh share" SYNC_MIN="$(get sync_minutes 6)" &&
        "$home/target/release/train" value.bin "$minutes" "$(get games 500)" "$init" "$seed" && sh scripts/harness/outside.sh share) || { rm -f "$SHARE/$TAG.sealed"; echo "$TAG: training ended early"; sleep 60; continue; }
      touch "done-$TAG"
    done
    [ -z "${ONCE:-}" ] || break
    sleep "${POLL:-180}"
  done ;;
*) echo "Usage: outside.sh join | invite | fetch | offer | share" >&2; exit 2 ;;
esac
