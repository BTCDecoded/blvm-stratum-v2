# channel-target-difficulty-one

Status: current
Symbols: `calculate_channel_target`; `scale_target`; `expand_target`

## Choice

Difficulty 0 accepts any header hash. A positive difficulty starts at the Bitcoin difficulty-1 target (`0x1d00ffff`) and grows easier as the value increases. Overflow of that multiply becomes the maximum target.

## Because

`calculate_channel_target(0)` returns `[0xff; 32]`. Any other value expands compact bits `0x1d00ffff` with consensus `expand_target`, stores the 256-bit target big-endian, and multiplies it by the difficulty in `scale_target`. If that multiply carries past 32 bytes, the result is `[0xff; 32]`.

Share compare reverses the little-endian header hash and then treats the channel target as a big-endian integer. A later agent that rebuilt the target from a compact expansion into the low 128 bits would make every real header fail the channel check: the high bytes of a difficulty-1 target sit above that stub. A later agent that treated a larger difficulty number as harder work would invert the open-channel request.

## Rejected

A 128-bit compact stub as the channel target. Mapping difficulty 1 to network bits. Wrapping the 256-bit multiply. Treating 0 as the configured default difficulty.

## Falsify

Difficulty 1 no longer expands `0x1d00ffff`, a larger positive difficulty no longer yields an easier target, or overflow no longer becomes `[0xff; 32]`.

## Anchors

`calculate_channel_target` and `scale_target` in `src/pool.rs`.
`validate_share` reverse-and-compare in `src/pool.rs`.
`test_calculate_channel_target` in `tests/share_validation_tests.rs`.
