# skip-splice-when-node-pays

Status: current
Symbols: `node_already_pays_commons`; `apply_commons_payouts`; `generate_template_inner`

## Choice

If the node coinbase already pays the Commons outputs, the generator leaves that coinbase alone. It splices only when the node coinbase is still a single address.

## Because

After the template is converted to a block, `generate_template_inner` calls `node_already_pays_commons`. That check requires the first output script to match and its value to be at least the Commons first value, later Commons outputs to match exactly, and any trailing outputs to be zero-value. When that holds, `apply_commons_payouts` is not called.

A later agent that always spliced would rewrite a node-built Commons coinbase, recompute the merkle root, and could replace a commitment the node already wrote. The skip keeps the node's merkle root when the coinbase already matches.

## Rejected

Always splicing Commons payouts onto the node coinbase. Treating a first-output value below the Commons amount as already paid. Rewriting the merkle root when the node coinbase already matches.

## Falsify

`generate_template_inner` calls `apply_commons_payouts` when `node_already_pays_commons` is true, or a matching node coinbase has its merkle root rewritten.

## Anchors

`generate_template_inner`, `node_already_pays_commons`, and `apply_commons_payouts` in `src/template.rs`.
`test_template_skips_splice_when_node_already_paid_commons` in `tests/stratum_datum_integration_tests.rs`.
