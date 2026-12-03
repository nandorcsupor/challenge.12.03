# Fixture cases

Each case is `<case>.csv` with its expected output in `<case>.expected.csv`. `tests/cli.rs` runs every case.

| Case | Behaviour it proves | Arithmetic behind the expected output |
| --- | --- | --- |
| `quotes_none` | The plain file that the other quote cases vary | Client 1: 100 − 60 = 40. Client 2: 50. |
| `quotes_everywhere` | A file with every value quoted, header included, reads like the plain one | Same as `quotes_none` |
| `quotes_after_spaces` | Quotes also work when a space follows each comma | Same as `quotes_none` |
| `quotes_on_one_value` | One quoted value in a plain file is accepted | Same as `quotes_none` |
| `quotes_unclosed` | An unclosed quote costs only its own row, and the withdrawal after it still counts | Client 1: 100 − 60 = 40. Client 2's only row is malformed, so client 2 is not listed. |
| `deposits_and_withdrawals` | The basic rules for deposits and withdrawals, with clients and transaction IDs in no particular order | See below |
| `amounts` | Which amounts and spellings are accepted, declined or malformed, and that amounts are kept exact | See below |
| `repeated_ids` | A transaction ID counts once, unless its first row was malformed or only a dispute, resolve or chargeback had named it | See below |
| `declined_only` | A file with only declined rows lists every client with zero balances | See below |
| `disputes` | What a dispute holds, which disputes are declined, and what may stand in the amount | See below |
| `resolves` | What a resolve releases, which resolves are declined, and what may stand in the amount | See below |
| `chargebacks` | What a chargeback takes and locks, which chargebacks are declined, and what may stand in the amount | See below |
| `locked` | What a locked account still accepts, and that the IDs of rows it declines are used up | See below |
| `malformed_rows` | A row that does not fit the input format changes nothing, and the rows around it still count | See below |
| `invalid_utf8` | A broken byte anywhere in a row costs that row and no other | See below |
| `whitespace` | Spaces, tabs, Windows line endings and blank lines change nothing | See below |
| `column_order` | Columns are read by name, here with the amount first. The file also starts with a byte order mark, as Excel writes it, and its last row has no line break | See below |
| `header_only` | A file with only a header and blank lines of every kind is not an error | There are no rows, so the output is only its header. |

In the cases below every client stands for one rule, or two clients if the rule is about two. Nothing is held and no account is locked, unless the table has a column for it. The total is always `available` plus `held`.

## `deposits_and_withdrawals`

| Client | Rule | Result |
| --- | --- | --- |
| 11 | Rows apply in the order of the file, not of their IDs | 20 − 6 = 14 |
| 17 | Everything can be taken out | 33.3333 − 33.3333 = 0 |
| 42 | Deposits and withdrawals mixed | 80 − 25.5 + 10.25 − 30 = 34.75 |
| 205 | Taking 60.0001 out of 60 is declined, a smaller withdrawal is not | 60 − 45 = 15 |
| 310 | Several deposits | 12.5 + 7.25 + 0.3 = 20.05 |
| 65535 | The largest client ID with the largest transaction ID, 4294967295 | 72.5 |

## `amounts`

