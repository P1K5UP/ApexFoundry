# ApexFoundry Rust Core — Disposable M1 Prototype

**Status:** Experimental M1 spike. Not production code and not an approved product implementation.

This crate is the first narrow proof of the Rust-first shared-core direction. It is intentionally isolated under `prototypes/` and has no third-party dependencies.

## What it tests

- A UI-independent Rust library that can be built as a native library and a WebAssembly-compatible `cdylib`.
- Explicit unit identity and data-quality flags.
- Preservation of raw values when normalized values are unavailable.
- Numeric summaries that reject unknown units, non-finite values, mixed units and samples marked unsuitable for calculation.
- A stable C ABI version probe for checking that both build targets expose the same contract version.

It does **not** implement vehicle parsing, storage, Tauri integration, process supervision, or product UI. Separate disposable Windows-only binaries probe read-only AC acquisition and a secured named-pipe IPC service; neither is production code.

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

These results confirm compilation and the current unit tests. Native/WebAssembly execution parity for the deterministic aggregation benchmark was subsequently verified; see the benchmark results section below. The timings remain microbenchmark evidence only.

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


## Read-only AC acquisition spike (Windows)

This binary is a separate, disposable acquisition experiment. It opens only the original AC2014 physics mapping with read access, performs the documented UDP handshake/subscription on localhost port 9996, and reports counters. It does not write to simulator memory, save payloads, or require driving.

Build and run while AC2014 is open in an active session (the car can remain stationary in the pits):

```powershell
cargo build --release --locked --bin ac-acquisition-spike
cargo run --release --locked --bin ac-acquisition-spike -- 30
```

The optional duration is 5–300 seconds; default is 30. The probe reports shared-memory sample cadence and packet-ID progression, UDP packet counts and receive intervals, bounded-queue overflows, and scheduler misses. It uses separate acquisition threads and a bounded in-memory channel. No payloads are persisted.

Safety and interpretation limits:
- The shared-memory mapping is opened with FILE_MAP_READ only. The probe reads the first 32 bytes of a 580-byte view.
- Shared-memory reads are best-effort snapshots; AC may update fields during a copy, so multi-field atomicity is not claimed.
- UDP packets are counted as RTCarInfo only when length is 328 bytes and the first byte is 'a'. The payload is not decoded or stored.
- Local monotonic receive/read timestamps are not simulator timestamps and do not establish packet age or zero packet loss.
- This is a short acquisition-path prototype, not an end-to-end performance benchmark or production adapter.
- If the game is not in an active session or UDP telemetry is unavailable, the probe reports the relevant connection failure; it must not be interpreted as proof that the interface is unsupported.
- No further on-track driving is requested. A stationary active session is sufficient for this check.


### Acquisition spike correction

The first owner run exposed two harness defects: the main collector exited early when both worker threads failed to connect, and Windows UDP `ConnectionReset` (WSAECONNRESET / 10054) was treated as fatal during the handshake. Both are corrected on the prototype branch:
- the collector now honours the full requested capture duration even when a source is unavailable;
- UDP connection-reset indications during handshake/receive are treated as transient no-data conditions, allowing the bounded handshake retry window to complete;
- the output should therefore report the actual capture duration and preserve the source-unavailable status rather than ending at 0.00 seconds.

The first run itself yielded no telemetry and is not an acquisition pass. The shared-memory error indicates the named mapping was absent at the time of the run. Before the next attempt, verify AC2014 is open, fully loaded into an active session, and that the three mappings are visible with the existing PowerShell probe. No driving is needed; remain stationary in the pits. Then rerun the Rust spike.


### Native AC acquisition spike — verified on Windows 10 (2026-12-01)

