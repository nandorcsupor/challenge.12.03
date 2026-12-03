#!/usr/bin/env bash
# SessionEnd hook: copy the session transcript, with its subagent transcripts,
# into .private/transcripts/raw/<session-id>/ so nothing is lost before submission.
set -uo pipefail

input="$(cat)"
src="$(jq -r '.transcript_path // empty' <<<"$input")"
src="${src/#\~/$HOME}"
sid="$(jq -r '.session_id // "unknown"' <<<"$input")"
[[ -n "$src" && -f "$src" ]] || exit 0

dest="${CLAUDE_PROJECT_DIR:-.}/.private/transcripts/raw/$sid"
mkdir -p "$dest"
cp -f "$src" "$dest/"
# Subagent transcripts live in a sibling folder named after the session.
if [[ -d "${src%.jsonl}" ]]; then
  cp -Rf "${src%.jsonl}/." "$dest/"
fi
exit 0
