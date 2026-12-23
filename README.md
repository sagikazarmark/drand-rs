# drand-rs

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/drand-rs/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/drand-rs/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/drand-rs/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/drand-rs)
[![crates.io](https://img.shields.io/crates/v/drand?style=flat-square)](https://crates.io/crates/drand)
[![docs.rs](https://img.shields.io/docsrs/drand?style=flat-square)](https://docs.rs/drand)
[![Rust version](https://img.shields.io/crates/msrv/drand?style=flat-square)](https://crates.io/crates/drand)

**Fetch and verify public randomness from [drand](https://drand.love) in Rust.**

Each drand round publishes a signed message called a beacon. Anyone with the
chain's public key can verify the signature and reproduce the same 32 bytes of
randomness. Use the async client to fetch a beacon or verify one offline.

[Live demo](https://drand-rs-demo.mark-sagikazar.workers.dev/) · [Examples](crates/drand/examples/) · [Documentation](crates/drand/README.md) · [API reference](https://docs.rs/drand)

## Features

- 🔍 **Offline verification** — Check the round and BLS signature of a v1 or v2 beacon with a `no_std` + `alloc` verifier.
- 📡 **Relay failover** — Ask another relay if the first is slow or fails, and use the first response that verifies.
- ⏱️ **Round scheduling** — Find the round due at a given time or wait for a specific future round.
- 🔌 **Custom HTTP clients** — Use `reqwest`, a Tower service, or your own transport.
- 📓 **Durable draws** — Keep the same round across retries and replays in [Restate](https://restate.dev) handlers.
- 🧪 **Offline testing** — Sign reproducible test beacons and exercise the same verification path as a live chain.

## Crates

| Crate | Description | Version | Documentation |
|---|---|---|---|
| [`drand`](crates/drand/) | Verify beacons offline or fetch them from public relays. | [![crates.io](https://img.shields.io/crates/v/drand?style=flat-square)](https://crates.io/crates/drand) | [![docs.rs](https://img.shields.io/docsrs/drand?style=flat-square)](https://docs.rs/drand) |
| [`restate-drand`](crates/restate-drand/) | Commit to a round and wait for its beacon in a Restate handler. | [![crates.io](https://img.shields.io/crates/v/restate-drand?style=flat-square)](https://crates.io/crates/restate-drand) | [![docs.rs](https://img.shields.io/docsrs/restate-drand?style=flat-square)](https://docs.rs/restate-drand) |

## Quick start

Fetch the latest Quicknet beacon from a native Rust binary with HTTPS access.
For a fair draw, [commit to a future round](#security-considerations) instead
of choosing one after publication.

```bash
cargo add drand hex tokio --features drand/reqwest,tokio/macros,tokio/rt
```

In `src/main.rs`, build a client with Quicknet's built-in public key:

```rust
use drand::{chains, client::Client};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder(chains::quicknet()).build()?;
    let beacon = client.latest().await?;
    println!("Round {}: {}", beacon.round(), hex::encode(beacon.randomness()));
    Ok(())
}
```

```bash
cargo run
```

You'll see a round number and 64 hexadecimal digits. Look up that round in
the [explorer](https://drand-rs-demo.mark-sagikazar.workers.dev/) to compare
the verified value.

## Examples

Run these examples from the repository root:

| Example | Description | Run |
|---|---|---|
| [Verify](crates/drand/examples/verify.rs) | Check Quicknet round 1000 offline. | `cargo run -p drand --example verify` |
| [Fetch](crates/drand/examples/fetch.rs) | Fetch the latest beacon and wait for the next one. | `cargo run -p drand --example fetch --features reqwest,rustls` |

In the [browser demo](demo/README.md), edit a signature to see how the
WebAssembly verifier handles invalid input.

## Documentation

| I want to… | Start here |
|---|---|
| Check a beacon without network access | [Offline quick start](crates/drand/README.md#quick-start) |
| Calculate a future round | [`Schedule`](https://docs.rs/drand/latest/drand/struct.Schedule.html) |
| Configure a proxy or use Tower | [Bring your own HTTP client](crates/drand/README.md#bring-your-own-http-client) |
| Use a durable timer and retry the same round | [Restate quick start](crates/restate-drand/README.md#quick-start) |
| Test without public relays | [`TestChain`](https://docs.rs/drand/latest/drand/struct.TestChain.html) |

## Feature flags

### `drand`

| Feature | Default | Description |
|---|:---:|---|
| `bls12-381` | ✅ | Verify Quicknet and Default beacons. |
| `default-tls` | ✅ | Use the default TLS backend when `reqwest` is enabled. |
| `std` | | Convert `SystemTime` to `UnixTime`. |
| `client` | | Enable the async client and `std`. Supply a transport unless you enable `reqwest`. |
| `reqwest` | | Enable `client` with a built-in HTTP transport. |
| `tower` | | Enable `client` and adapt a Tower service. |
| `rustls` / `native-tls` | | Select a TLS backend for `reqwest`. |
| `test-chain` | | Sign test beacons. Enables `bls12-381`. |

With defaults disabled, enable `bls12-381` for verification and select a
[TLS backend](crates/drand/README.md#feature-flags) for native `reqwest` requests.

### `restate-drand`

The adapter always enables `drand`'s `bls12-381` and `client` features.
It forwards these [transport options](crates/restate-drand/README.md#feature-flags):

| Feature | Default | Description |
|---|:---:|---|
| `reqwest` | ✅ | Supply the built-in HTTP transport. |
| `default-tls` | ✅ | Use the default TLS backend for `reqwest`. |
| `rustls` / `native-tls` | | Select a TLS backend for `reqwest`. |
| `tower` | | Adapt a Tower service as the transport. |

## Platform support

| Platform | Support | Notes |
|---|---|---|
| Native Rust | Supported | The async client needs a Tokio runtime with timers. |
| Browser | Supported | The demo runs the verifier and client on single-threaded `wasm32-unknown-unknown`. |
| Cloudflare Workers | Unverified | The client builds for the same target and uses host `fetch` and timers. |
| WASI client | Unsupported | Use the verifier and [`drand::http`](https://docs.rs/drand/latest/drand/http/) with host HTTP APIs. |

## Security considerations

Use built-in chain parameters or check the chain hash against a trusted value.
A valid signature proves which beacon the chain signed. A relay can still
delay or withhold it.

For a draw, publish the chain and future round before the beacon is available.
**Retry that same round** on failure. Switching rounds would let a relay force a
redraw by withholding a result. The verifier has not been audited. See the
[trust assumptions and verification checks](crates/drand/README.md#security-considerations).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