The owner ran the corrected Rust acquisition binary for 30 seconds with AC2014 in an active session. Results:
- Read-only `Local\\acpmf_physics` mapping opened successfully.
- 3,001 shared-memory samples; all 3,001 packet IDs were distinct and increasing.
- Observed cadence: 100.0 samples/s over 30.000 seconds; zero missed 100 Hz schedule slots.
- UDP handshake and subscription succeeded; 3,455 valid 328-byte RTCarInfo packets; zero other/malformed packets.
- Mean UDP receive interval 8.680 ms; maximum observed gap 29.792 ms.
- Bounded queue capacity 8,192; zero enqueue overflows.
- Full capture elapsed 30.01 seconds.

**Result:** PASS for the tested native Rust acquisition path on this Windows 10 / AC2014 installation. Shared-memory polling and UDP reception operated concurrently at the prototype's intended rates without reported scheduler misses or queue overflow. This does not prove zero UDP packet loss, atomic shared-memory snapshots, simulator timestamp accuracy, reconnect recovery, or compatibility with other AC builds/mods. The spike remains disposable prototype code, not an approved production adapter.


## M1 companion IPC framing prototype

The shared Rust prototype now includes `src/companion_protocol.rs`, a transport-independent binary frame codec for the planned desktop-host/companion named-pipe protocol.

- Protocol version: 1.
- Four-byte little-endian length prefix.
- Eight-byte fixed header after the prefix: version, message type and nonzero request ID.
- Maximum frame payload: 4,096 bytes.
- Strict rejection of undersized, oversized, truncated, trailing, unknown-type, unsupported-version and zero-request-ID frames.
- No JSON parser or third-party dependency is introduced.

The Windows-only transport implementation is in `src/bin/companion-service.rs`. It obtains the current logon SID from the process token, builds an explicit protected DACL for that SID, creates the named pipe with `PIPE_REJECT_REMOTE_CLIENTS` and a first-instance flag, and handles bounded frames. `src/bin/companion-malformed-client.rs` exercises basic malformed-connection rejection.

The companion now integrates the read-only acquisition controller in `src/ac_capture.rs`. Explicit StartCapture requests launch independent workers for the AC2014 physics shared-memory mapping and local UDP remote-telemetry stream. Session status reports each source's state, sample/packet counters, scheduler misses, latest raw physics fields and monotonic source timestamps measured from one capture start. Stop and shutdown stop and join the workers. This prototype does not persist telemetry payloads and does not write to simulator memory.

The updated `companion-smoke-client` verifies health, idle status, capture start, active status, stop, restart with a new capture ID, second stop and orderly shutdown. When AC2014 is not running, source states should report unavailable after their connection attempts; this does not prevent the client from verifying lifecycle semantics. With AC2014 active, the source states should progress to active and counters should increase. The smoke client checks the lifecycle and response framing, not the accuracy of all telemetry channels.


Run the expanded Rust test suite from `prototypes/rust-core`:

```powershell
cargo test --locked
```


## Windows companion live-acquisition smoke test

On the Windows development machine, pull the current prototype branch and run from `prototypes/rust-core`:

```powershell
cargo fmt
cargo test --locked
cargo build --release --locked --bins
```

For the primary live-source test, open AC2014 and enter an active session. Remaining stationary in the pits is sufficient; no driving is required.

Open two PowerShell terminals in `prototypes/rust-core`.

Terminal 1 — start the companion service:

```powershell
cargo run --release --locked --bin companion-service
```

Terminal 2 — exercise the complete capture lifecycle:

```powershell
cargo run --release --locked --bin companion-smoke-client
```

The smoke client checks health and idle status, starts capture, waits nine seconds for the UDP handshake retry window, checks active status and counters, stops, starts again with a new capture ID, stops again, and requests orderly service shutdown. With AC2014 active, expected source state is `2` for both physics and UDP, with increasing physics samples and valid UDP packets. Source-state values are: `0` not started, `1` connecting, `2` active, `3` unavailable, `4` error. If a source does not reach state 2, report the exact output; do not infer that the whole capture is healthy from the other source.

An optional inactive-session check can be performed with AC2014 closed. Capture lifecycle should still start and stop cleanly, while source health reports unavailable or remains connecting during the short smoke window.

