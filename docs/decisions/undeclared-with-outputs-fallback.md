# undeclared-with-outputs-fallback

Status: current
Symbols: `generate_template_inner`; `get_block_template_with_outputs`

## Choice

An undeclared Commons or GridPool template tries `get_block_template_with_outputs`. If that call fails, the generator falls back to `get_block_template` and still holds the payout list for a later splice.

## Because

When `declared_for` is `None` and `commons_pairs` is not empty, `generate_template_inner` calls `get_block_template_with_outputs`. Any error from that call is logged and the generator then calls `get_block_template` with the first payout script. The payout list stays in `payouts`, so `apply_commons_payouts` can still splice if the node coinbase does not already pay those outputs. The declared path does not take this fallback.

A later agent that copied the declared no-fallback rule onto this path would refuse work on a NodeAPI whose default `get_block_template_with_outputs` is unimplemented. The crate mocks omit that method, so the Commons integration tests take the fallback and splice.

## Rejected

Erroring when undeclared `get_block_template_with_outputs` fails. Dropping the payout list on fallback. Using this fallback after a refused declared template.

## Falsify

An undeclared Commons template errors when `get_block_template_with_outputs` fails, or a declared template takes this fallback.

## Anchors

`generate_template_inner` undeclared Commons branch in `src/template.rs`.
`get_block_template_with_outputs` default on the node `NodeAPI` trait.
`test_template_embeds_commons_multi_output` in `tests/stratum_datum_integration_tests.rs`.
