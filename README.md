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

- A **malformed** row has a value the program cannot use, such as a client ID that is not a number.
- A **declined** row is valid but cannot be applied, such as a withdrawal above the available funds or a dispute for an unknown transaction.

| Situation | Decision | Reason |
| --- | --- | --- |
| A dispute names a withdrawal | Declined. Only deposits can be disputed. | Holding funds for a withdrawal would take the money from the client a second time. |
| A disputed deposit has already been withdrawn | The dispute goes through and `available` goes negative. | Otherwise a client could escape a dispute by withdrawing first. The negative balance is what the client owes. |
| A deposit is disputed again after a resolve | Allowed. Only a chargeback is final. | Declining it would also decline the chargeback that may follow, and the account would show money that is gone. |
| A deposit is disputed while a dispute on it is open | Declined. | The same funds would be held twice. |
| A deposit is disputed after it was charged back | Declined, even though a locked account still takes other disputes. | The money has already been taken back. |
| A dispute, resolve or chargeback names a client who does not own the transaction | Declined. | One client must not be able to hold or reverse another client's money. |
| A dispute, resolve or chargeback carries an amount | The amount is ignored, even an unreadable one, with a warning on stderr. | The original deposit already sets the amount, and skipping the row could drop a real dispute. |
| A locked account receives more transactions | Deposits and withdrawals are declined. Disputes, resolves and chargebacks still apply. | The lock stops the client from moving money. Declining the rest would ignore later chargebacks and show money that is gone. |
| A client appears only in declined rows | Listed with zero balances. | A valid row opens the account even if nothing can be applied to it. |
| A client appears only in malformed rows | Not listed. | Nothing in such a row can be trusted, including the client ID. |
| A deposit or withdrawal repeats a transaction ID | Declined. The first one stands. | A replayed row must not move money twice. |
| A deposit or withdrawal repeats the ID of an earlier deposit or withdrawal that did not go through | Declined if the earlier one was declined, accepted if it was malformed. | A declined withdrawal must not go through when it is replayed, but a corrected version of a malformed row should. |
| The amount of a deposit or withdrawal is missing, zero, negative, above 10^15 or written with more than four decimals | The row is malformed. Nothing is rounded. | Rounding would change money silently. The limit keeps every possible balance within what the decimal type holds exactly. |
| Amounts are stored and printed | As `rust_decimal` values, parsed with `from_str_exact` and printed with four decimals. | Floats cannot hold values like 0.1 exactly, so a valid withdrawal could be declined. Plain `from_str` rounds very long numbers. |
| Spaces, tabs or Windows line endings surround values or column names | Trimmed, also inside quotes. | They carry no meaning, and an untrimmed column name would not be recognised. |
| Values are in quotes | A matching pair of quotes is removed. An unclosed quote makes its own row malformed. | A file with every value quoted is valid CSV. An unclosed quote must not swallow the lines after it, which would also pull the rest of the file into memory. |
| A dispute, resolve or chargeback row leaves out the last comma | Accepted. | The value after that comma would be empty anyway. |
| A row has more than four values | Malformed. | The usual cause is a comma inside the amount, and `1,000.50` would be booked as 1. |
| Some rows are malformed or declined | The run continues and the exit code is 0. | One bad row should not cost every other client their result. |
| The file is missing, has the wrong header, cannot be read to the end, or has only malformed rows | Nothing is written to stdout, and the exit code is 1. | A partial or empty result would look like a complete one. |
| The file has only a header, or only declined rows | The output has its header, plus a line of zero balances for each client in a declined row. The exit code is 0. | The file was read correctly and there was nothing to apply. |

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