This is an in-memory acquisition proof only. It does not write telemetry files, provide durable recording, or modify simulator memory. The capture-active flag indicates that acquisition workers are supervised, not that telemetry is safely recorded.

The pipe DACL is constructed from the current process token's logon SID and is protected; the pipe rejects remote clients. These are implementation claims to be inspected and tested, not a completed security verdict. Cross-logon denial, practical remote rejection, slow-client/flood resilience and crash-orphan behaviour remain open.

### Malformed-frame recovery check

With the companion service running in Terminal 1, use Terminal 2 to send a deliberately invalid frame:

```powershell
cargo run --release --locked --bin companion-malformed-client
```

The service should log that the client was rejected (invalid payload length) and continue listening rather than exit. Then, in Terminal 2, run the valid smoke client:

```powershell
cargo run --release --locked --bin companion-smoke-client
```

The valid client should still complete the full health/session/capture/shutdown exchange. This checks basic malformed-frame connection isolation and service-loop recovery. It is not a slow-client/denial-of-service test or an ACL security test.

## Native SQLite storage feasibility spike (M1)

The native-only module `src/storage_spike.rs` and binary `sqlite-storage-spike` are disposable experiments, not production storage APIs. SQLite is bundled locally through the Rust binding; no database server, hosted service, subscription or paid licence is required. The dependency is intentionally excluded from the WebAssembly target. The benchmark executable is also opt-in through the `sqlite-storage-spike` Cargo feature, so ordinary native and WebAssembly builds do not try to compile this native-only tool.

From `prototypes/rust-core` on Windows PowerShell:

```powershell
cargo test
cargo run --release --features sqlite-storage-spike --bin sqlite-storage-spike -- .\apexfoundry-storage-test.sqlite 250000 1000
```

The first dependency resolution will update `Cargo.lock`; review and commit that generated lockfile after the dependency/license inventory. The initial test command intentionally omits `--locked` until the lockfile has been generated from the exact dependency graph. Subsequent verified runs should use `--locked`.

The benchmark creates a uniquely identified synthetic session, commits samples in bounded batches (default 1,000), and runs a dedicated reader thread with one persistent read-only connection while the writer continues committing. The reader repeatedly queries the latest committed time range through WAL. It reports committed row count, simultaneous reader query/row counts, write throughput, database size after WAL checkpoint and `PRAGMA integrity_check`. A successful run requires the reader to have completed queries and observed rows during the write run. The default workload is 250,000 synthetic speed observations at 125 Hz-equivalent timestamps. It does not read simulator data.

Schema v1 stores session state, batch commit boundaries/counts, raw IEEE-754 value bits, optional normalized values, unit codes and quality flags. A batch ledger row and all its samples are committed in one SQLite transaction. Raw float bits are retained separately so special IEEE-754 representations are not silently coerced by SQLite numeric storage. The schema is a feasibility fixture only; it is not yet the approved canonical physical schema.

Initial checks cover migration, atomic batch insertion, ordered timestamps, raw-bit/quality preservation, explicit incomplete-session state and SQLite integrity. Still required before an SQLite recommendation: repeated-run and larger representative multi-channel workload; measured query latency, memory and queue/backpressure; forced process termination during an uncommitted transaction; reopen/recovery and incomplete-session reconciliation; truncation/corruption failure-mode assessment; disk-full/busy handling; dependency/license inventory; agreed workload thresholds. Do not interpret the current prototype as passing those outstanding gates.


### Initial Windows 10 SQLite benchmark — 2026-12-02

The project owner ran the default synthetic workload on the Windows 10 development machine using the release build and the opt-in `sqlite-storage-spike` feature:

- Requested and committed: 250,000 samples.
- Batch size: 1,000 (250 committed batches).
- Indexed read queries: 250, using a separate read-only connection between write batches.
- Elapsed time: 1.297 seconds.
- Reported write throughput: 192,786 samples/second.
- Database size after WAL checkpoint: 20,623,360 bytes (approximately 19.7 MiB).
- `PRAGMA integrity_check`: `ok`.