| Client | Rule | Result |
| --- | --- | --- |
| 11 | Four decimals | 40.1234 − 15.0001 = 25.1233 |
| 12 | The smallest amount | 0.0001 + 0.0001 − 0.0001 = 0.0001 |
| 13 | A deposit of 10^15 is accepted, one of 10^15 + 0.0001 is declined | 1000000000000000 |
| 14 | A withdrawal of 10^15 is accepted, one of 10^15 + 0.0001 is declined | 9 × 10^14 + 8 × 10^14 − 10^15 = 700000000000000 |
| 21 | Deposit of zero: declined | 0 |
| 22 | Withdrawal of zero: declined | 0 |
| 23 | Negative deposit: declined | 0 |
| 24 | Negative withdrawal: declined | 0 |
| 25 | Deposit of 7 × 10^24, above 10^15 but small enough to be kept exact: declined | 0 |
| 26 | Withdrawal of 7 × 10^24: declined | 0 |
| 31 | No digit before the point | 0.75 − 0.2 = 0.55 |
| 32 | No digit after the point | 64 − 23 = 41 |
| 33 | Plus sign | 58 − 19 = 39 |
| 34 | The client ID is also written as `+34` | 26 + 5.5 = 31.5 |
| 35 | The client ID is also written as `035` | 37 − 8.5 = 28.5 |
| 36 | `+361` and `361` are the same transaction ID, so the deposit of 6 is declined | 71 |
| 37 | `0371` and `371` are the same transaction ID, so the deposit of 9 is declined | 83 |
| 38 | Leading zeros in the amount | 52.5 − 14.25 = 38.25 |
| 41 | With floats, 0.1 + 0.7 would be less than 0.8 and the withdrawal would be declined | 0.1 + 0.7 − 0.8 = 0 |
| 42 | 19 digits stay exact | 999999999999999.9999 − 0.0002 = 999999999999999.9997 |
| 51 | No amount, with or without the last comma: malformed | Not listed |
| 52 | Unreadable amount: malformed | Not listed |
| 53 | Five decimals: malformed | Not listed |
| 54 | Five decimals that are all zero: malformed | Not listed |
| 55 | 8 × 10^24, too large to be kept exact: malformed | Not listed |
| 56 | Five decimals on a number so long that a rounding parser would cut it to four: malformed | Not listed |
| 57 | Underscore in the amount: malformed | Not listed |
| 58 | Underscore in the transaction ID: malformed | Not listed |
| `5_900` | Underscore in the client ID: malformed | Not listed |
| 60 | Comma in the amount, which makes five values: malformed | Not listed |
| 61 | Scientific notation, `6e2` and `4e1`: malformed | Not listed |

## `repeated_ids`

| Client | Rule | Result |
| --- | --- | --- |
| 11 | Deposit repeats a deposit: the 8 is declined | 50 |
| 12 | Withdrawal repeats a withdrawal: the 6 is declined | 70 − 15 = 55 |
| 13 | Deposit repeats a withdrawal: the 12 is declined | 90 − 25 = 65 |
| 14 | Withdrawal repeats a deposit: the 9 is declined | 40 |
| 15 | Uses ID 151 first | 33 |
| 16 | Repeats the ID of client 15: the 14 is declined | 0 |
| 17 | The first one was a declined deposit of −5, so the 22 is declined too | 0 |
| 18 | The first one was a withdrawal of 30 without funds. It is declined again after a deposit of 100 | 100 |
| 19 | The first one was a withdrawal without funds, so the deposit of 27 is declined too | 0 |
| 20 | The first one was a declined deposit of 0, so the withdrawal of 11 is declined too | 80 |
| 21 | The first one was a malformed deposit, so the 61.5 is accepted | 61.5 |
| 22 | The first one was a malformed withdrawal, so the 18 is accepted | 75 − 18 = 57 |
| 23 | A dispute named the ID before the deposit. It does not use up the ID and does not hold the deposit | 47 |
| 24 | A resolve named the ID before the deposit. It does not use up the ID | 64 |
| 25 | A chargeback named the ID before the deposit. It does not use up the ID and does not lock the account | 29 |
| 26 | Repeats the ID of client 12's withdrawal: the deposit of 19 is declined | 0 |

## `declined_only`

| Client | Rule | Result |
| --- | --- | --- |
| 11 | Withdrawal without funds | 0 |
| 12 | Negative deposit | 0 |
| 13 | Deposit of 2 × 10^15, above the limit of 10^15 | 0 |
| 14 | Dispute for an unknown ID | 0 |
| 15 | Resolve for an unknown ID | 0 |
| 16 | Chargeback for an unknown ID, which must not lock the account | 0 |

## `disputes`

