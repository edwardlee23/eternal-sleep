#!/usr/bin/env bash
# Starts a built program for a moment, and fails unless it draws the game and saves.
#   .github/smoke.sh <program> <picture.png>
set -euo pipefail

folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
save=$folder/save.json
picture=$2
if command -v cygpath > /dev/null; then
  save=$(cygpath -w "$save")
fi

ETERNAL_SLEEP_SAVE=$save ETERNAL_SLEEP_SHOT=$picture "$1"

grep -q '"saved_at"' "$folder/save.json"
# One plain colour takes a few thousand bytes, the game some hundred thousand.
size=$(wc -c < "$picture" | tr -d ' ')
echo "$picture: $size bytes"
[ "$size" -gt 50000 ]