**Interpretation:** initial feasibility result is encouraging. It confirms the prototype wrote the requested rows and the resulting database passed SQLite's integrity check for this run. It is not a sustained concurrent reader/writer test: reads occur between write batches, and the workload contains one synthetic channel. It does not measure peak memory, queue/backpressure, forced termination, crash recovery, corruption handling, disk-full behaviour or production latency. Repeated runs and representative multi-channel workloads are still required before setting an architecture recommendation.

The Rust core `Cargo.lock` was generated and committed as `989abf8` (`build(storage): lock SQLite prototype dependencies`). The temporary benchmark database is local test output and must not be committed.


### Forced-termination and recovery test

The opt-in `sqlite-crash-recovery` binary uses a separate synthetic database and a child process to test an actual process termination while a batch transaction is open. The parent creates and commits a 100-sample baseline batch. The child stages another 1,000-sample batch, signals that it has reached the pre-commit point, and waits. The parent then forcibly terminates the child, reopens the database, checks integrity and verifies that the committed baseline remains while the uncommitted child batch is absent.

The recovery step explicitly calls `reconcile_interrupted_sessions`, which marks sessions left in the `recording` state as `incomplete` and writes a startup-reconciliation event. This function is a prototype recovery policy; it must only be called during single-writer application startup after confirming no legitimate writer is still active.

Run from `prototypes/rust-core` with a **new database filename that does not already exist**:

```powershell
cargo test --locked
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-crash-recovery -- .\\apexfoundry-crash-recovery-test.sqlite
```

The harness refuses to overwrite an existing database. It terminates only its own synthetic child process; it does not touch the desktop app, Assetto Corsa, or the earlier benchmark databases. Expected checks: child terminated at the staged-transaction checkpoint; exactly 100 previously committed samples remain; the uncommitted batch is absent; the session transitions from `recording` to `incomplete`; one reconciliation event is recorded; and `PRAGMA integrity_check` returns `ok`.

This is a controlled process-termination test, not a power-loss test. It does not prove behaviour under sudden hardware power failure, storage-device failure, disk-full conditions, filesystem corruption, or every possible termination point. Run it repeatedly with fresh filenames before accepting recovery behaviour.


### Representative multi-channel concurrent benchmark

The opt-in `sqlite-multichannel-benchmark` binary exercises the existing storage schema with a deterministic synthetic workload across 12 distinct field IDs. Its defaults are 25,000 time frames × 12 channels (300,000 scalar observations), committed in batches of 250 frames (3,000 rows per transaction). A persistent read-only connection queries recent time ranges while the writer commits.

The harness reports:
- Expected and committed observation counts.
- Concurrent reader query count and rows observed.
- Overall write throughput and p50/p95/p99 write-commit latency.
- p50/p95/p99 read-query latency.
- Database size after WAL checkpoint and SQLite integrity result.

Run from `prototypes/rust-core` with a **new database filename**:

```powershell
cargo test --locked
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-multichannel-benchmark -- .\\apexfoundry-multichannel-test.sqlite
```

Optional positional arguments are database path, frame count and batch size in frames. For example, `... -- .\\benchmark-large.sqlite 50000 250` runs 50,000 frames. The database path must not already exist.

The synthetic channels are workload shapes only, not claims about validated Assetto Corsa channel units or semantics. This direct synchronous-writer harness does **not** measure acquisition-queue/backpressure or process memory; those require a separate bounded-queue and resource-observation experiment. Record hardware, workload arguments and the full output for each owner run.

### Owner-verified repeated 12-channel benchmark — Windows 10 (2026-12-02)

The owner repeated the identical default workload using a fresh database:

- 25,000 frames × 12 channels; 300,000 / 300,000 rows committed.
- Batch size: 250 frames (3,000 rows per transaction).
- Concurrent reader: 246 queries; 295,200 rows observed across bounded recent-window queries.
- Write phase: 0.427 seconds; 702,120 rows/second.
- Write-commit latency p50/p95/p99: 3,646 / 11,554 / 12,979 µs.
- Read-query latency p50/p95/p99: 277 / 434 / 474 µs.
- Database after WAL checkpoint: 23,875,584 bytes.
- `PRAGMA integrity_check`: `ok`.

