# gridpool-only-when-commons-absent

Status: current
Symbols: `generate_template_inner`; `get_gridpool_work`; `from_gridpool`

## Choice

GridPool supplies coinbase outputs only when Commons returned no payout list. A Commons template does not also take GridPool outputs.

## Because

`generate_template_inner` calls `get_gridpool_work` only when `commons.is_none()`. If Commons returned `Ready`, those outputs become `payouts` and GridPool is not queried. `from_gridpool` is set only on the GridPool branch. After an accepted block, `submit_block_from_share` notes a GridPool payment only when that flag is true.

A later agent that queried both modules and merged the lists would put two pools on one coinbase. A later agent that preferred GridPool while Commons was loaded would skip the Commons snapshot, ban list, and hold rule.

## Rejected

Querying GridPool while Commons returned outputs. Merging Commons and GridPool payout lists. Setting `from_gridpool` on a Commons template.

## Falsify

`generate_template_inner` calls `get_gridpool_work` after Commons returned `Ready`, or `from_gridpool` is true on a Commons template.

## Anchors

`generate_template_inner` Commons/GridPool branch and `from_gridpool` in `src/template.rs`.
`template_uses_gridpool_outputs_only_when_commons_is_absent` in `tests/stratum_datum_integration_tests.rs`.
`submit_block_from_share` GridPool payment note in `src/server.rs`.
