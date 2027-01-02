#!/bin/sh
# run-old.sh TAGDIR OUTDIR FRIENDS PER_CHAT
set -e
H=/home/user/up/harness
python3 $H/up.py gen "$2" "$3"
cd /home/user/up/$1/crates
for step in seed community; do UP_DIR="$2" UP_STEP=$step UP_PER_CHAT=$4 cargo test -q -p vector-core --test upgrade_seed 2>&1 | grep -E "test result|panicked|^error" -A5; done
python3 $H/up.py extra "$2"
UP_DIR="$2" UP_STEP=enable cargo test -q -p vector-core --test upgrade_seed 2>&1 | grep -E "test result|panicked|^error" -A5
