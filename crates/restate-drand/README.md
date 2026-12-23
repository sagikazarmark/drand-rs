# restate-drand

[![crates.io](https://img.shields.io/crates/v/restate-drand?style=flat-square)](https://crates.io/crates/restate-drand)
[![docs.rs](https://img.shields.io/docsrs/restate-drand?style=flat-square)](https://docs.rs/restate-drand)
[![Rust version](https://img.shields.io/crates/msrv/restate-drand?style=flat-square)](https://crates.io/crates/restate-drand)

**Commit to a future [drand](https://drand.love) round and wait for its verified beacon in a [Restate](https://restate.dev) handler.**

Part of [drand-rs](https://github.com/sagikazarmark/drand-rs).

## Quick start

In a native Restate service using `restate-sdk` 0.14, add:

```bash
cargo add restate-drand restate-sdk hex
```

In `src/lib.rs`, expose separate handlers to choose a round and retrieve its
randomness. **Store and publish the commitment before the round is due.**
Your application must supply the stored round to `draw` on every attempt.

```rust
use restate_drand::{AwaitError, Commitment, Drand, drand};
use restate_sdk::prelude::*;

pub struct Lottery {
    drand: Drand,
}

impl Lottery {
    pub fn quicknet() -> Result<Self, drand::client::Error> {
        let client = drand::client::Client::builder(drand::chains::quicknet()).build()?;
        Ok(Self { drand: Drand::new(client) })
    }
}

#[restate_sdk::service]
impl Lottery {
    #[handler]
    async fn commit(&self, ctx: Context<'_>) -> HandlerResult<Json<Commitment>> {
        Ok(Json(self.drand.commit_round(&ctx).await?))
    }

    #[handler]
    async fn draw(&self, ctx: Context<'_>, round: Json<u64>) -> HandlerResult<String> {
        let beacon = self.drand.await_beacon(&ctx, round.into_inner()).await
            .map_err(AwaitError::into_handler_error)?;
        Ok(hex::encode(beacon.randomness()))
    }
}
```

Bind `Lottery::quicknet()?` to your Restate endpoint. `commit` returns a JSON
object with `round` and `due_at` (Unix milliseconds). Pass the `round` number
as the JSON body of `draw`. It waits durably and returns 64 hexadecimal digits.
If you get HTTP 503, retry `draw` with the same number.

## Examples

The [service integration tests](tests/e2e.rs) bind a `Lottery` to a Restate
endpoint and use a signed test chain to exercise durable sleep, retries and
cancellation without public relays.

## Feature flags

The adapter always enables `drand`'s `client` and `bls12-381` features.

| Feature | Default | Description |
|---|:---:|---|
| `reqwest` | ✅ | Supply the built-in HTTP transport. |
| `default-tls` | ✅ | Use the default `reqwest` TLS backend (rustls). |
| `rustls` / `native-tls` | | Select a TLS backend for `reqwest`. |
| `tower` | | Adapt a Tower service with `TowerTransport`. |

To select a native TLS backend, disable defaults and enable `reqwest` plus
`rustls` or `native-tls`. Without `reqwest`, pass a transport to
`ClientBuilder::http_transport` before calling `build()`. See
[custom transports](https://github.com/sagikazarmark/drand-rs/tree/main/crates/drand#bring-your-own-http-client)
for proxy settings, Tower services and Cloudflare Workers.

## Platform support

Native clients run on Tokio. The adapter also builds for single-threaded
`wasm32-unknown-unknown`, where the host provides `fetch`, timers and TLS.
For Cloudflare Workers, disable the SDK's default features in `Cargo.toml`.
The SDK enables the JavaScript backend for `getrandom` automatically.

```toml
[dependencies]
restate-sdk = { version = "0.14", default-features = false }
```

## Compatibility

The public API exposes the re-exported `drand` crate, `restate-sdk` 0.14 and
`restate-ext` 0.6. A breaking upgrade of any of these is a breaking change
for this crate. All five SDK contexts work: `Context`, `ObjectContext`,
`SharedObjectContext`, `WorkflowContext` and `SharedWorkflowContext`.

## Replay and retries

- `commit_round` journals a clock read and chooses the last round due by
  `now + lead`. The default lead is two chain periods. Replaying the same
  invocation selects the same round.
- `await_beacon` sleeps until the round is due, then retries the journaled
  fetch for up to one minute by default. Change this with `with_fetch_budget`.
  The handler verifies the journaled beacon again on replay.
- The step names `drand: clock` (`CLOCK_STEP`) and `drand: fetch` (`FETCH_STEP`)
  are part of the journal format. Changing them breaks in-flight replays.
- `AwaitError::into_handler_error` maps `Unavailable` to HTTP 503 and preserves
  terminal failures, including cancellation and round zero. Using `?` directly
  on `await_beacon` would make the SDK treat these errors as retryable.

## Security considerations

The example accepts a round from its caller. Only let a trusted caller supply
it, or check it against the saved commitment. Starting a new `commit` after a
failed fetch could let a relay force a redraw by withholding a beacon.
Allow enough time to publish the commitment before the round becomes public.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
