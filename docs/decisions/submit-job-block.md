# submit-job-block

Status: current
Symbols: `job_blocks`; `block_for_job`; `handle_submit_shares`; `reconstruct_block_from_share`

## Choice

A share that meets network difficulty is submitted from the block stored for that job id, not from the pool's current template.

## Because

`set_template` and `set_template_for` insert the job's block into `job_blocks`. `cleanup_old_jobs` drops a job id from that map only after no live channel still holds the job. On a valid block, `handle_submit_shares` loads `block_for_job(share.job_id)` and reconstructs the header from that block plus the share nonce, version, and merkle root.

A later agent that submitted `current_template` would replace the transactions and coinbase the miner actually hashed. An honest find on a job issued just before a template update would then fail reconstruction or submit a different block. The current template is the work being handed out now. It is not the block this job was built from.

## Rejected

Submitting the pool's current template. Submitting the miner's latest declared template when the job id names an older block. Dropping `job_blocks` and keeping only `current_template`.

## Falsify

`handle_submit_shares` stops calling `block_for_job`, or a valid find is reconstructed from a template other than the one stored for that job id.

## Anchors

`job_blocks`, `block_for_job`, `set_template`, and `set_template_for` in `src/pool.rs`.
`handle_submit_shares` and `reconstruct_block_from_share` in `src/server.rs`.
