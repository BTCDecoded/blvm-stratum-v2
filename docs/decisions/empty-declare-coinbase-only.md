# empty-declare-coinbase-only

Status: current
Symbols: `declared_txids`; `declared_for`; `get_block_template_declared`; `accept`

## Choice

An accepted declaration with an empty txid list stays on the declared-template path. That empty list is coinbase-only for that miner. It is not treated as "no declaration."

## Because

`accept` stores the declared txids, including an empty vec. `apply_owner_declaration` then calls `set_declared_txids(endpoint, Some(ids))`. `declared_for` returns `Some(empty)` for that owner. `generate_template_inner` therefore calls `get_block_template_declared` with an empty list. Clearing a declaration uses `None`, which removes the owner and returns that miner to node-selected work.

A later agent that treated an empty vec as missing would call `get_block_template` and fill the block from the mempool. The miner who declared coinbase-only would then mine transactions they did not name.

## Rejected

Treating an empty declared list as no declaration. Falling back to node-selected mempool txs after an empty declare. Using `None` and `Some(vec![])` as the same state.

## Falsify

`declared_for` returns `None` for an owner stored with an empty vec, or an empty declaration takes the node-selected template path.

## Anchors

`declared_txids`, `set_declared_txids`, `declared_for`, and `generate_template_inner` in `src/template.rs`.
`accept` and `empty_declare_is_coinbase_only` in `src/jd.rs`.
`apply_owner_declaration` in `src/server.rs`.
