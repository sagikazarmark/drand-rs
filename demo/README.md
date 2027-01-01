# drand-rs randomness explorer

**Use [drand-rs](../README.md) to verify public randomness in your browser.**

Watch live rounds or change one digit of a signature to see what the
WebAssembly verifier checks. No account or API key is required.

[Live demo](https://drand-rs-demo.mark-sagikazar.workers.dev/) · [Project](../README.md) · [Documentation](../crates/drand/README.md) · [API reference](https://docs.rs/drand)

[![Quicknet round 30000000 with its verified randomness, bit grid and signature editor](../docs/images/preview.png)](https://drand-rs-demo.mark-sagikazar.workers.dev/)

## Try it

1. Open the [explorer](https://drand-rs-demo.mark-sagikazar.workers.dev/).
   Quicknet publishes a new round every three seconds.
2. Enter `1000` and select **Look up**. The round stays fixed, and the
   verified randomness starts with `fe290bec`.
3. Change one digit in **BLS signature** and select **Verify signature**.
   You'll see **Verification failed**. The grid still shows the original
   verified value.
4. Select **Reset**, then **Verify signature**. The original signature
   passes. Select **Go live** to resume updates.
5. Switch to **Default · 30s** and expand **Previous signature** to see
   how a chained beacon refers to the previous round.

## Run locally

With [devenv](https://devenv.sh/) installed, run this from the repository root:

```bash
devenv up demo:serve
```

Open <http://127.0.0.1:8080> once the app compiles. If that port is in use,
open the URL printed by `dx serve`. Look for a **Verified** round and a
countdown to the next one.

In the devenv shell, run `just demo e2e` or `just demo screenshots` against
that server. To test the Nix-built site from a fresh checkout, run these
commands from the repository root in the devenv shell:

```bash
just demo build
npm ci --prefix demo --ignore-scripts
just demo e2e-production
```

Playwright starts Caddy and uses Chromium by default. Set `E2E_BROWSER`
to `firefox` or `webkit` to run the other CI profiles.

## How it works

The Dioxus app fetches beacons directly from public relays. Rust code in
your browser verifies each signature against the selected chain's built-in
key. The 16 × 16 grid shows the resulting 256 bits, most significant bit first.
Cloudflare serves only the static files.

The **Rust examples** tab shows the same [fetch](src/fetch.rs) and
[verify](src/verify.rs) functions the app runs. See [the feed](src/feed.rs)
for how the app switches between live updates and a fixed round.

## Troubleshooting

If no relay returns a verified beacon, select **Open offline sample** to try
the signature editor with a [signed fixture](../crates/drand/tests/data/).
The sample is a historical round, independent of the live feed.
