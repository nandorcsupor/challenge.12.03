# payments-engine

A command-line program that reads deposits, withdrawals, disputes, resolves and chargebacks from a CSV file, applies them to the clients' accounts one by one, and prints the balances of every client as CSV.

## Usage

```sh
cargo run -- input.csv > output.csv
```

This needs Rust 1.85 or newer. The input has the columns `type`, `client`, `tx` and `amount`, and an amount has up to four decimals. A dispute, resolve or chargeback has no amount. Its `tx` is the ID of the deposit it is about:

```csv
type,client,tx,amount
deposit,7,101,50
deposit,7,102,30.25
dispute,7,101,
chargeback,7,101,
withdrawal,7,103,10
```

The output has one line per client, in the order of their IDs, and every amount has four decimals:

```csv
client,available,held,total,locked
7,30.2500,0.0000,30.2500,true
```

A row that cannot be used is skipped and reported on stderr, here with `row 5 skipped: the account is locked`. The header and blank lines do not count as rows. If the file as a whole cannot be used, stdout stays empty and the exit code is 1.

## Design

The program reads one row at a time, hands it to the engine and prints the balances when the file ends.

| Module | Job |
| --- | --- |
| `main` | Takes the path, opens the file and turns the result into an exit code. |
| `lib` | `run`, the loop from input to output. It takes any reader and writer, so a test can pass in a reader that fails halfway. |
| `amount` | `Amount`, exact decimal money with checked arithmetic. |
| `reader` | Turns CSV rows into transactions, or says why a row is malformed. |
| `account` | `Account`, the balances of one client. One function sets them all. |
| `engine` | The transaction types, all accounts and deposits, and the rules that change them. No I/O. |
| `writer` | Prints the accounts as CSV. |

The program needs four crates: `csv` reads and writes the rows, `rust_decimal` keeps money exact, and `thiserror` and `anyhow` are for the errors. `serde` would only replace the few lines that look up the columns. Every value still has to be cleaned and checked on its own, so that a skipped row gets an exact reason.

The engine takes one transaction at a time. It applies it or returns the reason it was declined, and a declined transaction never changes a balance. A deposit is always in one of three states, and this is what each action does to it:

| State | Dispute | Resolve | Chargeback |
| --- | --- | --- | --- |
| Settled | Disputed. The amount moves from `available` to `held`. | declined | declined |
| Disputed | declined | Settled. The amount moves back to `available`. | Charged back. The amount leaves `held`, and the account is locked. |
| Charged back | declined | declined | declined |

## Assumptions

These are the choices behind the program's behaviour where more than one answer would be reasonable.

Two kinds of rows change no balance, and both are reported on stderr:

- A **malformed** row does not fit the input format, such as a client ID that is not a number.
- A **declined** row fits the format but cannot be applied, such as a withdrawal above the available funds or a dispute for an unknown transaction.

### Disputes and locked accounts

| Situation | Decision | Reason |
| --- | --- | --- |
| A dispute names a withdrawal | Declined. Only deposits can be disputed. | The specification can be read as allowing it, with the amount moving from `available` to `held` as for a deposit. But a withdrawal has already taken that money out, so a chargeback would take it a second time: after a deposit of 10 and a withdrawal of 4, the client would be left with 2 instead of 6. |
| A disputed deposit has already been withdrawn | The dispute goes through and `available` goes negative. | Otherwise a client could escape a dispute by withdrawing first. The negative balance is what the client owes. |
| A deposit is disputed again after a resolve | Allowed. Only a chargeback is final. | Declining it would also decline the chargeback that may follow, and the account would show money that is gone. |
| A deposit is disputed while a dispute on it is open | Declined. | The same funds would be held twice. |
| A deposit is disputed after it was charged back | Declined, even though a locked account still takes other disputes. | The money has already been taken back. |
| A dispute names a deposit that was declined | Declined. | That money never came in, so there is nothing to hold. |
| A dispute, resolve or chargeback names a client who does not own the transaction | Declined. | One client must not be able to hold or reverse another client's money. |
| A dispute, resolve or chargeback carries an amount | The amount is ignored silently, even an unreadable one. Only invalid UTF-8 or a comma in the amount, even inside quotes, still makes the row malformed. | The original deposit already sets the amount, and skipping the row could drop a real dispute. |
| A locked account receives more transactions | Deposits and withdrawals are declined. Disputes, resolves and chargebacks still apply. | The lock stops the client from moving money. Declining the rest would ignore later chargebacks and show money that is gone. |