| Client | Rule | Available | Held |
| --- | --- | --- | --- |
| 11 | A dispute holds only its own deposit: taking out 110 is declined, taking out the other 100 is not | 60 + 25.5 + 40 − 25.5 − 100 = 0 | 25.5 |
| 12 | Two disputes are open at the same time | 45 + 20 − 45 − 20 = 0 | 45 + 20 = 65 |
| 13 | The disputed money was already withdrawn | 70 − 48 − 70 = −48 | 70 |
| 14 | A withdrawal of 10 while `available` is below zero is declined | 90 − 65 − 90 = −65 | 90 |
| 15 | A deposit brings `available` from −30 back to zero | 80 − 30 − 80 + 30 = 0 | 80 |
| 16 | A dispute of a withdrawal is declined | 75 − 20 = 55 | 0 |
| 17 | A dispute of a declined deposit, here 3 × 10^15, is declined | 0 | 0 |
| 18 | A second dispute of the same deposit is declined while the first is open | 52 + 95 − 52 = 95 | 52 |
| 19 | The ID was repeated by a declined deposit of 24, and the dispute holds the first amount | 66 − 66 = 0 | 66 |
| 20 | Client 21 disputes this client's deposit: declined | 58 | 0 |
| 21 | Disputes the deposit of client 20 and keeps their own money | 77 | 0 |
| 22 | Client 23 disputes this client's deposit: declined | 39 | 0 |
| 23 | Appears only in the dispute of client 22's deposit and is still listed | 0 | 0 |
| 24 | The dispute carries another amount, 31, which is ignored | 84 − 84 = 0 | 84 |
| 25 | The dispute carries an unreadable amount, which is ignored | 47 − 47 = 0 | 47 |
| 26 | A comma in the amount of the dispute makes five values: malformed | 1250 | 0 |
| 27 | The dispute has no last comma | 68 − 68 = 0 | 68 |

## `resolves`

| Client | Rule | Available | Held |
| --- | --- | --- | --- |
| 11 | A resolve releases the money, so it can be withdrawn again | 55 − 55 + 55 − 41.5 = 13.5 | 55 − 55 = 0 |
| 12 | A resolve ends only one of two open disputes | 46 + 29 − 46 − 29 + 46 = 46 | 46 + 29 − 46 = 29 |
| 13 | A resolve of the 37, which is not disputed, is declined while the 82 is disputed | 82 + 37 − 82 = 37 | 82 |
| 14 | A second resolve is declined | 63 − 63 + 63 = 63 | 63 − 63 = 0 |
| 15 | A deposit can be disputed again after a resolve | 74 − 74 + 74 − 74 = 0 | 74 − 74 + 74 = 74 |
| 16 | A resolve brings `available` back from −57 | 92 − 57 − 92 + 92 = 35 | 92 − 92 = 0 |
| 17 | Client 18 resolves this client's open dispute: declined | 48 − 48 = 0 | 48 |
| 18 | Resolves the dispute of client 17, and their own dispute stays open | 81 − 81 = 0 | 81 |
| 19 | The resolve carries another amount, 27, which is ignored | 96 − 96 + 96 = 96 | 96 − 96 = 0 |
| 20 | The resolve carries an unreadable amount, which is ignored | 53 − 53 + 53 = 53 | 53 − 53 = 0 |
| 21 | The resolve has no last comma | 71.25 − 71.25 + 71.25 = 71.25 | 71.25 − 71.25 = 0 |

## `chargebacks`

