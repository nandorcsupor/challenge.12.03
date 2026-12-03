---
name: review-gate
description: Runs the independent reviewer subagents on the current branch in parallel and merges their findings into one triage table. Use when the user types /review-gate before opening or merging a pull request.
disable-model-invocation: true
argument-hint: "[base ref, default main]"
---
## Changes on this branch

!`git diff --stat main...HEAD`

## Steps

1. The base ref is `$ARGUMENTS`; use `main` if that is empty. Read the full diff against it.
2. Start these subagents in parallel. Give each the base ref and a one-line summary of the change:
   - `rust-reviewer` on the diff.
   - `spec-auditor` on the whole program, focused on what the diff touches.
   - `architect`, only if the diff adds, removes or moves a module or a public type.
3. Wait for all of them. Do not fix anything yet.
4. Merge their findings into one table, most severe first, with the columns ID, severity, `file:line`, finding, evidence, proposed fix and source agent. Drop duplicates and mark findings that contradict each other.
5. Under the table, give your own view in at most five lines: which findings you would fix now, which you would reject, and why.
6. Stop and ask me which IDs to fix. Then fix only those, one commit per finding or small group, and run `scripts/gate.sh`.
