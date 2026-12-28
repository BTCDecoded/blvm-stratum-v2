# datum-first-output-only

Status: current
Symbols: `get_coinbase_from_datum`; `generate_template_inner`

## Choice

When DATUM supplies the coinbase, Stratum takes only the first output script and asks the node for a single-address template. Later DATUM outputs are not spliced.

## Because

`generate_template_inner` calls `get_coinbase_from_datum` only when Commons and GridPool left `payouts` empty. That helper reads `outputs.first()` script and returns it as a `hex:` address for `get_block_template`. It ignores later outputs and every value. `get_block_template` takes one script or address. Commons and GridPool use the multi-output list and `get_block_template_with_outputs`.

A later agent that copied the Commons splice onto DATUM would pay outputs the single-address node API never received. A later agent that passed every DATUM script into `get_block_template` would still have only one coinbase slot.

## Rejected

Splicing every DATUM output onto the coinbase. Passing later DATUM scripts through `get_block_template`. Treating DATUM like Commons `get_block_template_with_outputs`.

## Falsify

`get_coinbase_from_datum` returns more than the first script, or a DATUM template takes the Commons multi-output splice path.

## Anchors

`get_coinbase_from_datum` and the DATUM branch of `generate_template_inner` in `src/template.rs`.
`test_template_generator_queries_datum_for_coinbase` in `tests/stratum_datum_integration_tests.rs`.
`get_block_template` on the node `NodeAPI` trait.
