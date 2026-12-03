#!/usr/bin/env bash
# Fails when a word from .private/forbidden-words.txt (one per line) appears where
# the public repo would show it. The word list itself stays private and untracked.
#
#   --staged        staged changes (pre-commit hook, the default)
#   --message FILE  a commit message (commit-msg hook)
#   --all           tracked files, every commit message and every branch name
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
list="$root/.private/forbidden-words.txt"
if [[ ! -f "$list" ]]; then
  echo "check-forbidden-words: $list is missing, nothing checked" >&2
  exit 0
fi

# Blank lines would match everything, so drop them.
patterns="$(mktemp)"
trap 'rm -f "$patterns"' EXIT
grep -v '^[[:space:]]*$' "$list" >"$patterns" || true
[[ -s "$patterns" ]] || exit 0

found=0
report() {
  echo "Forbidden word found in $1" >&2
  found=1
}

case "${1:---staged}" in
  --staged)
    git -C "$root" diff --cached -U0 | grep -i -F -q -f "$patterns" && report "staged changes"
    ;;
  --message)
    grep -i -F -q -f "$patterns" "${2:?commit message file required}" && report "the commit message"
    ;;
  --all)
    git -C "$root" grep -i -I -F -q -f "$patterns" && report "tracked files"
    git -C "$root" log --all --format='%B' | grep -i -F -q -f "$patterns" && report "commit messages"
    git -C "$root" for-each-ref --format='%(refname:short)' | grep -i -F -q -f "$patterns" && report "branch names"
    ;;
  *)
    echo "usage: $0 [--staged | --message FILE | --all]" >&2
    exit 64
    ;;
esac
exit "$found"
