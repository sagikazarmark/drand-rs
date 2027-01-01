set lazy
set default-list
set ignore-comments

# The demo app: `just demo <recipe>`, or `just <recipe>` in demo/.
mod demo

wasm := "wasm32-unknown-unknown"

# Check native-tls separately: it only changes reqwest's backend and would
# double the number of feature combinations on both targets.
powerset := "--workspace --feature-powerset --exclude-features native-tls"

# The client without reqwest (bring-your-own transport, `TowerTransport`): not
# an `--each-feature` combination, so `clippy`, `test` and `doc` run it explicitly.
no_reqwest := "-p drand --no-default-features --features client,tower,test-chain"

# Run all CI jobs.
ci: ci-lib demo::ci

# Check the library workspace.
ci-lib: check-workflows fmt check clippy test e2e package doc build audit deny

# Build the workspace.
build:
    cargo build --workspace --all-targets --locked
    cargo build --workspace --target {{ wasm }} --locked

# Check formatting.
fmt:
    cargo fmt --all --check

# Check feature combinations on native and WebAssembly targets.
check:
    cargo hack check {{ powerset }} --all-targets --locked
    cargo hack check {{ powerset }} --target {{ wasm }} --locked
    cargo check --workspace --no-default-features --features reqwest,native-tls --all-targets --locked

# Run Clippy.
clippy:
    cargo hack clippy --workspace --each-feature --all-targets --locked -- --deny warnings
    cargo hack clippy --workspace --each-feature --target {{ wasm }} --locked -- --deny warnings
    cargo clippy {{ no_reqwest }} --all-targets --locked -- --deny warnings

# Run the native test suite.
test:
    cargo hack test --workspace --each-feature --locked
    cargo test {{ no_reqwest }} --locked

# Run the end-to-end tests against a local Restate server.
e2e:
    test -x "${RESTATE_SERVER_BIN:?Run inside devenv or set RESTATE_SERVER_BIN}"
    cargo test -p restate-drand --test e2e --locked -- --ignored

# Build every crate from its packaged sources without uploading.
package:
    cargo publish --dry-run --workspace --locked --allow-dirty

# Build the documentation.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo hack doc --workspace --each-feature --no-deps --locked
    cargo doc --workspace --all-features --target {{ wasm }} --no-deps --locked
    cargo doc {{ no_reqwest }} --no-deps --locked

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check dependency advisories, bans, licenses and sources.
deny:
    cargo deny --workspace --all-features --locked check

# Validate GitHub Actions workflows.
check-workflows:
    actionlint .github/workflows/*.yaml

# Test with a temporary devenv process manager, or reuse the running stack.
e2e-lightpanda:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! devenv processes list >/dev/null 2>&1; then
        devenv up -d demo:serve lightpanda
        trap 'devenv down' EXIT
    fi
    devenv processes wait --timeout 600
    devenv shell -- just smoke-browser

# Run inside the development shell with the app and Lightpanda running.
smoke-browser:
    test -f demo/node_modules/@playwright/test/package.json || npm ci --prefix demo --ignore-scripts --no-audit --no-fund
    node demo/e2e/lightpanda.mjs