| Client | Rule | Available | Held | Locked |
| --- | --- | --- | --- | --- |
| 11 | A chargeback takes the held money, leaves the other deposit and locks the account | 64 + 27.5 − 64 = 27.5 | 64 − 64 = 0 | yes |
| 12 | A chargeback ends only one of two open disputes | 43 + 19 − 43 − 19 = 0 | 43 + 19 − 43 = 19 | yes |
| 13 | A chargeback of the 33, which is not disputed, is declined while the 85 is disputed | 85 + 33 − 85 = 33 | 85 | no |
| 14 | A chargeback after a resolve is declined | 49 − 49 + 49 = 49 | 49 − 49 = 0 | no |
| 15 | A chargeback works after a dispute, a resolve and another dispute | 73 − 73 + 73 − 73 = 0 | 73 − 73 + 73 − 73 = 0 | yes |
| 16 | A dispute of a deposit that was charged back is declined | 57 − 57 = 0 | 57 − 57 = 0 | yes |
| 17 | A resolve of the 35 after its chargeback is declined, and the 90 stays disputed | 35 + 90 − 35 − 90 = 0 | 35 + 90 − 35 = 90 | yes |
| 18 | A second chargeback of the 28 is declined, and the 94 stays disputed | 28 + 94 − 28 − 94 = 0 | 28 + 94 − 28 = 94 | yes |
| 19 | The money was already withdrawn, so the client owes it | 78 − 45 − 78 = −45 | 78 − 78 = 0 | yes |
| 20 | Client 21 charges back this client's disputed deposit: declined, and the dispute stays open, so this client can still resolve it | 41 − 41 + 41 = 41 | 41 − 41 = 0 | no |
| 21 | Charges back the deposit of client 20, and their own dispute stays open | 87 − 87 = 0 | 87 | no |
| 22 | A deposit of zero is declined, so its dispute and chargeback are too | 0 | 0 | no |
| 23 | The chargeback carries another amount, 23, which is ignored | 62 − 62 = 0 | 62 − 62 = 0 | yes |
| 24 | The chargeback carries an unreadable amount, which is ignored | 51 − 51 = 0 | 51 − 51 = 0 | yes |
| 25 | The chargeback has no last comma | 76 − 76 = 0 | 76 − 76 = 0 | yes |
| 26 | Repeats the ID of client 11's deposit that was charged back: the deposit of 68 is declined | 0 | 0 | no |

## `locked`

Every account that is locked was locked by a chargeback of its first deposit.

| Client | Rule | Available | Held | Locked |
| --- | --- | --- | --- | --- |
| 11 | A deposit of 17 after the lock is declined | 38 − 38 = 0 | 38 − 38 = 0 | yes |
| 12 | A withdrawal of 36 after the lock is declined | 54 + 83 − 54 = 83 | 54 − 54 = 0 | yes |
| 13 | A dispute after the lock still applies | 26 + 69 − 26 − 69 = 0 | 26 − 26 + 69 = 69 | yes |
| 14 | A resolve after the lock still applies and does not unlock the account | 32 + 91 − 32 − 91 + 91 = 91 | 32 + 91 − 32 − 91 = 0 | yes |
| 15 | A second deposit can be charged back after the lock | 44 + 59 − 44 − 59 = 0 | 44 + 59 − 44 − 59 = 0 | yes |
| 16 | The deposit of 22 came after the lock and was declined, so its dispute is declined too | 67 − 67 = 0 | 67 − 67 = 0 | yes |
| 17 | Uses ID 172 first, for a deposit of 14 that is declined because of the lock | 88 − 88 = 0 | 88 − 88 = 0 | yes |
| 18 | Repeats ID 172 of client 17: the deposit of 61 is declined | 0 | 0 | no |
| 19 | Uses ID 193 first, for a withdrawal of 42 that is declined because of the lock | 29 + 97 − 29 = 97 | 29 − 29 = 0 | yes |
| 20 | Repeats ID 193 of client 19: the deposit of 56 is declined | 0 | 0 | no |

## `malformed_rows`

Clients 11 to 25 each start with a valid deposit. The rows after it are malformed, so only that deposit counts.