### Clients and transaction IDs

| Situation | Decision | Reason |
| --- | --- | --- |
| A client appears only in declined rows | Listed with zero balances. | A row that fits the format opens the account even if nothing can be applied to it. |
| A client appears only in malformed rows | Not listed. | Nothing in such a row can be trusted, including the client ID. |
| A deposit or withdrawal repeats a transaction ID | Declined, also if it comes from another client. The first one stands. | A replayed row must not move money twice, and an ID belongs to one transaction only. |
| A deposit or withdrawal repeats the ID of an earlier deposit or withdrawal that did not go through | Declined if the earlier one was declined, accepted if it was malformed. A dispute, resolve or chargeback never uses up an ID. | A declined withdrawal must not go through when it is replayed, but a corrected version of a malformed row should. A dispute only refers to an ID. |

### Amounts and other numbers

| Situation | Decision | Reason |
| --- | --- | --- |
| The amount of a deposit or withdrawal is missing, unreadable, too large to be kept exact (above about 7.9 × 10^24) or written with more than four decimals | The row is malformed. Nothing is rounded. | Rounding would change money silently. |
| The amount of a deposit or withdrawal is zero, negative or above 10^15 | Declined. | A negative deposit would be a withdrawal in disguise, and zero moves nothing. The limit keeps every possible balance within what the decimal type holds exactly. |
| A number is spelled in an unusual way | `.5`, `5.`, `+5` and `007.5` are accepted as amounts, `+7` and `007` as IDs. `1_000` and `1e3` are malformed, and so is an ID with decimals, such as `7.0`. | The accepted ones can only mean one number. Exports of money do not write underscores or exponents, so such a value is more likely damaged than real. An ID with decimals is more likely an amount in the wrong column. |
| Amounts are stored and printed | As `rust_decimal` values, parsed with `from_str_exact` and printed with four decimals. | Floats cannot hold values like 0.1 exactly, so a valid withdrawal could be declined. Plain `from_str` rounds very long numbers. |

### Format of the file

| Situation | Decision | Reason |
| --- | --- | --- |
| The columns come in another order | Accepted. | They are read by name. |
| The header has a misspelled, missing, extra or repeated name, such as `Type` | The header is wrong, and the run stops. | The values could not be matched to columns safely. |
| A transaction type is unknown or not spelled exactly, such as `Deposit` | Malformed. | A mismatch is reported instead of guessed at. |
| Whitespace surrounds values or column names, such as spaces, tabs or Windows line endings | Trimmed, also inside quotes. A byte order mark at the start of the file, as Excel writes it, is skipped too. | It carries no meaning, and an untrimmed column name would not be recognised. |
| Values are in quotes | A matching pair of quotes is removed. An unclosed quote makes its own row malformed, unless it is in an amount that is ignored. | A file with every value quoted is valid CSV. An unclosed quote must not swallow the lines after it, which would also pull the rest of the file into memory. |
| A dispute, resolve or chargeback row leaves out the last comma | Accepted, as long as the missing value is the amount. | The amount would be empty anyway. |
| A row has more than four values | Malformed. | The usual cause is a comma inside the amount, and `1,000.50` would be booked as 1. |
| A value contains a carriage return | It stays part of the value, because only a line feed or the end of the file ends a row. | `1\r000` would otherwise be booked as 1, followed by a broken row. |
| The last row has no line break | Accepted. | Many programs leave it out. The price is that a file which was cut off in its last amount looks like a complete one: `1000.50` cut after `1000` is booked as 1000. |
| A row is not valid UTF-8 | Only that row is malformed, wherever the bad bytes are, even in an amount that would be ignored. | Damaged bytes mean that the rest of the row cannot be trusted either. The rows after it can still be read. |
| The file has empty lines, or lines with only whitespace | Skipped without a message, and not counted as rows. | They carry no data, and a stray one after the header should not look like a malformed row. |

