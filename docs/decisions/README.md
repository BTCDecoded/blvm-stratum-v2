# Decisions

| Slug | Choice | Symbols |
|------|--------|---------|
| stratum-header-hash-wire | Header hash is SHA256d of the 80-byte wire header | `stratum_header_hash`; `calculate_block_hash` |
| channel-target-difficulty-one | Positive difficulty scales the Bitcoin difficulty-1 target | `calculate_channel_target`; `scale_target` |
| keep-node-bip141-commitment | A payout splice keeps the node's BIP141 commitment when present | `apply_commons_payouts`; `last_bip141_commitment` |
| seen-share-replay | A repeat of the accepted share tuple is not new work | `SeenShare`; `handle_share`; `remember_share` |
| local-mining-message-tags | Setup/Open/Submit keep local tags; JD uses official `0x50`–`0x60` | `message_types`; `TlvEncoder::encode` |
| submit-job-block | A valid find is submitted from the job's stored block | `job_blocks`; `block_for_job`; `handle_submit_shares` |
| jd-pending-owner-request-id | Pending JD is keyed by `(owner, request_id)` | `JobDeclarationState.pending`; `begin_declare` |
| mined-header-not-a-job | `BlockMined` sends `SetNewPrevHash` and does not install a job | `handle_event`; `BlockMined` |
| banned-miner-still-submits-block | A banned miner loses share credit; a valid header is still submitted | `handle_share`; `endpoint_is_banned` |
| share-hash-reverse-endian | Channel compare reverses the little-endian header hash | `validate_share`; `hash_less_than_or_equal` |
| declared-template-no-fallback | A declared template uses that owner's txids and does not fall back | `generate_template_for`; `get_block_template_declared` |
| commons-holding-refuses-work | Commons `issue_work: false` stops template generation | `get_commons_work`; `issue_work` |
| share-merkle-root-matches-job | A share merkle root must equal the job merkle root | `validate_share`; `JobInfo.merkle_root` |
| gridpool-empty-refuses-work | Loaded GridPool with empty outputs or `issue_work: false` stops work | `get_gridpool_work`; `issue_work` |
| skip-splice-when-node-pays | A node coinbase that already pays Commons is left unchanged | `node_already_pays_commons`; `apply_commons_payouts` |
| fit-payouts-to-budget | Commons overflow errors; shortfall tops up the first output | `fit_payouts_to_budget`; `apply_commons_payouts` |
| empty-declare-coinbase-only | An empty declared txid list stays coinbase-only for that miner | `declared_txids`; `get_block_template_declared` |
| commons-credit-not-bitcoin-bind | Commons tally/credit failure does not reject the share or block | `submit_commons_share`; `credit_commons_find` |
| datum-first-output-only | DATUM supplies only the first output script on the single-address template path | `get_coinbase_from_datum`; `get_block_template` |
| commons-distinct-payout-method | Commons payouts use `commons_get_coinbase_outputs` on `blvm-commons-pool` | `get_commons_work`; `commons_get_coinbase_outputs` |
| gridpool-only-when-commons-absent | GridPool pays only when Commons returned no payout list | `generate_template_inner`; `get_gridpool_work` |
| undeclared-with-outputs-fallback | Undeclared Commons GBT falls back to `get_block_template` if with-outputs fails | `generate_template_inner`; `get_block_template_with_outputs` |
| commons-miner-id-endpoint-hash | Commons miner id is SHA256 of the TCP endpoint, not a roster key | `commons_miner_id`; `submit_commons_share` |
| datum-submit-pow-not-bind | DATUM `submit_pow` failure does not undo a node-accepted block | `handle_submit_shares`; `submit_pow` |
| coinbase-split-after-script-len | Coinbase job parts split after the script-length varint; past-end falls back to half | `extract_template_parts`; `coinbase_prefix` |
