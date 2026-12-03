#!/usr/bin/env bash
# PreToolUse hook for the test-author subagent only (registered in its frontmatter).
# It may not look at the implementation in src/, and it may write only under tests/.
# Best effort: it checks the paths and commands Claude names, which covers normal use.
set -uo pipefail

input="$(cat)"
tool="$(jq -r '.tool_name // empty' <<<"$input")"
root="${CLAUDE_PROJECT_DIR:-$(jq -r '.cwd // "."' <<<"$input")}"

deny() {
  echo "Blocked for test-author: $1" >&2
  exit 2
}

field() { jq -r "$1 // empty" <<<"$input"; }

# Returns the path relative to the repo root. Call it only after no_climb.
rel() {
  local p="$1"
  p="${p#"$root"/}"
  p="${p#./}"
  printf '%s' "$p"
}

no_climb() {
  if [[ "$1" == *..* ]]; then deny "paths with .. are not allowed"; fi
}

case "$tool" in
  Read)
    raw="$(field .tool_input.file_path)"
    no_climb "$raw"
    p="$(rel "$raw")"
    if [[ "$p" == src || "$p" == src/* ]]; then deny "the implementation in src/ is off limits"; fi
    ;;
  Grep | Glob)
    raw="$(field .tool_input.path)"
    if [[ -z "$raw" ]]; then deny "give a path inside tests/, .private/ or README.md"; fi
    no_climb "$raw"
    case "$(rel "$raw")" in
      tests | tests/* | .private | .private/* | README.md) ;;
      *) deny "search only tests/, .private/ or README.md" ;;
    esac
    ;;
  Write | Edit)
    raw="$(field .tool_input.file_path)"
    no_climb "$raw"
    p="$(rel "$raw")"
    if [[ "$p" != tests/* ]]; then deny "write only under tests/"; fi
    ;;
  Bash)
    cmd="$(field .tool_input.command)"
    if grep -Eq '(^|[^[:alnum:]_.-])src(/|[[:space:]]|$)' <<<"$cmd"; then
      deny "commands may not touch src/"
    fi
    ;;
esac
exit 0
