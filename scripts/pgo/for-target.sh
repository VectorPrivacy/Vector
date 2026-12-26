#!/usr/bin/env bash
# for-target.sh TRIPLE OUT: the recording as a build for TRIPLE reads it (setup.sh readies a build).
# Needs the llvm-tools component of the toolchain that builds.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib=$(rustc --print sysroot)/lib/rustlib
bin=$lib/$(rustc -vV | sed -n 's/^host: //p')/bin
text=${2:-}.txt

# The standard library comes compiled, its crates tagged differently for every target, and generic
# code from it is named by those tags. One of another length would shift the rest of the name.
tags() {
  local rlib crate tag
  for rlib in "$lib/$1"/lib/lib*.rlib; do
    crate=$(basename "$rlib" | sed -E 's/^lib(.*)-[0-9a-f]+\.rlib$/\1/')
    tag=$("$bin/llvm-nm" "$rlib" 2>/dev/null | grep -oE "Cs[0-9A-Za-z]+_[0-9]+${crate}([^a-z_]|\$)" |
      grep -oE '^Cs[0-9A-Za-z]+_' | sort | uniq -c | sort -rn | awk 'NR == 1 { print $2 }' || true)
    [ -z "$tag" ] || echo "$crate $tag"
  done | LC_ALL=C sort -u
}

if [ "$1" = --tags ]; then
  tags x86_64-unknown-linux-gnu
  exit
fi
LC_ALL=C join "$here/std-tags.txt" <(tags "$1") |
  awk '$2 != $3 && length($2) == length($3) { print "s/" $2 "/" $3 "/g" }' > "$text.sed"
# A function private to its codegen unit is recorded under that unit's name, and another target
# may put it in another unit: listed under each, and as no unit's own.
gzip -dc "$here/vector.prof.gz" | sed -f "$text.sed" | awk '
  BEGIN { RS = ""; FS = "\n"; print ":ir" }
  /^:ir/ { next }
  {
    at = index($1, ";")
    if (!at) { print $0 "\n"; next }
    unit = substr($1, 1, at - 1); name = substr($1, at + 1); rest = substr($0, length($1) + 1)
    print name rest "\n"
    if (!match(unit, /-cgu\.[0-9]+$/)) { print $0 "\n"; next }
    crate = substr(unit, 1, RSTART + 4)
    for (i = 0; i < 16; i++) print crate sprintf("%02d", i) ";" name rest "\n"
    for (i = 0; i < 10; i++) print crate i ";" name rest "\n"
  }' > "$text"
"$bin/llvm-profdata" merge "$text" -o "$2"
rm -f "$text" "$text.sed"
echo "$2"
