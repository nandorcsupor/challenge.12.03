#!/usr/bin/env bash
# Gathers every Claude Code session that ran in this repo (subagents included),
# renders each one to Markdown and zips raw plus rendered copies for the submission email.
# Output: .private/transcripts/{raw,md}/ and .private/transcripts.zip
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
out="$root/.private/transcripts"
mkdir -p "$out/raw" "$out/md"

# Each transcript records the directory it ran in; match on that.
while IFS= read -r f; do
  sid="$(basename "$f" .jsonl)"
  mkdir -p "$out/raw/$sid"
  cp -f "$f" "$out/raw/$sid/"
  if [[ -d "${f%.jsonl}" ]]; then
    cp -Rf "${f%.jsonl}/." "$out/raw/$sid/"
  fi
done < <(grep -l -F "\"cwd\":\"$root" "$HOME"/.claude/projects/*/*.jsonl 2>/dev/null || true)

python3 "$root/scripts/transcripts_to_md.py" "$out/raw" "$out/md"

rm -f "$root/.private/transcripts.zip"
(cd "$out" && python3 -m zipfile -c "$root/.private/transcripts.zip" raw md)
echo "Sessions: $(find "$out/raw" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')"
echo "Wrote $out/md/ and .private/transcripts.zip"