### Result of the run

| Situation | Decision | Reason |
| --- | --- | --- |
| Some rows are malformed or declined | The run continues and the exit code is 0. | One bad row should not cost every other client their result. |
| The file is missing or completely empty, has the wrong header, cannot be read to the end, or has only malformed rows | Nothing is written to stdout, and the exit code is 1. | A partial or empty result would look like a complete one. |
| The file has only a header, or only declined rows | The output has its header, plus a line of zero balances for each client in a declined row. The exit code is 0. | The file was read correctly and there was nothing to apply. |
| The command line has no path or more than one, or the output cannot be written | An error on stderr, and the exit code is 1. | A script must be able to tell that there is no complete result. |

## Correctness

`cargo test` runs three kinds of tests:

- **Sample files:** every input in `tests/fixtures` comes with the exact output it has to give. [CASES.md](tests/fixtures/CASES.md) says which rule each client stands for and shows the arithmetic behind the balances, so they can be checked by hand. They were worked out from the rules, not copied from the program. `tests/cli.rs` runs the program on all of these files, and also checks the exit codes and the messages on stderr.
- **Unit tests** are next to the code. They cover what the sample files do not show, such as the reason why a row is declined, all nine cells of the state table, or a read that fails halfway.
- **Property tests** in `tests/properties.rs` use random input. A small model decides for every transaction whether it has to go through, using the balances before it. At the end it adds up the balances without the program's arithmetic, and the engine has to agree with both. Random files must never crash the program, and the same file must always give the same output.

To see whether these tests would notice a mistake, 78 mistakes were made on purpose in a copy of the program, one at a time, such as a dispute that does not lower `available`. At first, 12 of them went unnoticed, because the model took over the engine's decisions. Now it makes its own, and each of the 78 makes at least one test fail.

The types rule out some mistakes before any test runs:

- A dispute, resolve or chargeback has no amount.
- Only accepted deposits are stored, so a dispute cannot reach a withdrawal or a declined deposit.
- The fields of an account are private, and the only function that changes a balance sets all three. So the total is always `available` plus `held`.
- The matches over action and state have no catch-all arm, so the compiler asks what a new action does to the balances and what a new state allows.

`scripts/gate.sh` runs the tests together with the format check and Clippy. CI does the same on every push to `main`, and also builds and tests with Rust 1.85.

## Safety and robustness

Nothing in the code is dangerous: there is no `unsafe`, no network, and the one file it opens is only read.

**Errors:** `run` tells three types apart, so that a failed read cannot be skipped like a bad row:

| Type | Comes from | What `run` does with it |
| --- | --- | --- |
| `Malformed` | `reader` | Reports the row on stderr and carries on. |
| `Declined` | `engine` | Reports the row on stderr and carries on. |
| `Error` | `reader` and `run`: a wrong header, a failed read or write, or only malformed rows | Stops. `main` prints it on stderr and exits with 1. |

A wrong command line or a file that cannot be opened never gets as far as `run`. `main` reports it and exits with 1 too.

The balances are printed after the last row, so a run that stops halfway prints none. Half a result would look like a complete one.

**Panics:** outside tests, Clippy rejects `unwrap`, `expect`, `panic!`, indexing and unchecked arithmetic, and the code has no exceptions from that. The property tests also try files with random bytes, and none of them may crash the program.

**Money** is never a float. `Amount` returns `None` instead of a sum that would not be exact. That cannot even happen: a deposit is at most 10^15 and there are 2^32 transaction IDs, so no balance reaches the 7.9 × 10^24 where `rust_decimal` would start to round.

**Text from the file** is escaped in every message, so a broken file cannot send control characters to the terminal.

Two choices come with a risk:

