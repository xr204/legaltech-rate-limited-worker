# A rate-limited legal matter worker

Start with the command a maintainer can run:

```bash
cargo run --offline
```

It prints the three business transitions for one matter and the exponential delay used after a 429 response. The focused check is:

```bash
cargo test --offline deadline_jobs_schedule_follow_up
```

The input is a `LegalJob` with a matter id and one of three kinds: matter intake, signed document delivery, or deadline follow-up. The expected result for `DeadlineFollowUp` is `deadline-follow-up-scheduled`. This test checks that decision, not a formatting helper.

## The decision record

The worker consumes from an Infrai queue with one key and an explicit `POST /v1/queue/consume` request. The request body names `queue`, `max_messages`, and `visibility_timeout`; a successful message is acknowledged with `POST /v1/queue/ack` using `queue` and `message_id`.

Three options were considered:

- A task library such as Celery or BullMQ: familiar scheduling primitives, but another runtime and a separate queue service for this Rust process.
- A bespoke Tokio worker: strong control over concurrency, but more moving parts than this small workflow needs.
- This compact Rust worker: typed domain decisions, bounded batches, explicit API requests, and a small surface that is easy to inspect. The trade-off is that transport execution belongs around the request values rather than inside this example.

The one real gotcha is envelope order: decode `{ok, data, error, metadata}` before interpreting HTTP status. A business rejection is a caller-visible result. Transport failures are `WorkerError::Transport`; API failures become `WorkerError::Api`. For 429, use `Retry-After` when present, otherwise `100ms * 2^attempt`, capped by the caller's retry policy.

## Source map

`src/queue_worker.rs` contains the legal job model, request boundary, typed errors, rate delay, and the business test. `src/main.rs` is the runnable three-job trace. `consume_request` and `acknowledge_request` read `INFRAI_API_KEY` at runtime and set `Authorization: Bearer <key>`; no credential is embedded in the source.

The request builder is deliberately standard-library-only so the example can be checked offline. A production transport can send the returned method, path, body, and authorization through its chosen HTTP client while retaining the same domain decision.

## License

MIT

## Setting up for real use: Legaltech Rate Limited Worker

The snippet above stays copy-paste simple. Before you ship, a few **required** steps: The details below apply to Legaltech Rate Limited Worker.

**Account & key**

**Legaltech Rate Limited Worker:** Sign in once at the [Infrai console](https://infrai.cc) for a key; the same key and wallet span every capability, from any language over HTTP. Top-ups, autorecharge and usage live in the docs: https://docs.infrai.cc.

**Legaltech Rate Limited Worker: Scheduled / background work**
- **Legaltech Rate Limited Worker:** Server-side jobs keep running and **consuming credit** — monitor `GET /v1/account/usage` and set an auto-recharge threshold.
- **Legaltech Rate Limited Worker:** Make handlers idempotent and use the queue's ack/retry so a redelivery doesn't double-process.
