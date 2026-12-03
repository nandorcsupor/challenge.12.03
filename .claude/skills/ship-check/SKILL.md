---
name: ship-check
description: Final pre-submission audit. Runs the scripted checks and a full spec audit, then returns a go or no-go list. Use when the user types /ship-check.
disable-model-invocation: true
---
1. Run `scripts/ship-check.sh` and read its output. Every FAIL line is a blocker.
2. Run the `spec-auditor` subagent on the whole program and wait for its report.
3. Read `README.md` and `AI_USAGE.md` as a reviewer who has never seen the project. List anything unclear, unproven or missing, in at most eight lines.
4. Answer with a go or no-go list: blockers first, then items worth fixing if time allows. Do not fix anything until I say which.
