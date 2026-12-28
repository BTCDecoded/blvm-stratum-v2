# mined-header-not-a-job

Status: current
Symbols: `handle_event`; `BlockMined`; `SetNewPrevHashMessage`

## Choice

A `BlockMined` event broadcasts `SetNewPrevHash`. It does not install the mined header as a new mining job.

## Because

On `BlockMined`, `handle_event` loads the mined block and sends `SetNewPrevHash` to each open channel. That path does not call `set_template` or `set_template_for`. New jobs still come from `BlockTemplateUpdated`, which generates a fresh template.

A later agent that installed the mined header as the next job would hand miners a header that already met proof of work. A share that repeated that header would pass the channel check. The node would answer duplicate. Find credit would go to whichever connection submitted the repeat, not to the miner who found the block.

## Rejected

Installing the mined block as the current job. Treating `BlockMined` as a template update. Letting a repeat of the mined header earn find credit.

## Falsify

The `BlockMined` arm calls `set_template` or `set_template_for` with the mined block, or a repeat of that mined header is accepted as new work.

## Anchors

`handle_event` `BlockMined` arm in `src/server.rs`.
`BlockTemplateUpdated` template generation in `src/server.rs`.
`SetNewPrevHashMessage` in `src/messages.rs`.
