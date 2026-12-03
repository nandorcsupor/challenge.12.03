# AI usage

## Tools

- Claude Code in VS Code.
- The project setup in `CLAUDE.md` and `.claude/`: four subagents, three skills and the hooks described below.

## How I worked

1. Requirements. Claude read the brief and listed the requirements and the gaps. The `spec-auditor` subagent checked the list of decisions and found more gaps. I decided each gap; the decisions are the Assumptions table in `README.md`.
2. Plan. Claude proposed a plan for each step, and I approved or changed it before any code. The `architect` subagent reviewed the design while the program was still empty.
3. Tests first. The `test-author` subagent wrote the fixture cases for deposits and withdrawals from the brief and the Assumptions table, and a hook kept it out of `src/`. Claude recalculated the expected outputs with a separate script, `spec-auditor` checked them, and I signed them off before the engine was written. The five cases for quoted input are older. Claude wrote them itself, also while the program was still empty.
4. Small steps. Each step has its own branch with small commits, and I merge it myself.
5. Review. `/review-gate` runs `rust-reviewer` and `spec-auditor` in parallel, and `architect` as well when the structure changes. Then I read the diff myself and triage every finding.

## Guardrails the tools could not skip

- Clippy rejects `unwrap`, `expect`, `panic!`, indexing, floats and unchecked arithmetic outside tests (`Cargo.toml` and `clippy.toml`), and the gate fails on every finding.
- A Stop hook keeps Claude working until format, clippy and tests pass whenever Rust sources changed.
- A pre-commit hook runs the same gate, and CI runs it again on every push to `main`.
- Claude's edit tools have to ask me before they change an expected-output fixture or `Cargo.toml`.

## Transcripts

The full transcripts, every prompt and every output including subagents, come with my submission email as `transcripts.zip`. They quote the brief, which the brief asks me not to commit, so they are not in this repository.
