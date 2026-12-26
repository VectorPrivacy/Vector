#!/usr/bin/env bash
# setup.sh DIR TRIPLE...: readies DIR for release builds for those targets and prints the two
# variables they need, one KEY=value a line (as $GITHUB_ENV takes them). Cargo doesn't notice a
# new recording by itself: build into a fresh target folder.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
dir=$(cd "$1" && pwd)
shift
exe=
tools=$PATH
# Cargo is a Windows program there: it can't open a path spelled Git Bash's way.
path() { printf '%s' "$1"; }
if command -v cygpath >/dev/null; then
  exe=.exe
  path() { cygpath -m "$1"; }
  # Git Bash has a `link` of its own, which rustc would take for Microsoft's linker.
  tools=$(tr ':' '\n' <<< "$PATH" | grep -vE '^(/usr)?/bin/?$|/Git/usr/bin/?$' | paste -sd: -)
fi
host=$(rustc -vV | sed -n 's/^host: //p')
rustup component add llvm-tools >&2
PATH=$tools rustc --edition 2024 -O -o "$(path "$dir/names$exe")" "$(path "$here/names.rs")" >&2
for triple; do
  "$here/for-target.sh" "$triple" "$dir/$triple.profdata" >&2
  if [ "$triple" = "$host" ]; then cp "$dir/$triple.profdata" "$dir/host.profdata"; fi
done
echo "RUSTC_WRAPPER=$(path "$dir/names$exe")"
echo "VECTOR_PROFILES=$(path "$dir")"
