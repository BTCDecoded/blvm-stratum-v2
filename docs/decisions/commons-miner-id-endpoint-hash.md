# commons-miner-id-endpoint-hash

Status: current
Symbols: `commons_miner_id`; `submit_commons_share`; `endpoint_is_banned`

## Choice

The Commons notebook miner id is SHA256 of the miner TCP endpoint string. Ban checks use that same hash. The id is not a roster public key.

## Because

`commons_miner_id` hashes the endpoint bytes. `submit_commons_share` and `credit_commons_find` send that digest as the `miner` field. `endpoint_is_banned` hashes the endpoint and looks it up in the banned set Commons returned. Commons `commons_submit_share` requires a 32-byte `miner` value.

A later agent that sent a roster public key, or the raw endpoint string, would credit a different notebook id than the ban list uses. A banned endpoint would then keep landing shares, or an honest endpoint would be cut under the wrong key.

## Rejected

Using a roster public key as the Commons miner id. Sending the raw endpoint string. Hashing a different identity for bans than for share credit.

## Falsify

`submit_commons_share` sends a miner id that is not SHA256 of the endpoint, or `endpoint_is_banned` compares a different digest.

## Anchors

`commons_miner_id` and `endpoint_is_banned` in `src/pool.rs`.
`submit_commons_share` and `credit_commons_find` in `src/template.rs`.
`test_set_template_skips_banned_miner` in `tests/pool_tests.rs`.
