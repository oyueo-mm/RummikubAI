#!/bin/sh
# Encrypt or decrypt weight files in place, so that they can pass through this public repository.
# Usage: seal.sh close|open FILE...
# Needs WEIGHTS_KEY. Without it `close` fails, so that nothing is published in the clear by accident.
# `open` leaves files alone that are not encrypted, and fails on encrypted ones without the right key.
set -eu
mode=$1; shift
for f; do
  [ -f "$f" ] || continue
  sealed=0; [ "$(head -c 8 "$f" | tr -d '\0')" = Salted__ ] && sealed=1
  case $mode in
    close) [ $sealed = 0 ] || continue
      [ -n "${WEIGHTS_KEY:-}" ] || { echo "cannot encrypt $f: WEIGHTS_KEY is missing" >&2; exit 1; }
      openssl enc -aes-256-cbc -pbkdf2 -iter 200000 -salt -pass env:WEIGHTS_KEY -in "$f" -out "$f.tmp" ;;
    open) [ $sealed = 1 ] || continue
      [ -n "${WEIGHTS_KEY:-}" ] || { echo "$f is encrypted and WEIGHTS_KEY is missing" >&2; exit 1; }
      openssl enc -d -aes-256-cbc -pbkdf2 -iter 200000 -pass env:WEIGHTS_KEY -in "$f" -out "$f.tmp" || { rm -f "$f.tmp"; exit 1; } ;;
    *) echo "Usage: seal.sh close|open FILE..." >&2; exit 2 ;;
  esac
  mv "$f.tmp" "$f"
done
