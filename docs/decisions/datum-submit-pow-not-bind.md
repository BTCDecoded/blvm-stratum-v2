# datum-submit-pow-not-bind

Status: current
Symbols: `handle_submit_shares`; `submit_pow`

## Choice

After the node accepts a found block, Stratum also calls DATUM `submit_pow`. A missing or failed DATUM call does not undo that accept or reject the share.

## Because

`handle_submit_shares` submits the reconstructed job block to the node first. Only `SubmitBlockResult::Accepted` then bincode-serializes the block and calls `call_module(Some("datum"), "submit_pow", ...)`. An error is logged at debug as optional for solo mining. The handler still returns share success.

A later agent that treated DATUM failure as a rejected find would drop a block the node already accepted whenever DATUM was absent. Solo mining has no DATUM module. The node accept is the bind. DATUM is a pool notice.

## Rejected

Failing the share because `submit_pow` failed. Skipping node submit and sending the block only to DATUM. Requiring DATUM before a found block counts as accepted.

## Falsify

`handle_submit_shares` returns an error when DATUM `submit_pow` fails, or it calls `submit_pow` before the node accepts the block.

## Anchors

`handle_submit_shares` DATUM call in `src/server.rs`.
`test_submit_shares_calls_datum_submit_pow_on_valid_block` in `tests/stratum_datum_integration_tests.rs`.
