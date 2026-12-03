#!/usr/bin/env bash
# UserPromptSubmit hook: append every prompt to a private, timestamped log.
# It writes nothing to stdout, because stdout here would be added to Claude's context.
set -uo pipefail

input="$(cat)"
log="${CLAUDE_PROJECT_DIR:-.}/.private/ai-log/prompts.md"
mkdir -p "$(dirname "$log")"
{
  printf '\n### %s · session %s\n\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    "$(jq -r '.session_id // "unknown"' <<<"$input" | cut -c1-8)"
  jq -r '.prompt // empty' <<<"$input"
} >>"$log"
exit 0
