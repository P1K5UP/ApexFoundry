# M1 — Technology Options and Benchmark Plan

**Status:** Comparative assessment and recommended direction; no implementation technology is approved yet.

## 1. Constraints that drive the comparison

- Windows 10 and Windows 11 are the first desktop targets.
- The local companion must read Windows named shared memory and receive UDP without modifying the simulator.
- Capture must continue if the UI freezes, a chart is recalculated, or the browser tab is closed.
- The desktop and browser interfaces must use the same engineering rules and data model.
- The browser interface should remain deployable as static files; GitHub Pages cannot host the local simulator bridge or a server-side database.
- The project should avoid large paid services and unnecessary runtime dependencies.
- The first release is local-first and must not require accounts or cloud storage.

## 2. Engineering-core and interface options

### Option A — Shared JavaScript core, native local companion

- Put domain models, unit conversion, telemetry alignment, lap analysis and engineering calculations in UI-independent JavaScript modules.
- Run the same modules in browser workers and in the desktop application's embedded web runtime.
- Keep simulator memory access, UDP reception, durable capture and local file operations in a native Windows companion.
- Expose a narrow local API to the UI. The UI cannot directly access simulator memory or arbitrary UDP sockets.

**Advantages:** one implementation of the engineering rules; browser and desktop can use the same code; fits a static browser interface; avoids a separate WebAssembly toolchain initially.

**Risks:** large data sets and CPU-heavy analysis must be benchmarked; JavaScript must not become entangled with the UI; the local service still needs a secure browser boundary; background capture must not depend on a live browser tab.

### Option B — Native shared core with browser/WebAssembly build

- Implement domain logic in a portable native language.
- Expose it to the desktop companion and compile the same core to WebAssembly for browser analysis.

**Advantages:** strong separation from UI; native performance; one core implementation can serve both environments.

**Risks:** more complex build, debugging, memory and serialization boundaries; some platform APIs must stay outside the portable core; toolchain and dependency licensing need review. The extra complexity is not justified unless benchmarks show Option A is insufficient.

### Option C — Separate native and browser implementations

- Implement the core in a native language and reimplement calculations in browser JavaScript.

**Assessment:** reject as the default. It creates two sources of truth and risks calculation drift. It should only be used for clearly separate presentation-only logic, never duplicated engineering calculations.

**Recommendation:** begin the technology evaluation with Option A as the simplest shared-core candidate. Keep Option B as a measured fallback if real workloads demonstrate a material performance or reliability need. Do not select Option C for engineering logic.

## 3. Local companion language options

| Candidate | Strengths | Risks / costs | Preliminary assessment |
|---|---|---|---|
| C# / .NET | Strong Windows integration; direct support for memory-mapped files, UDP, async I/O and structured diagnostics; good desktop packaging options | Runtime/deployment footprint; must check supported Windows versions and WebView/host packaging; core should not become UI-dependent | **First benchmark candidate** |
| C++ | Fine-grained control over Windows APIs, memory and high-rate acquisition; can build a small native executable | More implementation and memory-safety burden; harder diagnostics/maintenance; packaging and safe concurrency need care | Benchmark as performance reference or if C# misses measured requirements |
| Python | Fast prototyping and accessible binary/data processing; mature analysis ecosystem | Runtime/package distribution, interpreter compatibility and GIL/concurrency considerations; less attractive for a robust always-on Windows capture service | Useful for investigation tools and offline experiments; benchmark only if a concrete advantage emerges |

This is a shortlist, not a decision. A short C# and C++ acquisition comparison should use the same read-only test workload and representative data. Python should remain available for analysis tooling but should not become a mandatory installed runtime without a clear benefit.

## 4. Desktop shell options

| Option | Benefits | Trade-offs |
|---|---|---|
| .NET desktop host with WebView2 | Native Windows lifecycle and packaging; web UI can be reused; direct integration with a .NET companion | Windows-specific; WebView2 runtime availability and distribution need explicit handling |
| Tauri-style native shell | Small shell around web UI; native command boundary | Adds a Rust toolchain and another technology; Windows webview runtime and plugin permissions need evaluation |
| Electron | Mature web desktop ecosystem and broad tooling | Bundles a full browser runtime and tends to increase package size and memory footprint; likely excessive for the initial local-first app |

**Preliminary preference:** evaluate a .NET Windows host with a reusable web UI first. Do not commit until a packaging prototype demonstrates clean Windows 10/11 installation, update and recovery behaviour. Electron is not the preferred default because of its additional runtime footprint.

## 5. Local API and browser access

The browser cannot directly open the simulator's Windows shared-memory mappings. A local companion is mandatory for live capture.

A loopback API is a candidate for browser-to-companion communication, but it must be treated as a security boundary:
- listen on loopback only;
- authenticate local UI connections with a per-launch secret/capability;
- validate allowed origins and reject unexpected cross-origin requests;
- expose only the required project/session operations;
- do not expose arbitrary filesystem paths, shell commands or simulator writes;
- separate read-only monitoring from user-confirmed import/export operations.

