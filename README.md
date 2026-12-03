# payments-engine

TODO: one paragraph on what the program does.

## Usage

```sh
cargo run -- input.csv > output.csv
```

TODO: input and output format in two lines; where rejected rows are reported.

## Design

TODO: the module map (one line per module) and the engine's state machine.

## Assumptions

These are the choices behind the program's behaviour where more than one answer would be reasonable.

Two kinds of rows change no balance, and both are reported on stderr:

- A **malformed** row does not fit the input format, such as a client ID that is not a number.
- A **declined** row fits the format but cannot be applied, such as a withdrawal above the available funds or a dispute for an unknown transaction.

| Situation | Decision | Reason |
| --- | --- | --- |
| A dispute names a withdrawal | Declined. Only deposits can be disputed. | The specification can be read as allowing it, with the amount moving from `available` to `held` as for a deposit. But a withdrawal has already taken that money out, so a chargeback would take it a second time: after a deposit of 10 and a withdrawal of 4, the client would be left with 2 instead of 6. |
| A disputed deposit has already been withdrawn | The dispute goes through and `available` goes negative. | Otherwise a client could escape a dispute by withdrawing first. The negative balance is what the client owes. |
| A deposit is disputed again after a resolve | Allowed. Only a chargeback is final. | Declining it would also decline the chargeback that may follow, and the account would show money that is gone. |
| A deposit is disputed while a dispute on it is open | Declined. | The same funds would be held twice. |
| A deposit is disputed after it was charged back | Declined, even though a locked account still takes other disputes. | The money has already been taken back. |
| A dispute names a deposit that was declined | Declined. | That money never came in, so there is nothing to hold. |
| A dispute, resolve or chargeback names a client who does not own the transaction | Declined. | One client must not be able to hold or reverse another client's money. |
| A dispute, resolve or chargeback carries an amount | The amount is ignored, even an unreadable one, with a warning on stderr. | The original deposit already sets the amount, and skipping the row could drop a real dispute. |
| A locked account receives more transactions | Deposits and withdrawals are declined. Disputes, resolves and chargebacks still apply. | The lock stops the client from moving money. Declining the rest would ignore later chargebacks and show money that is gone. |
| A client appears only in declined rows | Listed with zero balances. | A row that fits the format opens the account even if nothing can be applied to it. |
| A client appears only in malformed rows | Not listed. | Nothing in such a row can be trusted, including the client ID. |
| A deposit or withdrawal repeats a transaction ID | Declined. The first one stands. | A replayed row must not move money twice. |
| A deposit or withdrawal repeats the ID of an earlier deposit or withdrawal that did not go through | Declined if the earlier one was declined, accepted if it was malformed. | A declined withdrawal must not go through when it is replayed, but a corrected version of a malformed row should. |
| The amount of a deposit or withdrawal is missing, unreadable or written with more than four decimals | The row is malformed. Nothing is rounded. | Rounding would change money silently. |
| The amount of a deposit or withdrawal is zero, negative or above 10^15 | Declined. | A negative deposit would be a withdrawal in disguise, and zero moves nothing. The limit keeps every possible balance within what the decimal type holds exactly. |
| An amount is spelled in an unusual way | `.5`, `5.` and `+5` are accepted. `1_000` is malformed. | The first three can only mean one number. Exports do not write underscores, so `1_000` is more likely a damaged value than a real amount. |
| Amounts are stored and printed | As `rust_decimal` values, parsed with `from_str_exact` and printed with four decimals. | Floats cannot hold values like 0.1 exactly, so a valid withdrawal could be declined. Plain `from_str` rounds very long numbers. |
| The columns come in another order | Accepted. | They are read by name. |
| The header has a misspelled, missing, extra or repeated name, such as `Type` | The header is wrong, and the run stops. | The values could not be matched to columns safely. |
| A transaction type is unknown or not spelled exactly, such as `Deposit` | Malformed. | A mismatch is reported instead of guessed at. |
| Spaces, tabs or Windows line endings surround values or column names | Trimmed, also inside quotes. | They carry no meaning, and an untrimmed column name would not be recognised. |
| Values are in quotes | A matching pair of quotes is removed. An unclosed quote makes its own row malformed. | A file with every value quoted is valid CSV. An unclosed quote must not swallow the lines after it, which would also pull the rest of the file into memory. |
| A dispute, resolve or chargeback row leaves out the last comma | Accepted, as long as the missing value is the amount. | The amount would be empty anyway. |
| A row has more than four values | Malformed. | The usual cause is a comma inside the amount, and `1,000.50` would be booked as 1. |
| A row is not valid UTF-8 | Only that row is malformed. | The rows after it can still be read. |
| The file has blank lines | Skipped without a message, and not counted as rows. | They carry no data, and a stray one after the header should not look like a malformed row. |
| Some rows are malformed or declined | The run continues and the exit code is 0. | One bad row should not cost every other client their result. |
| The file is missing or completely empty, has the wrong header, cannot be read to the end, or has only malformed rows | Nothing is written to stdout, and the exit code is 1. | A partial or empty result would look like a complete one. |
| The file has only a header, or only declined rows | The output has its header, plus a line of zero balances for each client in a declined row. The exit code is 0. | The file was read correctly and there was nothing to apply. |
| The command line has no path or more than one, or the output cannot be written | An error on stderr, and the exit code is 1. | A script must be able to tell that there is no complete result. |

## Correctness

TODO: how the tests prove the behaviour (unit tests, fixture cases, property tests) and how the types prevent invalid states.

## Safety and robustness

TODO: no panics outside tests and how that is enforced; error handling; checked arithmetic.

## Efficiency

TODO: streaming, what is kept in memory and why, the measured time and peak memory on a generated 10-million-row file.

### Serving it over many concurrent TCP streams

TODO: the sharded single-writer design, backpressure, and the tx-ID uniqueness tradeoff.

## AI usage

See [AI_USAGE.md](AI_USAGE.md).
