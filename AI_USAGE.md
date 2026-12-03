# AI usage

I used AI tools throughout this exercise, as the brief allows. I planned the work, made every design decision, and read every line before it was merged. This file says what each tool did, what I decided, what I rejected, and where the full transcripts are.

## Tools

- Claude Code in VS Code. TODO: model and effort settings used.
- CodeRabbit, reviewing every pull request.
- The project setup in `CLAUDE.md` and `.claude/`: four subagents, three skills and the hooks described below.

## How I worked

1. Requirements. Claude read the brief and listed every requirement and every gap. I decided each gap; the decisions are the Assumptions table in `README.md`.
2. Plan. Each step started in plan mode. The `architect` subagent reviewed the plan before any code.
3. Tests first. The `test-author` subagent wrote black-box fixture cases from the brief and the Assumptions table without access to `src/`. Expected outputs can't change without my approval.
4. Small steps. One transition per pull request, each with its tests.
5. Review. `/review-gate` ran `rust-reviewer` and `spec-auditor` in parallel; CodeRabbit reviewed each pull request; then I read the diff myself and triaged every finding.
6. Hardening. TODO: property tests, the large-input measurement, the final `/ship-check`.

## Guardrails the tools could not skip

- Clippy rejects `unwrap`, `expect`, `panic!`, indexing, floats and unchecked arithmetic outside tests (`Cargo.toml` and `clippy.toml`), and the gate fails on every finding.
- A Stop hook keeps Claude working until format, clippy and tests pass whenever Rust sources changed.
- A pre-commit hook runs the same gate, and CI runs it again on every push.
- Expected-output fixtures and `Cargo.toml` can't change without my explicit approval.

## What I decided or wrote myself

- TODO: the decisions you made against or beyond the AI's suggestion.

## Suggestions I rejected

| Suggestion | Source | Why I rejected it |
| --- | --- | --- |
| TODO | TODO | TODO |

## Transcripts

The full transcripts, every prompt and every output including subagents, are in `transcripts.zip`, attached to my submission email. They quote the brief, which the brief asks me not to commit, so they are not in this repository.