A desktop-only named-pipe design can reduce browser exposure but requires a separate bridge for a browser interface. Compare both options in the prototype. The static hosted interface should remain usable for offline import/analysis; live access is available only when the local companion is running and the browser has explicitly connected.

## 6. Storage options

| Option | Best use | Risks / questions |
|---|---|---|
| SQLite or another embedded relational database | Project metadata, session indexes, channel definitions, lap/sector metadata, analysis records | High-rate append patterns, database growth, transaction and crash-recovery behaviour need benchmarks |
| Append-only chunk files | Raw high-rate samples, efficient sequential writes and selective reads | Requires index, schema versioning, integrity checks, recovery and migration strategy |
| Hybrid database + chunk files | Relational metadata plus efficient raw capture segments | More components and consistency boundaries, but likely best fit if benchmark confirms |

**Preliminary recommendation:** benchmark a hybrid design. Store metadata and indexes transactionally; store raw samples in versioned append-only segments with checksums and explicit session manifests. Derived results can be regenerated or stored separately with algorithm versions. Do not choose compression or a binary columnar layout before measuring real data size and CPU cost.

## 7. Required benchmark protocol

The benchmark must not depend on another driving session. Use captured probe summaries, generated deterministic sample streams and synthetic stress workloads. If a later controlled simulator test becomes necessary, it must be justified by a specific unresolved acceptance criterion and separately approved.

### Acquisition microbenchmark
- Open all three original-AC mappings read-only.
- Receive UDP packets at a representative rate and validate packet framing.
- Compare C# and C++ implementations using the same inputs.
- Record CPU, memory, process wakeups, processing time, sample cadence, queue depth, malformed packet handling and shutdown/reconnect behaviour.
- Use deterministic replay to stress at least the observed UDP volume and a higher safety-margin workload.

### Storage benchmark
- Write representative raw samples for a full session.
- Measure sustained write throughput, CPU, memory, disk footprint and read/query latency for lap/channel ranges.
- Simulate abrupt process termination and recover incomplete sessions.
- Verify checksums and ensure that recovery never silently labels truncated data as complete.

### Shared-core benchmark
- Use deterministic telemetry fixtures for lap alignment, channel normalization, deltas and graph-ready data.
- Run the same fixtures through browser and desktop-hosted runtimes.
- Compare numeric outputs exactly where appropriate and within defined tolerances where floating-point execution differs.
- Stress large sessions in Web Workers and verify that rendering remains responsive.

### Desktop packaging benchmark
- Install and run on clean Windows 10 and Windows 11 test environments.
- Test first launch, missing optional runtime, upgrade, rollback/recovery, uninstall and data preservation.
- Measure installed size, startup time, idle memory and CPU.

### Acceptance thresholds
Do not invent numeric performance thresholds before the benchmark. Derive them from measured baseline hardware, realistic session sizes and the product's capture/review requirements. The key invariant is that recording must remain reliable when analysis is overloaded.

## 8. Proposed technology direction for ADR review

1. Shared engineering logic: start with UI-independent JavaScript modules, reused in browser and desktop WebView; benchmark before considering WebAssembly.
2. Native companion: compare C# and C++ with identical read-only acquisition and storage workloads; C# is the first candidate due to Windows integration and maintainability.
3. Desktop shell: prototype a native .NET host with a reusable web UI; compare packaging against a Tauri-style shell only if its benefits justify another toolchain.
4. Local API: compare loopback HTTP/WebSocket with named pipes plus a browser bridge; security requirements are mandatory regardless of choice.
5. Storage: benchmark SQLite metadata plus append-only raw segments against a single-database approach.
6. Keep Python for diagnostic scripts and data exploration unless benchmark evidence supports a production service role.

This direction aims to minimise duplicated logic and dependencies while preserving a native, independently running capture process. It is not yet a formal architecture decision. The final ADR must include measured results, license review, Windows 10/11 test evidence and user approval.


## Reassessment note — 2026-12-01

The initial preference for C# as the first companion benchmark candidate is superseded by the more current [M1 Technology Decision Assessment](m1-technology-decision-assessment.md). Current Microsoft .NET 10 support documentation limits its Windows 10 support matrix to LTSC/Enterprise editions, which is not a clean fit for the project's broad Windows 10 compatibility target. The new leading candidate is Tauri 2 + Rust companion + shared TypeScript engineering core, SQLite-first storage and named-pipe IPC. This remains a recommendation pending a prototype and project-owner approval, not an accepted implementation decision.


## Rust-first direction update — 2026-12-01

The project owner approved testing a Rust-first architecture in the disposable prototype. The leading proposal is now a UI-independent Rust engineering core compiled natively for desktop and to WebAssembly for browser analysis, with Rust owning acquisition, parsing, calculations and storage. TypeScript is retained primarily for UI/presentation. This supersedes the earlier TypeScript-first shared-core proposal as the preferred direction, but remains subject to native/WASM parity, performance and compatibility evidence.
