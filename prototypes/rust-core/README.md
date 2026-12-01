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

## Verified Windows build (2026-12-01)

The project owner ran the following successfully on the Windows development machine:

- Rust/Cargo 1.100.1; rustup 1.29.3.
- `cargo test --locked`: 8 passed, 0 failed.
- `cargo build --release --locked`: passed.
- Installed `wasm32-unknown-unknown` and built the release target successfully.

These results confirm compilation and the current unit tests. They do not yet demonstrate execution parity or performance parity between native and WebAssembly.

## Native throughput benchmark

Run the deterministic benchmark in a release build:

```powershell
cargo run --release --locked --example throughput
```

It exercises `summarize()` with 1,000, 10,000 and 100,000 samples, includes a small deterministic proportion of rejected observations, performs warm-up iterations, and reports elapsed time, nanoseconds per call and processed samples per second.

Record the CPU model, Windows version, Rust version, power mode, and complete console output. Close other CPU-intensive applications first. Run the command three times and retain all three outputs; do not report only the best run.

**Benchmark limitation:** this is a microbenchmark of one aggregation function. It is not a full telemetry pipeline benchmark, does not measure acquisition latency or UI rendering, and cannot by itself justify a native-versus-WASM performance conclusion. WebAssembly runtime benchmarking and deterministic cross-target output comparison remain the next acceptance gate.
