# Fixture cases

Each case is `<case>.csv` with its expected output in `<case>.expected.csv`. `tests/cli.rs` runs every case.

| Case | Behaviour it proves | Arithmetic behind the expected output |
| --- | --- | --- |
| `quotes_none` | The plain file that the other quote cases vary | Client 1: 100 − 60 = 40. Client 2: 50. |
| `quotes_everywhere` | A file with every value quoted, header included, reads like the plain one | Same as `quotes_none` |
| `quotes_after_spaces` | Quotes also work when a space follows each comma | Same as `quotes_none` |
| `quotes_on_one_value` | One quoted value in a plain file is accepted | Same as `quotes_none` |
| `quotes_unclosed` | An unclosed quote costs only its own row, and the withdrawal after it still counts | Client 1: 100 − 60 = 40. Client 2's only row is malformed, so client 2 is not listed. |
