#!/usr/bin/env bash
# Builds the committed state of the book into site/python-book-2026, for reading offline.
# Half-finished edits are left out. Does not touch site/python-book (the original edition).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
root=$PWD; tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
git archive HEAD python-book | tar -x -C "$tmp"
cd "$tmp/python-book" && mdbook build --dest-dir "$tmp/out" >"$tmp/log" 2>&1 || { cat "$tmp/log"; exit 1; }
mkdir -p "$root/site/python-book-2026"
rsync -a --delete "$tmp/out/" "$root/site/python-book-2026/"
echo "Built $(git -C "$root" log -1 --format=%h): open site/python-book-2026/index.html"
