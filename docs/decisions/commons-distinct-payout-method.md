# commons-distinct-payout-method

Status: current
Symbols: `get_commons_work`; `commons_get_coinbase_outputs`

## Choice

Commons payouts come from `commons_get_coinbase_outputs` on module `blvm-commons-pool`. Commons does not call DATUM `get_coinbase_payout`.

## Because

`get_commons_work` calls `call_module(Some("blvm-commons-pool"), "commons_get_coinbase_outputs", ...)`. DATUM still uses `call_module(Some("datum"), "get_coinbase_payout", ...)`. A `None` target would route by short method name. The node registry keeps the first module that registered that short name.

A later agent that reused `get_coinbase_payout` for Commons would ask DATUM's method, or whichever module first owned that name, for a Commons payout list. The Commons reply carries outputs, `issue_work`, `snapshot_id`, and `banned_miners`. The DATUM reply is a first-output script.

## Rejected

Calling `get_coinbase_payout` for Commons. Using `call_module(None, ...)` for Commons payouts. Sharing one payout method between DATUM and Commons Pool.

## Falsify

`get_commons_work` calls `get_coinbase_payout`, or it omits the explicit `blvm-commons-pool` module id.

## Anchors

`get_commons_work` and `get_coinbase_from_datum` in `src/template.rs`.
`test_template_embeds_commons_multi_output` in `tests/stratum_datum_integration_tests.rs`.
Node `call_module` short-name routing when the target id is `None`.
