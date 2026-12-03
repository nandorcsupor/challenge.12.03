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
- Never copy, quote or paraphrase the brief into tracked files, commit messages or branch names, and never name the company that wrote it. `scripts/check-forbidden-words.sh` checks this before every commit.
- Design decisions live in the `Assumptions` table in `README.md`. Where the brief is silent, that table wins. If neither covers a case, stop and ask me.

## Interface contract

Automated graders run the binary, so this contract does not change:

- One argument, the input path: `cargo run -- input.csv > accounts.csv`
- stdout carries only the output CSV: `client,available,held,total,locked`, amounts at four decimal places.
- Rejected rows, warnings and errors go to stderr.

## Rust rules

- Edition 2024 on stable. No `unsafe`.
- No `unwrap`, `expect`, `panic!`, slice indexing, floats or unchecked arithmetic outside tests. `Cargo.toml` turns these into compile errors. If one is truly justified, use `#[expect(clippy::<lint>, reason = "...")]` and call it out in your summary.
- Money is the `Amount` newtype, and arithmetic on it goes through checked methods.
- The engine is pure: no I/O and no printing. Parsing and output live at the edges.
- Errors: `thiserror` enums for engine and parse errors, `anyhow` only in `main.rs`.
- Stream the input one row at a time. Never collect the whole file.
- Prefer plain functions and concrete types. Add a trait or a generic only when a second implementation exists.
- Comments explain why. Public items get a one-line doc comment.

## How we work

- Plan before any change that touches more than one function, and wait for my go-ahead.
- Tests first: write the failing fixture or unit test, show it failing, then implement.
- One concern per commit. Before you call a step done, show the diff summary and the last lines of `scripts/gate.sh`.
- Never change an expected-output fixture to make a test pass. If you think a fixture is wrong, stop and explain why.
- Keep diffs minimal: no drive-by refactors, and no new dependency without asking.
- Reviews run through `/review-gate`. Do not start reviewer subagents on your own.