Compared with the first run, write throughput differed by less than 1%; database size was identical. Read/write latency percentiles were also close. This is encouraging repeatability across two runs, not a statistically robust performance characterization. Both runs use the same machine, software build and synthetic workload.

### Owner-verified 12-channel concurrent benchmark — Windows 10 (2026-12-02)

The project owner ran the default synthetic multi-channel workload:

- 25,000 frames × 12 channels = 300,000 expected observations.
- Batch size: 250 frames (3,000 rows per transaction).
- Rows committed: 300,000 / 300,000.
- Persistent concurrent reader: 237 queries; 284,400 rows observed across its bounded recent-window queries.
- Elapsed write phase: 0.430 seconds; reported throughput: 697,095 rows/second.
- Write-commit latency: p50 3,640 µs; p95 11,272 µs; p99 13,681 µs.
- Read-query latency: p50 280 µs; p95 421 µs; p99 484 µs.
- Database size after WAL checkpoint: 23,875,584 bytes.
- `PRAGMA integrity_check`: `ok`.

**Interpretation:** this run demonstrates full committed-row preservation and concurrent indexed reads for the tested synthetic 12-channel workload on the owner's Windows 10 machine. Reader rows observed are a count across bounded, overlapping queries, not a unique-row coverage target. The benchmark is a short in-memory-generated write workload; it does not measure acquisition queue/backpressure, peak process memory, sustained long-duration ingestion, or disk-full/corruption behaviour. The result is a feasibility datapoint, not a production performance guarantee.

The first run emitted one compiler warning for unnecessary parentheses; the source was cleaned up in a follow-up commit. The warning did not affect the completed benchmark result.

### Graceful close/reopen verification

The opt-in `sqlite-graceful-reopen` binary creates a fresh synthetic database, writes and completes a 10,000-sample session, closes the SQLite connection, reopens the database, and verifies the completed state, sample count and `PRAGMA integrity_check`. It refuses to overwrite an existing database.

Run from `prototypes/rust-core` with a fresh filename:

```powershell
cargo test --locked
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-graceful-reopen -- .\\apexfoundry-graceful-reopen-test.sqlite
```

This checks orderly application-level close and reopen. It is separate from the forced-termination harness and does not simulate power loss.

### Owner-verified graceful close/reopen — Windows 10 (2026-12-02)

The project owner ran `sqlite-graceful-reopen` against a fresh synthetic database:

- A 10,000-sample session was written and marked `complete`.
- The session state before close was `complete`; all 10,000 samples were present.
- After closing and reopening the database, the session remained `complete` and all 10,000 samples were still present.
- `PRAGMA integrity_check` returned `ok`.

**Result:** PASS for the tested graceful close/reopen path on the Windows 10 development machine. This verifies orderly connection close and subsequent database reopen for this workload; it does not establish power-loss durability or cover storage-device/filesystem failures.

### Owner-verified forced-termination recovery — Windows 10 (2026-12-02)

The project owner ran `sqlite-crash-recovery` against a fresh synthetic database:

- Child process was forcibly terminated after the harness confirmed the 1,000-row batch was staged inside an open transaction and before commit.
- The previously committed 100-sample baseline remained present.
- The uncommitted child batch was absent after reopening.
- Session state was `recording` before startup reconciliation and `incomplete` afterwards.
- Exactly one `startup_reconciliation` integrity event was recorded.
- `PRAGMA integrity_check` returned `ok`.

**Result:** PASS for this controlled process-termination scenario on the tested Windows 10 machine. This demonstrates rollback of the uncommitted SQLite transaction and the prototype's explicit interrupted-session reconciliation path. It is not a power-loss, storage-device-failure, corruption, disk-full or filesystem durability guarantee. Repeat runs with fresh database paths and separate graceful-close/reopen tests remain outstanding.

