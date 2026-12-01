# ApexFoundry Rust Core — Disposable M1 Prototype

**Status:** Experimental M1 spike. Not production code and not an approved product implementation.

This crate is the first narrow proof of the Rust-first shared-core direction. It is intentionally isolated under `prototypes/` and has no third-party dependencies.

## What it tests

- A UI-independent Rust library that can be built as a native library and a WebAssembly-compatible `cdylib`.
- Explicit unit identity and data-quality flags.
- Preservation of raw values when normalized values are unavailable.
- Numeric summaries that reject unknown units, non-finite values, mixed units and samples marked unsuitable for calculation.
- A stable C ABI version probe for checking that both build targets expose the same contract version.

It does **not** implement Assetto Corsa acquisition, vehicle parsing, storage, IPC, Tauri, or product UI.

## Requirements

- Rust stable toolchain with Cargo.
- For the WebAssembly build: the `wasm32-unknown-unknown` target.

## Native verification

From this directory:

```powershell
cargo test --locked
cargo build --release --locked
```

The project currently has no external crates, so Cargo should not need to resolve third-party dependencies. Commit the generated `Cargo.lock` once the first native build is performed.

## WebAssembly build

Install the target:

```powershell
rustup target add wasm32-unknown-unknown
```

Build:

```powershell
cargo build --release --target wasm32-unknown-unknown --locked
```

The output should be under `target/wasm32-unknown-unknown/release/`. Inspect the resulting module's exports and confirm `apexfoundry_core_contract_version` is present. A successful compile alone does not establish browser performance or runtime parity.

## Prototype acceptance checks

- All unit tests pass on native Windows.
- Native release build succeeds.
- WebAssembly target build succeeds.
- The ABI contract version is identical across targets.
- No third-party dependency is introduced without a recorded license and maintenance review.
- Unknown or unverified source units remain excluded from numerical summaries.
- This prototype remains isolated; do not merge it into the product baseline until M1 review.

## Current execution limitation

The authoring environment used to prepare this initial scaffold did not have `rustc` or `cargo` installed. No build or test result is claimed yet. The first verification must be run on the Windows development machine with the toolchain versions recorded in the M1 evidence log.
