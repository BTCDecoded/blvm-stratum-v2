# jd-pending-owner-request-id

Status: current
Symbols: `JobDeclarationState.pending`; `begin_declare`; `pending`; `accept`

## Choice

A pending Job Declaration is keyed by `(owner, request_id)`. The same request id on two connections does not overwrite the other connection's declare.

## Because

`begin_declare` inserts into `pending` under `(owner, request_id)`. `pending`, `accept`, and `mark_provided` look up that same pair. `accept` also refuses a record whose stored owner does not match the caller. The same owner may replace its own pending declare for that request id; another owner may not.

A later agent that keyed pending only by `request_id` would let the second connection's declare replace the first. Provide-missing and accept would then credit or fail the wrong miner. Request ids are chosen by each client. They are not unique across the server.

## Rejected

Keying pending declares by `request_id` alone. Letting one connection accept another connection's pending declare. Treating a reused request id as a global slot.

## Falsify

`begin_declare` stores pending under `request_id` only, or `pending(owner, request_id)` returns another owner's declare.

## Anchors

`pending`, `begin_declare`, `pending()`, `accept`, and `mark_provided` in `src/jd.rs`.
`same_request_id_does_not_overwrite_other_owner` in `src/jd.rs`.
`handle_provide_missing_success` lookup by endpoint and request id in `src/server.rs`.