### Sustained reader/writer benchmark update

The benchmark executable now keeps one read-only SQLite connection open in a dedicated reader thread while the main thread commits batches. The reader polls the latest committed timestamp and queries a bounded recent time range. It reports the number of reader queries and rows observed, and fails the run if the reader did not observe data. This replaces the earlier interleaved-reader-only measurement for subsequent runs. The 2026-12-02 initial result above remains explicitly labelled as the earlier baseline and must not be presented as a sustained concurrency result.


### Owner-verified extended 12-channel workload — Windows 10 (2026-12-02)

The owner ran the same synthetic 12-channel benchmark at ten times the default frame count, using a fresh database and a batch size of 250 frames:

- 250,000 frames × 12 channels = 3,000,000 expected observations; all 3,000,000 committed.
- Batch size: 250 frames (3,000 rows per transaction).
- Persistent concurrent reader: 2,643 queries; 3,171,600 rows observed across bounded, potentially overlapping recent-window queries.
- Elapsed write phase: 4.490 seconds; reported throughput: 668,201 rows/second.
- Write-commit latency p50/p95/p99: 3,862 / 11,556 / 12,278 µs.
- Read-query latency p50/p95/p99: 277 / 425 / 554 µs.
- Database after WAL checkpoint: 249,565,184 bytes.
- `PRAGMA integrity_check`: `ok`.

**Interpretation:** all expected observations were committed and the database passed its integrity check. Throughput was approximately 4.1% lower than the two default-workload runs (697,095 and 702,120 rows/s), while p95 read latency remained below 0.5 ms and p95 commit latency was about 11.6 ms. The database grew to approximately 238 MiB for 3 million observations. This is a useful longer-duration workload datapoint, not a production guarantee.

The repeated default run and this extended run still use a direct synchronous writer. Queue/backpressure and peak memory are explicitly unmeasured; a dedicated bounded acquisition-to-storage worker experiment remains required. The reader's observed-row count is cumulative across potentially overlapping queries, not a unique-row count.


### Bounded acquisition-to-storage queue benchmark

The opt-in `sqlite-queue-benchmark` binary exercises a producer feeding synthetic 12-channel telemetry batches into a bounded, eight-batch queue. A dedicated writer thread owns its SQLite connection and commits each batch transactionally. When the queue is full, the producer waits and retries; this deliberately applies backpressure rather than dropping observations.

Run from `prototypes/rust-core` with a fresh database path:

```powershell
cargo test --locked --features sqlite-storage-spike
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-queue-benchmark -- .\\apexfoundry-queue-test.sqlite 25000 250
```

Arguments are database path, frame count and batch size in frames. Defaults are 250,000 frames and 250 frames per batch. Each frame generates 12 synthetic observations. The harness reports committed and read-back rows, queue capacity/high-water mark, full-queue retries, producer wait time, zero-drop blocking policy, write throughput, commit latency percentiles, database size and SQLite integrity.

The queued-memory figure is an estimate of sample-buffer payload at the observed queue high-water mark. It excludes allocator overhead, channel bookkeeping, the batch currently being written, SQLite page cache/WAL buffers, thread stacks and the rest of the process. It is not process working-set or peak-RSS measurement. The synthetic producer runs as fast as it can generate batches; this is a queue saturation/stress test, not a model of the exact AC acquisition cadence. It does not measure live simulator capture or prove production losslessness.

Use a new database filename for every run; the harness refuses to overwrite an existing file. Record full output and the machine/build context. A successful run must commit and read back every expected row and return `integrity_check: ok`.

### Controlled slow-writer queue saturation test

The `sqlite-queue-benchmark` accepts an optional fourth argument, `writer_delay_ms`, which sleeps in the dedicated writer thread before each batch transaction. This is a deterministic stress control for verifying that a slower consumer causes producer backpressure rather than silent sample loss. It is not a simulation of a particular disk or filesystem.

