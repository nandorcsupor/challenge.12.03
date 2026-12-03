#!/usr/bin/env bash
# Fails when a word from .private/forbidden-words.txt (one per line) appears where
# the public repo would show it. The word list itself stays private and untracked.
# It finds listed words only. It cannot spot text copied from the brief.
#
#   --staged        everything the next commit will contain (pre-commit hook, the default)
#   --message FILE  a commit message (commit-msg hook)
#   --all           tracked files, the whole history and every branch name (pre-push hook)
#
# No pipefail: grep -q stops at the first match, which kills the git command feeding it,
# and pipefail would then turn that match into a pass.
set -u

root="$(git rev-parse --show-toplevel)"
list="$root/.private/forbidden-words.txt"

# Blank lines would match everything, so drop them.
patterns="$(mktemp)"
trap 'rm -f "$patterns"' EXIT
grep -v '^[[:space:]]*$' "$list" >"$patterns" 2>/dev/null
if [[ ! -s "$patterns" ]]; then
  echo "check-forbidden-words: $list is missing or empty, so nothing can be checked" >&2
  exit 1
fi

found=0
report() {
  echo "Forbidden word found in $1" >&2
  found=1
}

case "${1:---staged}" in
  --staged)
    # The index, not the diff: a diff also lists removed lines, so it would block the fix for a leak.
    git -C "$root" grep --cached -i -I -F -q -f "$patterns" && report "staged files"
    git -C "$root" ls-files | grep -i -F -q -f "$patterns" && report "file names"
    ;;
  --message)
    grep -i -F -q -f "$patterns" "${2:?commit message file required}" && report "the commit message"
    ;;
  --all)
    git -C "$root" grep -i -I -F -q -f "$patterns" && report "tracked files"
    git -C "$root" log --all --format='%B' | grep -i -F -q -f "$patterns" && report "commit messages"
    # A word that a later commit removed is still published with the history.
    git -C "$root" log --all -m -p --format= | grep -i -F -q -f "$patterns" && report "old versions of files"
    git -C "$root" for-each-ref --format='%(refname:short)' | grep -i -F -q -f "$patterns" && report "branch names"
    ;;
  *)
    echo "usage: $0 [--staged | --message FILE | --all]" >&2
    exit 64
    ;;
esac
exit "$found"
