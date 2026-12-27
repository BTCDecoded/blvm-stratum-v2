# declared-template-no-fallback

Status: current
Symbols: `generate_template_for`; `declared_for`; `get_block_template_declared`

## Choice

A miner's declared template uses only that owner's txids. If the node refuses the declared set, the generator errors. It does not fall back to a mempool template.

## Because

`generate_template_for(owner)` calls `declared_for(Some(owner))`. `generate_template()` passes `None`, so `declared_for` returns `None` and the tip broadcast does not take any miner's declaration. When declared txids are present, `generate_template_inner` calls `get_block_template_declared` and maps failure to `declared template refused (no mempool fallback)`.

A later agent that fell back to `get_block_template` after a refused declaration would hand the miner a block whose transactions were not the declared set. A later agent that applied one connection's declaration to `generate_template()` would put Alice's txids on every miner's job.

## Rejected

Falling back to a mempool template when declared GBT fails. Using one owner's declaration on the broadcast template. Letting `generate_template_for` read another owner's txids.

## Falsify

A refused `get_block_template_declared` returns a node-selected template, or `generate_template()` reads a per-owner declaration.

## Anchors

`generate_template`, `generate_template_for`, `declared_for`, and `generate_template_inner` in `src/template.rs`.
Declared-template test in `tests/stratum_datum_integration_tests.rs`.
