# commons-holding-refuses-work

Status: current
Symbols: `get_commons_work`; `issue_work`; `generate_template`

## Choice

When Commons Pool is loaded and `issue_work` is false, template generation errors. The node-default coinbase is not a substitute.

## Because

`get_commons_work` returns `Absent` only when the Commons module is missing, the outputs field is missing, or the outputs list is empty. If `issue_work` is false, it returns `Err("commons pool holding; not issuing work")`. `generate_template_inner` propagates that error, so no job is built.

A later agent that treated holding as `Absent` would fall through to DATUM or the node-default coinbase and keep issuing work the pool had stopped. Holding is a stop, not a signal to mine a solo template.

## Rejected

Treating `issue_work: false` as Commons absent. Issuing a node-default or DATUM coinbase while Commons is holding. Returning an empty payout list and continuing.

## Falsify

`get_commons_work` returns `Absent` or a payout list when `issue_work` is false, or `generate_template` succeeds while Commons is holding.

## Anchors

`get_commons_work` in `src/template.rs`.
`test_template_refuses_when_commons_holding` in `tests/stratum_datum_integration_tests.rs`.
