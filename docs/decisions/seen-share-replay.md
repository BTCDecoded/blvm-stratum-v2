# seen-share-replay

Status: current
Symbols: `SeenShare`; `handle_share`; `remember_share`; `MAX_SEEN_SHARES`

## Choice

A share is new work only when its `(channel_id, job_id, nonce, version, merkle_root)` tuple is absent from the accepted-share set. A repeat of that tuple is rejected even if the header still meets the channel target.

## Because

`handle_share` builds a `SeenShare` from those five fields and sets `is_valid_share` only when the tuple is unseen and `validate_share` passes. `remember_share` inserts the tuple only after the share is accepted. The set keeps the last `MAX_SEEN_SHARES` accepted identities in FIFO order.

The merkle root is part of the identity because a miner can change the root on a later share. A later agent that keyed only on nonce, or that dropped the set as a miner retry, would credit the same header twice. A later agent that remembered rejected shares would lock out a nonce the miner had not yet earned.

## Rejected

Dropping the replay set. Keying only on nonce. Remembering rejected shares. Treating a replay as a new accepted share because the header still hashes under the target.

## Falsify

`handle_share` accepts a second submission of the same five-tuple, or `remember_share` records a share that was not accepted.

## Anchors

`SeenShare`, `handle_share`, and `remember_share` in `src/pool.rs`.
`test_pool_accepts_mined_block_share` in `tests/stratum_datum_integration_tests.rs`.
