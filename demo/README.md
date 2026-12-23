# drand-rs demo

The randomness explorer is a standalone Dioxus workspace. The browser runs
the local [`drand`](../crates/drand) crate in WebAssembly, fetching from public
relays and verifying each beacon against the selected chain’s built-in key.
Cloudflare serves static assets only.

Quicknet publishes every three seconds and Default every thirty. The 16 × 16
grid shows the 256 bits of verified randomness, most significant bit first.
Look up a round or pause the feed to inspect it. Editing the signature pins
the round, so an incoming beacon cannot replace your input. **Reset** restores
the signature and **Go live** resumes the feed. If the relays are unavailable,
you can open a signed sample from the crate’s test fixtures.

The **Rust examples** tab uses `dioxus-code` to display the same
[fetch](src/fetch.rs) and [verify](src/verify.rs) functions the app runs.

## Development

From the repository root, run `devenv up demo:serve`. The first available
port starting at 8080 is used. The [devenv module](_devenv.nix) starts
`dx serve` and a Tailwind + daisyUI watcher. It supplies Rust, the wasm target,
`dx`, `wasm-bindgen`, Node.js, npm and the Playwright browsers.

In the devenv shell:

```sh
just demo test           # formatting, wasm Clippy and native tests
just demo build          # production bundle and Cloudflare Build Output
just demo e2e            # Chromium tests against the running dx server
just demo screenshots    # mobile, tablet and desktop PNGs in demo/build/screenshots
```

For the same startup sequence as CI:

```sh
devenv up -d demo:serve
devenv processes wait
devenv shell -- just demo e2e
devenv down
```

Playwright uses `PLAYWRIGHT_BASE_URL` (default `http://127.0.0.1:8080`).
The readiness check waits for `dx` to finish compiling. Tests set the browser
clock and intercept relay requests with [signed fixtures](../crates/drand/tests/data)
so the actual wasm verifier runs without depending on external services.
Reports are written to `demo/build/playwright`.

## Deployment

The [Deploy workflow](../.github/workflows/deploy.yaml) uses Cloudflare STS
with GitHub OIDC. The account must grant `sagikazarmark/drand-rs:ci.deploy`
access to deploy `drand-rs-demo`. Pushes to `main` deploy production.
Human-authored, same-repository pull requests get a named `pr-<number>` preview
and an updated PR comment. The GitHub environment links to the URL returned
by Cloudflare.

Wrangler skips custom builds for assets-only Workers. `just demo prepare-cloudflare`
therefore installs the locked npm dependencies and builds `demo/dist/public`
before the CLI runs. `just demo build` also packages the site into
`demo/.cloudflare/output/v1` and checks that it includes the entry page.

To deploy manually from `demo/` in an authenticated shell:

```sh
just build
npm exec -- cf deploy --prebuilt
```

For a named preview, run `just prepare-cloudflare` followed by
`npm exec -- cf previews deploy --preview-name my-preview`.
