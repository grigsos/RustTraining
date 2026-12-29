#!/usr/bin/env bash
# Maintainer check, fully offline. Usage: ./check.sh [topic ...]
# For each topic: every solution passes, and every starter compiles but fails its tests.
set -uo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
if [ $# -eq 0 ]; then set -- $(ls topics); fi
bad=0
for t in "$@"; do
  exs=$(ls "topics/$t/tests" 2>/dev/null | sed -n 's/^\(ex[0-9]*\)\.rs$/\1/p')
  if [ -z "$exs" ]; then echo "SKIP  $t (no exercises yet)"; continue; fi
  if cargo test --offline -q -p "$t" --features solutions >/tmp/check-$$.log 2>&1; then echo "ok    $t: solutions pass"
  else echo "FAIL  $t: solutions"; tail -30 /tmp/check-$$.log; bad=1; fi
  if ! cargo test --offline -q -p "$t" --no-run >/tmp/check-$$.log 2>&1; then
    echo "FAIL  $t: starters do not compile"; tail -30 /tmp/check-$$.log; bad=1; continue; fi
  for e in $exs; do
    if cargo test --offline -q -p "$t" --test "$e" >/dev/null 2>&1; then echo "FAIL  $t/$e: starter already passes"; bad=1; fi
  done
  echo "ok    $t: $(echo $exs | wc -w | tr -d ' ') exercise(s) checked"
done
rm -f /tmp/check-$$.log
exit $bad
