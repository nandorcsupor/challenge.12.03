#!/usr/bin/env bash
# PreToolUse hook for the test-author subagent only (registered in its frontmatter).
# It may read and search only the spec and the tests, and write only under tests/.
# The agent has no Bash on purpose: a command like `grep -r x .` prints src/ without naming it.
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
  Read | Grep | Glob)
    raw="$(field '.tool_input.file_path // .tool_input.path')"
    no_climb "$raw"
    case "$(rel "$raw")" in
      tests | tests/* | README.md | .private/brief.pdf) ;;
      *) deny "read and search only tests/, README.md and .private/brief.pdf" ;;
    esac
    # An absolute or climbing Glob pattern would leave the search path again.
    if [[ "$tool" == Glob ]]; then
      pattern="$(field .tool_input.pattern)"
      no_climb "$pattern"
      if [[ "$pattern" == /* ]]; then deny "use a pattern relative to the search path"; fi
    fi
    ;;
  Write | Edit)
    raw="$(field .tool_input.file_path)"
    no_climb "$raw"
    p="$(rel "$raw")"
    if [[ "$p" != tests/* ]]; then deny "write only under tests/"; fi
    ;;
  *) deny "the tool ${tool:-(none)} is not allowed" ;;
esac
exit 0