Run with a **new database filename**. Example: 25,000 frames × 12 channels, 250 frames per batch, and a 10 ms artificial delay per batch:

```powershell
cargo fmt --check
cargo test --locked --features sqlite-storage-spike
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-queue-benchmark -- .\\apexfoundry-queue-slow-writer.sqlite 25000 250 10
```

The optional delay is bounded to 0–60,000 ms; omitted or zero means no artificial delay. The benchmark reports the delay, full-queue retries, producer wait, committed/read-back rows and integrity. The outstanding high-water count includes batches waiting in the bounded channel plus a batch already received by the writer; therefore it can be one greater than the channel's eight waiting-batch capacity. Its memory estimate uses this outstanding count and remains only an estimate of sample-buffer payload, not process working-set memory.

Acceptance for this stress case: all expected rows are committed and read back, zero batches/samples are dropped, queue occupancy remains bounded by the eight waiting slots plus at most one in-flight writer batch, producer backpressure is observed when the writer is deliberately slowed, and `PRAGMA integrity_check` returns `ok`. This validates the prototype's blocking backpressure behaviour for the tested workload; it is not a power-loss, disk-full, corruption, or production performance guarantee.


## Owner-verified bounded-queue and slow-writer results (Windows 10, 2026-12-02)

The dedicated writer/queue harness was exercised with synthetic 12-channel data. These are prototype measurements on one Windows 10 development machine, not production guarantees.

### Sustained 12-million-observation run

- 1,000,000 frames × 12 channels = 12,000,000 expected observations; all 12,000,000 committed and read back.
- Eight waiting-batch queue capacity; outstanding high-water mark 9 (queued plus a batch potentially in flight).
- 33,589 queue-full retries; 20,257.546 ms producer backpressure; zero dropped batches/samples.
- 28.095 seconds; 427,117 observations/s.
- Commit latency p50/p95/p99: 4.267 / 13.702 / 15.180 ms.
- Database after checkpoint: 1,026,256,896 bytes; integrity check: `ok`.

The high-water statistic includes the writer's in-flight batch and is not the channel's waiting-slot occupancy. The estimated queue payload is not process working-set memory.

### Controlled slow-writer run

Command:

```powershell
cargo run --release --locked --features sqlite-storage-spike --bin sqlite-queue-benchmark -- .\\apexfoundry-queue-slow-writer.sqlite 25000 250 10
```

- 25,000 frames × 12 channels = 300,000 expected observations; all 300,000 committed and read back.
- Artificial writer delay: 10 ms per batch; eight waiting-batch capacity; outstanding high-water mark 8.
- 2,524 queue-full retries; 1,333.358 ms producer backpressure; zero dropped batches/samples.
- 1.636 seconds; 183,319 observations/s.
- Commit latency p50/p95/p99: 3.770 / 12.178 / 13.377 ms.
- Database after checkpoint: 23,879,680 bytes; integrity check: `ok`.

**Assessment:** bounded blocking backpressure behaved as intended under the tested synthetic workloads: the producer slowed when the writer could not keep up, every expected observation was committed/read back, and no drops were reported. The 12-million-observation run is a sustained synthetic stress test; the slow-writer run deliberately introduces a 10 ms delay before each batch. Neither measures process RSS or proves behaviour under power loss, disk exhaustion, arbitrary database corruption, or hardware failure.

### M1 storage feasibility recommendation

**Recommendation: SQLite is suitable as the initial local persistence candidate, subject to production safeguards.** Evidence includes atomic batched transactions, concurrent read-only queries, repeatable 12-channel workloads, a bounded dedicated-writer queue with blocking backpressure, orderly reopen, and controlled process-termination recovery with incomplete-session reconciliation. Keep raw observations, normalized values, units, quality, provenance and timebases distinct. Before product release, implement and test disk-full/busy handling, corrupt/truncated database failure behaviour, process-level memory limits, single-writer ownership/startup reconciliation, migrations and backup/export recovery. This recommendation does not approve the disposable prototype as production code.
