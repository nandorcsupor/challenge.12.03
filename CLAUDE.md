# payments-engine

A command-line payments engine. It streams a CSV of client transactions (deposit, withdrawal, dispute, resolve, chargeback), applies them to client accounts and prints the final balances as CSV.

## Scope and standard

This is a take-home exercise built to production standards. Correctness, safety, tests and error handling meet the bar of code that would run in production for years. Scope stays exactly what the brief asks: no extra features, no speculative abstractions, no infrastructure the brief does not need. Where the two pull apart, keep the standard and cut the scope.

## Commands

- Build: `cargo build`
- Run: `cargo run -- tests/fixtures/<case>.csv > /tmp/out.csv`
- Full gate, the same one CI runs: `scripts/gate.sh` (format check, clippy with warnings as errors, all tests)
- One test: `cargo test <test_name>`

## Sources of truth

- The brief is `.private/brief.pdf`. `.private/` is gitignored. Read the brief before planning anything.
- Never copy, quote or paraphrase the brief into tracked files, commit messages or branch names, and never name the company that wrote it. `scripts/check-forbidden-words.sh` blocks the listed words before every commit and push. It cannot spot copied text, so that part is on you.
- Design decisions live in the `Assumptions` table in `README.md`. Where the brief is silent, that table wins. If neither covers a case, stop and ask me.

## Interface contract

Scripts run the binary and read its output, so this contract does not change:

- One argument, the input path: `cargo run -- input.csv > output.csv`
- stdout carries only the output CSV: `client,available,held,total,locked`, amounts at four decimal places.
- Rejected rows, warnings and errors go to stderr.

## Rust rules

- Edition 2024 on stable. No `unsafe`.
- No `unwrap`, `expect`, `panic!`, slice or string indexing, floats or unchecked arithmetic outside tests. Clippy rejects these (`Cargo.toml`, `clippy.toml`), so the gate and CI fail; plain `cargo build` does not check them. If one is truly justified, use `#[expect(clippy::<lint>, reason = "...")]` and call it out in your summary.
- Money is the `Amount` newtype, and arithmetic on it goes through checked methods.
- The engine is pure: no I/O and no printing. Parsing and output live at the edges.
- Errors: `thiserror` enums for engine and parse errors, `anyhow` only in `main.rs`.
- Stream the input one row at a time. Never collect the whole file.
- Prefer plain functions and concrete types. Add a trait or a generic only when a second implementation exists.
- Comments explain why. Public items get a one-line doc comment.

## How we work

- Read `.private/PLAN.md` before starting work. Update it whenever a step is done, every time. Refresh its "Where we are" at the end of every turn.
- Plan before any change that touches more than one function, and wait for my go-ahead.
- Tests first: write the failing fixture or unit test, show it failing, then implement.
- Work on a branch per step, not on `main`: `/review-gate` compares the branch with `main`.
- One concern per commit. Before you call a step done, show the diff summary and the last lines of `scripts/gate.sh`.
- Leave nothing half-staged when you commit: the pre-commit gate checks the files on disk, not the staged version.
- Never change an expected-output fixture to make a test pass. If you think a fixture is wrong, stop and explain why.
- If the gate is red and you need a decision from me, ask with the question dialog. The Stop hook blocks ending the turn until the gate is green.
- Keep diffs minimal: no drive-by refactors, and no new dependency without asking.
- Reviews run through `/review-gate`. Do not start reviewer subagents on your own.
