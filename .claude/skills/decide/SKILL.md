---
name: decide
description: Lays out the options for one open design question, waits for the user's choice, and records it in the README assumptions table. Use when the user types /decide.
disable-model-invocation: true
argument-hint: "<the open question>"
---
Open question: $ARGUMENTS

1. Restate the question in one sentence. Name the gap in the brief in your own words; do not paste the brief.
2. Give two to four options. For each: what the program does, one example input with its output, the risk, and what a bank would most likely do.
3. Recommend one option in two sentences, then stop and wait for my choice. Do not choose for me.
4. After I answer, add or update the matching row in the `Assumptions` table in `README.md` (situation, decision, reason, one line each) and list the tests that must exist for it. Do not write code in this step.