| Client | Rule | Available | Held |
| --- | --- | --- | --- |
| 11 | Unknown type, `refund`: the 36 is malformed | 88 | 0 |
| 12 | Type with a capital letter, `Withdrawal`: the 24 is malformed | 61 | 0 |
| 13 | Empty type: the 15 is malformed | 47 | 0 |
| 14 | Empty client ID: the 23 is malformed, and there is no client 0 | 52 | 0 |
| 15 | Client ID that is not a number, `15x`: the 14 is malformed | 69 | 0 |
| 16 | Negative client ID, `-16`: the 27 is malformed | 34 | 0 |
| 17 | Client ID with decimals, `17.0`: the 18 is malformed | 75 | 0 |
| 18 | Client ID above 65535: the 29 is malformed. 65554 is 65536 + 18, so it would wrap around to this client | 43 | 0 |
| 19 | Empty transaction ID: the 17 is malformed | 56 | 0 |
| 20 | Transaction ID that is not a number, `202x`: the 13 is malformed | 81 | 0 |
| 21 | Negative transaction ID, `-212`: the 26 is malformed | 38 | 0 |
| 22 | Transaction ID with decimals, `222.0`: the 32 is malformed | 94 | 0 |
| 23 | Transaction ID above 4294967295: the dispute and the 21 are malformed. The dispute names 4294967296 + 231, so it would wrap around to the deposit of 65 | 65 | 0 |
| 24 | A fifth value, `note`: the 16 is malformed | 72 | 0 |
| 25 | Only an extra comma at the end: the 33 is malformed | 49 | 0 |
| 26 | A deposit with only its type and client: malformed | Not listed | Not listed |
| 27 | A dispute with only its type and client: malformed | Not listed | Not listed |
| 28 | The only row has a valid client ID but an unknown type: malformed | Not listed | Not listed |
| 29 | An unclosed quote in the amount of a dispute is ignored with the amount, so the dispute counts | 57 − 57 = 0 | 57 |
| 30 | A malformed withdrawal of 35 and a malformed dispute stand between two valid rows | 120 − 50 = 70 | 0 |

## `invalid_utf8`

| Client | Rule | Result |
| --- | --- | --- |
| 11 | Broken byte in the type: the deposit of 25 is malformed | 60 |
| 12 | Broken byte in the client ID: the deposit of 19 is malformed | 44 |
| 13 | Broken byte in the transaction ID: the deposit of 28 is malformed | 71 |
| 14 | Broken byte in the amount, directly before the line break: the withdrawal of 35 is malformed | 92 |
| 15 | Broken byte in the amount of a dispute: malformed, so nothing is held and the withdrawal after it goes through | 53 − 20 = 33 |

## `whitespace`

The column names have spaces and tabs around them, `tx` has spaces inside its quotes, and the header ends with a Windows line ending. Four blank lines stand before the header: empty, only spaces, only tabs, and empty with a Windows line ending. The same four kinds follow the rows of clients 11 to 14. The file ends with a line of two spaces that has no line break.

| Client | Rule | Available | Held |
| --- | --- | --- | --- |
| 11 | Spaces around every value | 63.5 | 0 |
| 12 | Tabs around every value | 27.75 | 0 |
| 13 | Spaces and tabs inside the quotes of every value, and a space and a Windows line ending after the last quote | 42 | 0 |
| 14 | Windows line ending after a deposit | 58.25 | 0 |
| 15 | A carriage return between the 6 and the 500 of an amount stays in it: malformed | 84 | 0 |
| 16 | Windows line ending after a dispute with its last comma | 76 − 76 = 0 | 76 |
| 17 | Windows line ending after a dispute without its last comma | 39 − 39 = 0 | 39 |

## `column_order`

The order is `amount,tx,client,type`.

| Client | Rule | Available | Held | Locked |
| --- | --- | --- | --- | --- |
| 11 | Deposit and withdrawal | 86 − 31.5 = 54.5 | 0 | no |
| 12 | A dispute with an empty amount counts | 64 − 64 = 0 | 64 | no |
| 13 | A dispute that leaves out the amount and its comma is malformed, because the missing last value is now the type | 58 | 0 | no |
| 14 | Resolve | 47 − 47 + 47 = 47 | 47 − 47 = 0 | no |
| 15 | Chargeback, in a last row without a line break | 73 − 73 = 0 | 73 − 73 = 0 | yes |
