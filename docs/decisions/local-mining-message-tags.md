# local-mining-message-tags

Status: current
Symbols: `message_types`; `SETUP_CONNECTION`; `OPEN_MINING_CHANNEL`; `SUBMIT_SHARES`; `TlvEncoder::encode`

## Choice

Job Declaration tags use the official SV2 IDs `0x50`–`0x60`. Setup, Open, and Submit tags stay this crate's local numbering: `0x0001`, `0x0010`, and `0x0030`.

## Because

`message_types` assigns Setup Connection `0x0001`, Open Mining Channel `0x0010`, and Submit Shares `0x0030`. The Job Declaration constants on the same module are `0x0050` through `0x0060`. `TlvEncoder::encode` writes `tag & 0xff` as the SV2 message type, so Setup goes on the wire as `0x01`.

A later agent that "fixed" the mining tags to the published SV2 mining IDs would break every miner and test that already speaks this crate's numbering. The README already says a public SV2 miner will not complete a connection because Noise is absent. The local mining tags are a second, separate wire choice: they are not the official mining IDs, and they are not the Job Declaration IDs.

## Rejected

Renumbering Setup, Open, and Submit to the published SV2 mining IDs. Giving Job Declaration the same local scheme as Setup. Writing the full `u16` tag on the wire instead of the low byte.

## Falsify

`SETUP_CONNECTION` is no longer `0x0001`, `OPEN_MINING_CHANNEL` is no longer `0x0010`, `SUBMIT_SHARES` is no longer `0x0030`, or Job Declaration IDs leave `0x50`–`0x60`.

## Anchors

`message_types` in `src/messages.rs`.
`TlvEncoder::encode` in `src/protocol.rs`.
`handle_message` dispatch in `src/server.rs`.
