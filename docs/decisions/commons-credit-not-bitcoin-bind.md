# commons-credit-not-bitcoin-bind

Status: current
Symbols: `submit_commons_share`; `credit_commons_find`

## Choice

Commons share tally and find credit are notebook calls. A failed Commons call does not reject the share or undo a submitted block.

## Because

`submit_commons_share` returns `Ok(())` when Commons is absent, when the snapshot id is empty, and when `commons_submit_share` fails. `credit_commons_find` likewise logs a failed `commons_credit_find` and returns `Ok(())`. `handle_submit_shares` credits a share only after `handle_share` accepted it, and credits a find only after the node accepted the block. A Commons module failure does not change those results.

A later agent that turned a Commons RPC error into a rejected share would drop valid work because the notebook was down. The notebook records pool credit. It does not decide whether the header met the channel target or whether the node accepted the block.

## Rejected

Rejecting a share because `commons_submit_share` failed. Treating Commons credit as a consensus check. Requiring a snapshot id before a share can be accepted.

## Falsify

`submit_commons_share` or `credit_commons_find` returns `Err` on a Commons module failure, or `handle_submit_shares` rejects a valid share when that call fails.

## Anchors

`submit_commons_share` and `credit_commons_find` in `src/template.rs`.
`handle_submit_shares` Commons calls in `src/server.rs`.
