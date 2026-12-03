# AI usage

I used AI tools throughout this exercise, as the brief allows. I approved every plan, made every design decision, and read every line before it was merged. This file says what each tool did, what I decided, what I rejected, and where the full transcripts are.

## Tools

- Claude Code in VS Code. TODO: model and effort settings used.
- The project setup in `CLAUDE.md` and `.claude/`: four subagents, three skills and the hooks described below.

## How I worked

1. Requirements. Claude read the brief and listed the requirements and the gaps. The `spec-auditor` subagent checked the list of decisions and found more gaps. I decided each gap; the decisions are the Assumptions table in `README.md`.
2. Plan. Claude proposed a plan for each step, and I approved or changed it before any code. The `architect` subagent reviewed the design while the program was still empty.
3. Tests first. The `test-author` subagent wrote the fixture cases for deposits and withdrawals from the brief and the Assumptions table, and a hook kept it out of `src/`. Claude recalculated the expected outputs with a separate script, `spec-auditor` checked them, and I signed them off before the engine was written. The five cases for quoted input are older. Claude wrote them itself, also while the program was still empty.
4. Small steps. Each step has its own branch with small commits, and I merge it myself.
5. Review. `/review-gate` runs `rust-reviewer` and `spec-auditor` in parallel, and `architect` as well when the structure changes. Then I read the diff myself and triage every finding.
6. Hardening. TODO: property tests, the large-input measurement, the final `/ship-check`.

## Guardrails the tools could not skip

- Clippy rejects `unwrap`, `expect`, `panic!`, indexing, floats and unchecked arithmetic outside tests (`Cargo.toml` and `clippy.toml`), and the gate fails on every finding.
- A Stop hook keeps Claude working until format, clippy and tests pass whenever Rust sources changed.
- A pre-commit hook runs the same gate, and CI runs it again on every push to `main`.
- Claude's edit tools have to ask me before they change an expected-output fixture or `Cargo.toml`.

## What I decided or wrote myself

- TODO: the decisions you made against or beyond the AI's suggestion.

## Suggestions I rejected

| Suggestion | Source | Why I rejected it |
| --- | --- | --- |
| Treat a closed stdout (`>&-`) as a failed write, because the program exits with 0 although nothing was written | `spec-auditor`, in three reviews | Rust opens `/dev/null` in place of a closed stdout when a program starts, so the write does succeed. A normal `> output.csv` never triggers it, and a workaround would cost more than it gives. |
| Delete the TODO line above the module map in `README.md`, because the map was already there | `architect` | The section was still a draft. Its TODO stays until the section is finished, and `scripts/ship-check.sh` fails as long as one is left. |
| Replace the fixture runner's own diff by printing the expected and the actual output below each other | `architect` | I had asked for a readable diff. It takes about 20 lines and puts the expected and the actual line of a client right below each other, so a wrong number is easy to spot. |
| Delete the unit test `books_the_largest_amount`, because the `amounts` fixture tests the same limit | `architect` | The limit is a rule about money, so both sides of it stay tested in the engine itself. The `rust-reviewer` counted the test as useful. |
| Recognise a byte order mark that arrives in pieces through a pipe | `spec-auditor` | The `csv` crate only looks for it in the first piece it reads. The program gets the path of a file, and there the mark arrives in one piece. Through such a pipe the run stops with an error and prints no balances, so nothing goes wrong silently. |

## Transcripts

The full transcripts, every prompt and every output including subagents, come with my submission email as `transcripts.zip`. They quote the brief, which the brief asks me not to commit, so they are not in this repository.
