#!/usr/bin/env bash
# Checks the book: links resolve, and Rust snippets compile and run.
# Usage: tools/check_book.sh [chapter file name without .md ...]   (default: all)
#
# Mark snippets that are not complete programs in the Markdown fence:
#   ```rust,compile_fail,E0382   must fail, with this error
#   ```rust,no_run               must compile, is not run (network, files)
#   ```rust,ignore               not checked (project files, pseudo code)
# Lines starting with `# ` are compiled but hidden from the reader.
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"   # rustup installs here
bad=0
python3 tools/check_links.py || bad=1
python3 tools/quick.py || bad=1
python3 tools/build_exercises.py --check || { echo "Run: python3 tools/build_exercises.py --write"; bad=1; }
flags=()
while IFS= read -r flag; do flags+=("$flag"); done < <(
  cargo build -q --message-format=json --manifest-path tools/snippet-deps/Cargo.toml | uv run --no-project -q --python 3.15 tools/dep_flags.py)
[ ${#flags[@]} -gt 0 ] || { echo "snippet-deps did not build"; exit 1; }
[ $# -eq 0 ] && set -- $(cd python-book/src && ls ch*.md | sed 's/\.md$//')
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
for c in "$@"; do
  if rustdoc --test --edition 2024 "${flags[@]}" "python-book/src/$c.md" >"$tmp/$c" 2>&1; then
    echo "ok    $c: $(awk '/^test result/{p+=$4; i+=$8} END{print p" passed, "i" ignored"}' "$tmp/$c")"
  else echo "FAIL  $c"; grep -E '^test .*FAILED|^error|^test result|^Test ' "$tmp/$c" | sort | uniq -c | head -40; bad=1; fi
done
exit $bad
