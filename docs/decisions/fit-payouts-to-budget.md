# fit-payouts-to-budget

Status: current
Symbols: `fit_payouts_to_budget`; `apply_commons_payouts`

## Choice

If Commons payouts exceed the node coinbase total, the splice errors. If they fall short, the remainder is added to the first payout output.

## Because

`apply_commons_payouts` sums the current coinbase outputs as the budget, then calls `fit_payouts_to_budget`. That function saturating-adds the payout values. A sum above the budget returns an error. A sum below the budget adds the difference to `fitted[0]`. Later outputs keep their declared values.

This matches consensus `fit_payouts_to_reward`: overflow is an error, shortfall tops up the first output. A later agent that scaled every payout, dropped the remainder, or paid the shortfall to a new output would change who receives the leftover subsidy and fees. A later agent that clamped an overpay would hide a Commons list the coinbase cannot fund.

## Rejected

Scaling every payout to fit the budget. Dropping a shortfall. Adding a new remainder output. Clamping an overpay instead of erroring.

## Falsify

`fit_payouts_to_budget` accepts a sum above the budget, or a shortfall is applied anywhere other than the first output.

## Anchors

`fit_payouts_to_budget` and `apply_commons_payouts` in `src/template.rs`.
`test_template_tops_up_commons_shortfall_to_coinbase_budget` and `test_template_refuses_commons_over_coinbase_budget` in `tests/stratum_datum_integration_tests.rs`.
