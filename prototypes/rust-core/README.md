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

## Native and WebAssembly parity/throughput benchmark

The shared Rust benchmark entry point `apexfoundry_core_run_benchmark` constructs the same deterministic workload and calls the real `summarize()` implementation. It is exported through a narrow C ABI for this disposable experiment; it is not a product API.

Build both targets:

```powershell
cargo build --release --locked
cargo build --release --target wasm32-unknown-unknown --locked
```

Run the native harness:

```powershell
cargo run --release --locked --example throughput
```

Run the WebAssembly module in Node.js:

```powershell
node .\\examples\\wasm-benchmark.mjs
```

Both harnesses use 1,000, 10,000 and 100,000 samples, deterministic rejected observations, and the same iteration counts. The WASM harness performs warm-up calls and five timed repetitions. Compare checksums for exact equality (six decimal places are printed); compare timings cautiously because native and WASM runtimes, JIT behaviour, and process overhead differ.

Record CPU model, Windows version/build, Rust version, Node version, power mode, and all output. Close CPU-intensive applications. Run each harness three times and retain all outputs; do not report only the best run.

**Benchmark limitation:** this is a microbenchmark of one aggregation function with workload allocation included. It is not a full telemetry pipeline benchmark and does not measure acquisition latency, IPC, storage, or UI rendering. It cannot alone justify a production architecture or performance guarantee.
