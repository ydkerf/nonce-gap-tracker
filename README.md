# nonce-gap-tracker

Nonce gap tracker for JSONL transaction logs. It replays records in file order,
keeps the next expected nonce per account, and prints every jump as a gap.

## Quick start

Clone and run against a log file:

```sh
git clone https://github.com/ydkerf/nonce-gap-tracker
cd nonce-gap-tracker
cargo run --quiet -- txs.jsonl --address 0xabc
```

Sample `txs.jsonl`:

```json
{"address":"0xabc","nonce":0}
{"address":"0xabc","nonce":1}
{"address":"0xabc","nonce":4}
```

Output:

```
0xabc highest=4 gaps=1 duplicates=0
  gap expected=2 observed=4 missing=2
accounts=1 gaps=1 skipped=0
```

## How it works

- The first record for an address sets the expected nonce to `nonce + 1`.
- A record equal to the expected nonce advances the counter.
- A record above the expected nonce emits a gap and moves the counter past it.
- A record below the expected nonce counts as a duplicate; gaps are unchanged.
- Accounts are independent and reported in address order.

## Log format

Each line is a flat JSON object. `address` must be a string and `nonce` a
non-negative integer; other scalar fields are ignored. Nested objects, arrays,
and blank lines are skipped and counted in the `skipped` total.

## Options

| Flag | Meaning |
| --- | --- |
| `--address <addr>` | Only report this account |
| `--help` | Not implemented; passing it exits 2 |

Exit codes: `0` on a completed scan, `2` on a usage or file error.

## Project layout

```
src/main.rs      argument parsing and report printing
src/jsonl.rs     flat JSON object reader over BufReader
src/tracker.rs   nonce state machine and gap records
tests/tracker.rs behaviour tests
```

## Development

```
cargo test
cargo check --all-targets
```

## Limitations

Gaps are detected from file order only; a log that is not sorted by nonce will
report duplicates instead of gaps. The parser is deliberately flat and rejects
nested payloads. Licensed under MIT.
