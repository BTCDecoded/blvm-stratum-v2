# banned-miner-still-submits-block

Status: current
Symbols: `handle_share`; `endpoint_is_banned`; `handle_submit_shares`

## Choice

A banned miner does not land an ordinary share. A header that also meets network difficulty is still submitted as a block.

## Because

After share and block checks, `handle_share` clears `is_valid_share` only when the endpoint is banned and the header is not a valid block. If the header meets network difficulty, `is_valid_share` stays true and `is_valid_block` stays true. `handle_submit_shares` then submits on `is_valid_block`. Commons share credit still requires `!endpoint_is_banned`. Banned miners also receive no new jobs from `set_template` or `set_template_for`.

A later agent that dropped every share from a banned miner would also drop a valid block that miner found. The ban is a notebook cut: no jobs, no share credit. It is not a reason to withhold a header the node can still accept.

## Rejected

Rejecting a banned miner's valid block along with ordinary shares. Crediting a banned miner's ordinary share. Giving a banned miner new jobs.

## Falsify

`handle_share` clears `is_valid_block` for a banned endpoint, or `handle_submit_shares` skips submit when the finder is banned.

## Anchors

`handle_share` ban check in `src/pool.rs`.
`handle_submit_shares` submit and commons-credit checks in `src/server.rs`.
`set_template` and `set_template_for` skip banned miners in `src/pool.rs`.
