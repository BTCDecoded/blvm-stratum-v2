# gridpool-empty-refuses-work

Status: current
Symbols: `get_gridpool_work`; `issue_work`

## Choice

When GridPool is loaded, `issue_work: false` or an empty outputs list stops template generation. That empty list is not a node-default coinbase.

## Because

`generate_template_inner` asks GridPool only when Commons is absent. `get_gridpool_work` returns `None` only when the GridPool module is missing. If the module is loaded and `issue_work` is false, or the outputs list is empty, it returns `Err("gridpool is not issuing work")`.

Commons treats an empty outputs list as `Absent` and can fall through. GridPool does not. A later agent that copied the Commons empty-list path onto GridPool would issue DATUM or node-default work after GridPool had stopped paying.

## Rejected

Treating a loaded GridPool with an empty list as absent. Falling through to DATUM or the node-default coinbase when GridPool is holding. Copying the Commons empty-list `Absent` rule onto GridPool.

## Falsify

`get_gridpool_work` returns `None` or a payout list when GridPool is loaded and outputs are empty or `issue_work` is false.

## Anchors

`get_gridpool_work` and the Commons-then-GridPool order in `src/template.rs`.
`empty_gridpool_list_does_not_issue_work` in `tests/stratum_datum_integration_tests.rs`.
