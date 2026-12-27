# stratum-header-hash-wire

Status: current
Symbols: `stratum_header_hash`; `calculate_block_hash`; `credit_commons_find`

## Choice

A Stratum header hash is SHA256d of the 80-byte Bitcoin wire header, the same preimage the node blockstore uses.

## Because

`stratum_header_hash` writes version, timestamp, bits, and nonce as little-endian `u32` fields and copies `prev_block_hash` and `merkle_root` as stored. It then double-SHA256s those 80 bytes. `calculate_block_hash` returns that digest. Commons find credit hex-encodes the same digest as `block_hash`.

`BlockHeader` stores `version` and `nonce` as wider integers. A later agent that hashed `bincode::serialize(&header)` would include that in-process layout. The crate already bincode-serializes a whole `Block` for DATUM `submit_pow`. That path is the block body inside the process. It is not the header hash. A bincode header digest would not match the node blockstore or a share hash the rest of the stack already computed.

## Rejected

Hashing a bincode `BlockHeader`. Hashing only the first SHA256. Treating the DATUM block-bytes path as the header preimage.

## Falsify

`stratum_header_hash` stops writing the 80-byte wire layout, or `calculate_block_hash` / commons `block_hash` stop calling it.

## Anchors

`stratum_header_hash` and `calculate_block_hash` in `src/pool.rs`.
`credit_commons_find` in `src/template.rs`.
DATUM `submit_pow` bincode of the reconstructed block in `src/server.rs`.
