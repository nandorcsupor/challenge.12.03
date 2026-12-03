#!/usr/bin/env bash
# The one quality gate. CI, the pre-commit hook and the Stop hook all run this script.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --all-targets --quiet -- -D warnings
cargo test --quiet
