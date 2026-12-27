# keep-node-bip141-commitment

Status: current
Symbols: `apply_commons_payouts`; `last_bip141_commitment`; `bip141_commitment_script`

## Choice

When a Commons payout splice rewrites the coinbase, keep the node's BIP141 commitment script if one is already present. Recompute a commitment only when the coinbase has none.

## Because

`apply_commons_payouts` sums the current coinbase outputs as the budget, fits the Commons payouts to that budget, then looks up the last output whose script is `OP_RETURN 0x24 0xaa21a9ed`. If that script exists, it is appended unchanged after the fitted payouts. Coinbase wtxid is the all-zero hash, so replacing payout outputs does not change the witness merkle root the node already committed.

The fallback path builds empty witness stacks for every transaction and hashes that root into a new commitment. A later agent that always took the fallback would replace a node commitment computed from real witnesses with a root from empty stacks. The spliced block would then fail BIP141 even though the payout rewrite itself did not change the witness data.

## Rejected

Always recomputing the commitment after a payout splice. Dropping the commitment and leaving payouts only. Recomputing from empty stacks when the node already wrote a commitment.

## Falsify

`apply_commons_payouts` stops keeping `last_bip141_commitment` when it is present, or the empty-stack fallback runs while a node commitment is on the coinbase.

## Anchors

`apply_commons_payouts`, `last_bip141_commitment`, and `bip141_commitment_script` in `src/template.rs`.
`test_template_keeps_node_bip141_commitment` in `tests/stratum_datum_integration_tests.rs`.
