# share-merkle-root-matches-job

Status: current
Symbols: `validate_share`; `JobInfo.merkle_root`; `ShareData.merkle_root`

## Choice

A share is valid only when its merkle root equals the job's merkle root. The miner does not substitute a different root.

## Because

`validate_share` returns false when `share.merkle_root != job_info.merkle_root`. The job root is copied from the template header when the job is created. Reconstruction later writes `share.merkle_root` onto the submitted header, so a mismatched root would otherwise become a different block than the job named.

Official Stratum V2 share messages carry a merkle root, and a later agent might accept any root that still hashes under the channel target. This crate does not let the miner roll that field. A share that names another root is rejected even if the nonce would otherwise meet the target.

## Rejected

Accepting a miner-supplied merkle root that differs from the job. Recomputing the job root from a miner coinbase tweak during share validation. Treating the merkle-root field as advisory.

## Falsify

`validate_share` accepts a share whose merkle root differs from `job_info.merkle_root`.

## Anchors

`JobInfo.merkle_root` and `validate_share` in `src/pool.rs`.
`reconstruct_block_from_share` in `src/server.rs`.
