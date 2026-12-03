# payments-engine

TODO: one paragraph on what the program does.

## Usage

```sh
cargo run -- transactions.csv > accounts.csv
```

TODO: input and output format in two lines; where rejected rows are reported.

## Design

TODO: the module map (one line per module) and the engine's state machine.

## Assumptions

| Situation | Decision | Reason |
| --- | --- | --- |
| TODO | TODO | TODO |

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
