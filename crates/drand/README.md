# drand

[![crates.io](https://img.shields.io/crates/v/drand?style=flat-square)](https://crates.io/crates/drand)
[![docs.rs](https://img.shields.io/docsrs/drand?style=flat-square)](https://docs.rs/drand)
[![Rust version](https://img.shields.io/crates/msrv/drand?style=flat-square)](https://crates.io/crates/drand)

**Verify [drand](https://drand.love) randomness beacons offline or fetch them with an async Rust client.**

Part of [drand-rs](https://github.com/sagikazarmark/drand-rs).

## Quick start

Verify a recorded Quicknet beacon in a Rust binary. The default features
include BLS verification, so this example needs no network access at runtime.

```bash
cargo add drand hex serde_json
```

In `src/main.rs`, use the built-in Quicknet key and require round `1000`.
Parsing a relay response alone does not authenticate it.

```rust
use drand::{Beacon, Verifier, chains};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let beacon: Beacon = serde_json::from_str(r#"{
        "round": 1000,
        "signature": "b44679b9a59af2ec876b1a6b1ad52ea9b1615fc3982b19576350f93447cb1125e342b73a8dd2bacbe47e4b6b63ed5e39"
    }"#)?;
    let verifier = Verifier::new(&chains::quicknet())?;
    let verified = verifier.verify_round(1000, &beacon)?;
    println!("{}", hex::encode(verified.randomness()));
    Ok(())
}
```

```bash
cargo run
```

The verified randomness is:

```text
fe290beca10872ef2fb164d2aa4442de4566183ec51c56ff3cd603d930e54fdd
```

## Examples

From the [project checkout](https://github.com/sagikazarmark/drand-rs):

| Example | Description | Run |
|---|---|---|
| [Verify](examples/verify.rs) | Verify a recorded beacon offline. | `cargo run -p drand --example verify` |
| [Fetch](examples/fetch.rs) | Fetch the latest Quicknet beacon and wait for the next. | `cargo run -p drand --example fetch --features reqwest,rustls` |

For a native application, follow the [Tokio quick start](https://github.com/sagikazarmark/drand-rs#quick-start).
The client tries additional relays if a response is slow or invalid and returns
the first beacon that verifies. Use `wait_for` to wait for a round or `fetch`
for a single attempt when your executor handles scheduling:

```rust
use std::time::Duration;
use drand::{chains, client::{Client, Fetch}};

let client = Client::builder(chains::quicknet()).build()?;
let latest = client.latest().await?;
let next = client.wait_for(latest.round() + 1, Duration::from_secs(30)).await?;
match client.fetch(next.round() + 1).await? {
    Fetch::Ready(beacon) => println!("{}", hex::encode(beacon.randomness())),
    Fetch::NotYet { due_at } => println!("due at {} (unix ms)", due_at.as_millis()),
    _ => {}
}
```

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `bls12-381` | ✅ | Verify BLS12-381 signatures on Quicknet and Default using arkworks. |
| `default-tls` | ✅ | Use the default `reqwest` TLS backend (rustls) when `reqwest` is enabled. |
| `std` | | Convert `std::time::SystemTime` to `UnixTime`. |
| `client` | | Enable `std` and the async client. Without `reqwest`, supply an `HttpTransport`. |
| `reqwest` | | Enable `client` with `ReqwestTransport`. |
| `rustls` / `native-tls` | | Select a TLS backend for `ReqwestTransport`. |
| `tower` | | Enable `client` and wrap a Tower service in `TowerTransport`. |
| `test-chain` | | Enable `bls12-381` and sign deterministic test beacons with `TestChain`. |

Add `reqwest` to the defaults for a client with HTTPS support. To choose
a different native TLS backend, disable defaults and explicitly re-enable
verification in `Cargo.toml`:

```toml
[dependencies]
drand = { version = "0.8", default-features = false, features = ["bls12-381", "reqwest", "native-tls"] }
```

## Platform support

The `no_std` + `alloc` core parses v1 and v2 beacons, calculates round times
and verifies signatures without reading the clock.

| Platform | Support | Notes |
|---|---|---|
| Native client | Supported | Requires a Tokio runtime with timers. |
| Browser | Supported | The [explorer](https://drand-rs-demo.mark-sagikazar.workers.dev/) uses host `fetch`, timers and TLS. |
| Cloudflare Workers | Unverified | Builds for `wasm32-unknown-unknown` with the same host requirements. |
| WASI client | Unsupported | Use [`drand::http`](https://docs.rs/drand/latest/drand/http/) with host HTTP APIs. |

On `wasm32-unknown-unknown`, the client requires single-threaded execution,
rejects `atomics` builds and leaves TLS to the host.

## Compatibility

Supported schemes: `pedersen-bls-chained`, `pedersen-bls-unchained` and
`bls-unchained-g1-rfc9380`. The parser recognizes `bls-bn254-unchained-on-g1`
(`evmnet`) and the deprecated `bls-unchained-on-g1`, but the verifier rejects both.

## Bring your own HTTP client

An `HttpTransport` takes one `http::Request<Bytes>` and returns one buffered
`http::Response<Bytes>`. The client handles relay selection, timeouts, response
classification and verification.

The `reqwest` feature leaves `reqwest`'s system proxy support off. For a proxy
or custom TLS roots, add `reqwest` 0.13 to your application and pass your
configured client to `ReqwestTransport::new`:

```rust
use drand::client::{Client, ReqwestTransport};

let http = reqwest::Client::builder().build()?;
let client = Client::builder(drand::chains::quicknet())
    .http_transport(ReqwestTransport::new(http))
    .build()?;
```

To keep `reqwest` out of the build, enable `client` without `reqwest` and
provide an implementation of [`HttpTransport`](https://docs.rs/drand/latest/drand/client/trait.HttpTransport.html).
Without a transport, `build()` returns `Error::Config`.

### Tower services

With the `tower` feature, `TowerTransport` adapts a `tower::Service` that
accepts `http::Request<Full<Bytes>>` and returns an `http::Response` with a
streaming `http_body::Body`. It clones the service per request and enforces
the client's body size limit while reading the response.

On Cloudflare Workers, `tower-worker-fetch` accepts this request type directly:

```rust
use drand::client::{Client, TowerTransport};
use tower_worker_fetch::FetchService;

let client = Client::builder(drand::chains::quicknet())
    .http_transport(TowerTransport::new(FetchService::new()))
    .build()?;
```

For `tower-reqwest`, convert the request body to `reqwest::Body` first:

```rust
use drand::client::TowerTransport;
use http_body_util::Full;
use tower::ServiceBuilder;
use tower_reqwest::HttpClientService;

let service = ServiceBuilder::new()
    .map_request(|req: http::Request<Full<bytes::Bytes>>| req.map(reqwest::Body::wrap))
    .service(HttpClientService::new(reqwest::Client::new()));
let transport = TowerTransport::new(service);
```

Service errors map to `TransportErrorKind::Other` and body read errors to
`TransportErrorKind::Body`. Both retain the original error as the source.
A classifier can refine these diagnostics without changing retry behavior:

```rust
use drand::client::{TowerTransport, TransportErrorKind};
use tower_worker_fetch::FetchService;

let transport = TowerTransport::new(FetchService::new()).with_classifier(|e| {
    let e = e.downcast_ref::<tower_worker_fetch::Error>()?;
    Some(if e.is_timeout() { TransportErrorKind::Timeout } else { TransportErrorKind::Other })
});
```

The client enforces its per-request timeout, so you can omit `tower::timeout`.
On Workers, `tower::timeout` would panic without a Tokio runtime.

The client, `HttpTransport` and their futures are `Send` on every supported
target. In a custom transport over a JavaScript API, wrap the single-threaded
JS future with `drand::client::assume_send`.

## Testing offline

Use [`TestChain`](https://docs.rs/drand/latest/drand/struct.TestChain.html)
to sign reproducible beacons and exercise the real verifier. With `client`,
pass the chain to `ClientBuilder::test_transport` to run without public relays.
Anyone with the seed can sign beacons for that chain. Use it only in tests
and demos.

## Security considerations

- **Trust root.** A `Verifier` is built from a `ChainInfo` that is built in (`chains::*`), parsed against an
  expected chain hash (`ChainInfo::from_json`), or constructed explicitly. Relay-supplied `/info` is never
  trusted by itself. drand's chain hash does not cover the scheme, but a mislabeled scheme can only make
  verification fail: the network signs one message per round, and no other scheme's message equals it
  without a SHA-256 collision.
- **Checks.** Every beacon is verified with a pairing check against the chain key. Points must use the one
  canonical encoding (exact length, canonical flags, coordinates below the field modulus, not infinity, in
  the prime-order subgroup), because the randomness is `sha256(signature bytes)`: two encodings of one point
  would let a relay choose between two "verified" values. Chained beacons must carry the right previous
  signature (the genesis seed at round 1); unchained beacons drop any previous signature. The round is part
  of the signed message, and `verify_round` also checks it against the requested round. Round 0 is rejected
  (relays serve the latest beacon for it).
- **What a relay can still do.** Withhold, delay, or answer "not found" for a round that is due. That only
  affects liveness, *if your application never moves to a different round after a failure*. Otherwise a
  relay that dislikes a published round can force a redraw. `fetch` reports such failures as retryable.
- **drand's own assumption.** A threshold of colluding League of Entropy nodes can learn rounds early. When
  committing to a future round (`Schedule::round_after`), leave at least one period of margin.
- **Not audited.**

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