- **Memory:** every accepted deposit stays in memory, because it can be disputed until the last row. [Efficiency](#efficiency) says how much that takes.
- **Interpretation:** some of the [assumptions](#assumptions) change balances. Two of them are the most likely to be read the other way: a dispute on a withdrawal is declined, and a locked account still takes disputes, resolves and chargebacks. The reasons are under [Disputes and locked accounts](#disputes-and-locked-accounts).

## Efficiency

Rows are read one at a time and dropped once they are applied, so more rows do not need more memory for reading. A single row has no length limit, so a file without line breaks would be read as a whole. The engine keeps only what a later row can refer to:

- **Accepted deposits:** ID, client, amount and state, because any of them can be disputed later.
- **Withdrawals and declined deposits:** only the ID, to recognise a repeat.
- **Accounts:** one per client, so at most 65,536.

This is what three files with 10 million rows each need:

| Rows | Time | Peak memory |
| --- | --- | --- |
| Only deposits | about 4 s | 609 MiB |
| 60% deposits, 36% withdrawals, 4% disputes, resolves and chargebacks | about 5 s | 347 MiB |
| One deposit, disputed and resolved over and over, so there is nothing new to keep | about 1 s | 2 MiB |

Measured on an Intel i9-12900K under WSL 2, with the program that `cargo run` builds. `Cargo.toml` turns on optimisation for it. These commands repeat the first measurement with GNU `time`:

```sh
awk 'BEGIN { print "type,client,tx,amount"; for (i = 0; i < 10000000; i++) printf "deposit,%d,%d,1.5\n", i % 65536, i }' > /tmp/big.csv
cargo build
/usr/bin/time -v target/debug/payments-engine /tmp/big.csv > /tmp/output.csv
```

Deposits take the most, about 30 to 60 bytes each, depending on how full the hash table is. When it runs full, everything moves to a table of twice the size, and for that moment both exist. That is the peak of 609 MiB, and after it the program needs 409 MiB. So the peak grows in steps: it is the same for any number of deposits between 7.3 and 14.7 million, which is 43 to 87 bytes each.

If every possible transaction ID were a deposit, the table would take 200 GiB, and 300 GiB while it grows. If the memory runs out, the program is stopped and stdout stays empty, because the balances are only printed at the end.

At that size, the first step would be to keep the deposits in an embedded key-value store on disk, which one machine can handle. Splitting the clients over several machines would come next, if one is too slow. A system that runs for years also has to forget deposits that can no longer be disputed. That needs dates, which this input does not have.

### Running it as a server

The engine does no I/O, so it could sit behind a server with one change: its stores would use client and ID as the key, see "Repeated IDs". This is a design only, there is no code for it.

- **Connections:** each one gets its own `tokio` task, which reads and checks its rows and passes them on. `Reader` blocks while it waits for data, so it would need an async version. When the input ends, the task asks for its clients' balances through the same channels, so the answer includes every row it sent.
- **Accounts:** clients are split over N shards by `client % N`. A shard is one task with its own `Engine`, and only that task touches the accounts and deposits of its clients. So nothing needs a mutex.
- **Backpressure:** rows travel to the shards through bounded channels. When a shard falls behind, its channel fills up, the connection stops reading and TCP slows the sender down. Rows also need a maximum length, because a line that never ends would fill the memory.
- **Order:** rows keep their order within a connection, but not between connections. All rows of a client have to come through the same one. Otherwise a dispute could overtake its deposit, and it would be declined and lost.
- **Repeated IDs:** a replayed row names the same client, so it reaches the same shard and is declined there. If two clients use the same ID, the file version declines the second one. With the ID alone as the key, a server would only do that if the two share a shard. With client and ID as the key, both always go through. Declining the second one every time would need a check that all shards share, only to catch IDs that should not repeat in the first place.
- **Broken connections:** a file that cannot be read to the end gives no result, but a server has already applied the rows it received. Sending everything again is not safe, because disputes, resolves and chargebacks have no ID of their own, and a second copy of them can go through. That is why every stream needs an ID: when the sender connects again, the server says how many rows of that stream it has taken. A connection can also close in the middle of a row, so only rows that end with a line break count.
- **Crashes:** the state is only in memory. To survive a crash, the server would have to write each row to a log on disk before it applies it.

## AI usage

See [AI_USAGE.md](AI_USAGE.md).
