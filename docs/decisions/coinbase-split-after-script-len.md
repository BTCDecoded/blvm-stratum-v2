# coinbase-split-after-script-len

Status: current
Symbols: `extract_template_parts`; `NewMiningJobMessage.coinbase_prefix`

## Choice

`extract_template_parts` splits the serialized coinbase after the first input's script-length varint. The script itself stays in the suffix. If that walk lands past the end, the split falls back to half the byte length.

## Because

The walk starts after the 4-byte version, skips one input-count byte, skips the 36-byte prevout, then adds only the script-length varint width. Prefix is everything before that point. Suffix starts at the coinbase script. `update_block_template` and `update_block_template_for` put those two parts on `NewMiningJob`. Share submit still rebuilds the block from the stored job template, not from a miner-edited coinbase.

A later agent that split at the midpoint, or after the whole first input, would put script bytes in the prefix or hide the length boundary the miner is meant to edit. A later agent that errored when the walk ran past the end would drop a job the current fallback still emits.

## Rejected

Splitting at half the coinbase for a normal template. Including the coinbase script in the prefix. Erroring when the script-length walk runs past the serialized length.

## Falsify

A normal one-input coinbase is split anywhere other than after the script-length varint, or a walk past the end no longer falls back to half the length.

## Anchors

`extract_template_parts` in `src/server.rs`.
`update_block_template` and `update_block_template_for` job messages in `src/server.rs`.
`test_extract_template_parts_single_transaction` and `test_extract_template_parts_multiple_transactions` in `tests/merkle_path_tests.rs`.
