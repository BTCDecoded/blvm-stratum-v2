# share-hash-reverse-endian

Status: current
Symbols: `validate_share`; `calculate_block_hash`; `hash_less_than_or_equal`

## Choice

A mining share meets the channel target only after the little-endian header hash is reversed and then compared as a big-endian integer.

## Because

`validate_share` builds the 80-byte header, takes `calculate_block_hash`, reverses those 32 bytes, and calls `hash_less_than_or_equal`. That comparator walks bytes from index 0 as the most significant byte. The channel target from `calculate_channel_target` is already stored big-endian.

`stratum_header_hash` returns the Bitcoin internal byte order, least significant byte first. A later agent that compared that digest to the channel target without reversing would treat the low bytes as the high bytes. Almost every real header would then fail or pass for the wrong reason. Merge-mining `submit_merge_share` is a different path: it compares the caller-supplied `share_hash` to a big-endian expanded target and does not reverse.

## Rejected

Comparing the unreversed header hash to the channel target. Reversing the channel target instead of the hash. Applying this reverse to `submit_merge_share`.

## Falsify

`validate_share` compares `calculate_block_hash` to the channel target without reversing, or `hash_less_than_or_equal` stops treating index 0 as the high byte.

## Anchors

`validate_share` reverse-and-compare in `src/pool.rs`.
`hash_less_than_or_equal` in `src/pool.rs`.
`submit_merge_share` unreversed compare in `src/pool.rs`.
