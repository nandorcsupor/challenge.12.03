#!/usr/bin/env bash
# Pre-submission checks a script can decide on its own. Run it from anywhere in the repo.
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
fail=0
step() { printf '\n== %s\n' "$1"; }
bad() {
  printf 'FAIL: %s\n' "$1"
  fail=1
}

step "Working tree is committed"
[[ -z "$(git -C "$root" status --porcelain)" ]] || bad "uncommitted changes; the checks below use the last commit"

step "A fresh clone builds and passes the gate"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
if git clone --quiet "$root" "$tmp/repo"; then
  (cd "$tmp/repo" && scripts/gate.sh) || bad "the gate fails in a fresh clone"
  (cd "$tmp/repo" && cargo build --release --quiet) || bad "the release build fails"
else
  bad "git clone failed"
fi

step "No forbidden words in tracked files, the history or branch names"
"$root/scripts/check-forbidden-words.sh" --all || bad "forbidden words found, or no word list to check against"

step "Private material stays private"
[[ -z "$(git -C "$root" ls-files .private)" ]] || bad ".private/ contains tracked files"
# Not brief.pdf: *.pdf is ignored everywhere, so it would pass without the .private/ rule.
git -C "$root" check-ignore -q .private/forbidden-words.txt || bad ".private/ is not ignored"

step "Docs are complete"
grep -q '^## Assumptions' "$root/README.md" || bad "README.md has no Assumptions section"
if grep -n -E 'TODO|TBD|FIXME' "$root/README.md" "$root/AI_USAGE.md"; then
  bad "placeholders left in the docs"
fi

if [[ $fail -eq 0 ]]; then
  printf '\nAll scripted checks passed.\n'
else
  printf '\nScripted checks failed.\n'
fi
exit "$fail"
