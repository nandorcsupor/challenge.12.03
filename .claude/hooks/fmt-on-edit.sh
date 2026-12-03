#!/usr/bin/env bash
# PostToolUse hook: format a Rust file right after Claude edits it,
# so formatting never depends on the model remembering to do it.
set -uo pipefail

input="$(cat)"
file="$(jq -r '.tool_input.file_path // empty' <<<"$input")"
[[ "$file" == *.rs && -f "$file" ]] || exit 0

# rustfmt on the file itself also covers a new module that is not wired into main.rs yet.
# A syntax error mid-edit makes rustfmt fail; rust-analyzer reports that, so stay quiet here.
rustfmt --edition 2024 --quiet "$file" >/dev/null 2>&1 || true
exit 0
