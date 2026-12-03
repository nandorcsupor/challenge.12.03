#!/usr/bin/env bash
# Stop hook: while Rust code or lint config differs from HEAD, Claude cannot end its turn
# until scripts/gate.sh passes. Exit code 2 sends the failure back to Claude.
# Claude Code ends the loop itself only after 8 blocks in a row with no tool call in between.
set -uo pipefail

input="$(cat)"
[[ "$(jq -r '.permission_mode // "default"' <<<"$input")" == "plan" ]] && exit 0

cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
# Escape hatch for a deliberate red step: touch .claude/gate.off (gitignored).
[[ -f .claude/gate.off ]] && exit 0

# Only gate turns that left Rust code, lint config or the manifest changed. CSV fixtures alone
# don't count, so a black-box case may be red until its feature is built.
[[ -z "$(git status --porcelain -- src 'tests/*.rs' clippy.toml Cargo.toml Cargo.lock 2>/dev/null)" ]] && exit 0

if ! out="$(scripts/gate.sh 2>&1)"; then
  {
    echo "The quality gate is red. Fix this before you finish:"
    tail -n 80 <<<"$out"
  } >&2
  exit 2
fi
exit 0
