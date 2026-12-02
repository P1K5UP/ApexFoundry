# ADR-0002: Rust Shared Core, Tauri Desktop and Local Companion

- **Status:** Architecture direction accepted by project owner on 2026-12-02; M1 verification and implementation-readiness gates remain open
- **Date:** 2026-12-02
- **Decision owner:** ApexFoundry project owner
- **Related decisions:** [ADR-0001](ADR-0001-shared-core-local-first.md)
- **Related requirements:** PLT-001–005, TEL-002–012, OPS-002–007, LEG-001–007

## Context

ADR-0001 accepted a shared, interface-independent engineering core with desktop and browser interfaces, local acquisition and local-first privacy. M1 prototypes now provide evidence for a Rust-first implementation: the core builds natively and to WebAssembly with deterministic parity; the Rust acquisition spike reads original AC shared memory and UDP; a Tauri 2 shell supervises a separate Rust companion through Windows named-pipe IPC; and the owner has confirmed the live desktop integration works on the Windows 10 development machine.

The remaining architecture risks are storage integrity/performance, IPC negative and resilience testing, packaging/runtime handling, and Windows 11 verification. This ADR therefore records a proposed architecture, not a claim that every production acceptance gate has passed.

## Cost constraint — mandatory

ApexFoundry's approved architecture must remain usable and buildable without mandatory paid services, subscriptions, licenses or hosted infrastructure.

- Rust, Cargo, WebAssembly tooling, Tauri 2, TypeScript tooling and SQLite are selected on the basis that the project can use them without paying software license fees.
- The initial product remains local-first. No paid database, cloud hosting, telemetry ingestion service, analytics service or account backend is required.
- Prefer GitHub's available free repository/Pages capabilities and other genuinely free tooling where hosting is needed; do not make a paid tier a runtime dependency.
- Keep dependencies replaceable and review license terms, usage limits and any newly introduced costs before adoption.
- Windows and development hardware are assumed to be already available to the developer; this decision does not authorize purchasing hardware, Windows licenses, code-signing certificates or paid developer accounts.
- If a future feature or release requirement cannot be delivered without spending money, stop and present a no-cost alternative and the exact cost for explicit owner approval. Do not incur or commit to a cost automatically.

The owner approved this architecture only under this constraint. “Free to use” and “free to develop/operate” remain separate requirements; both must be considered in release planning.

## Proposed decision

1. **Engineering core:** Rust, independent of UI frameworks and operating-system presentation APIs. Build as a native library for the desktop and WebAssembly for browser-compatible workflows. Maintain deterministic shared fixtures and native/WASM parity tests.
2. **Desktop application:** Tauri 2. Rust owns privileged host operations and lifecycle; TypeScript/HTML/CSS provide the presentation layer only. UI code must not duplicate domain rules or calculations.
3. **Local simulator companion:** a separately supervised Rust process. It owns read-only AC2014 shared-memory and UDP acquisition, source lifecycle, bounded queues, monotonic acquisition timestamps, data-quality reporting and persistence coordination. Acquisition must remain independent of WebView rendering and analysis.
4. **Desktop IPC:** versioned Windows named-pipe protocol, restricted to the current logon identity, local-only, bounded message sizes/timeouts and a narrow typed command/event surface. No arbitrary shell command or unrestricted filesystem operation.
5. **Browser application:** static/offline-capable web application. It imports user-selected ApexFoundry project/session exports and runs the same Rust/WASM core. Direct simulator access and browser-to-localhost live capture are outside the first-release boundary.
6. **Persistence:** SQLite is the preferred first implementation candidate for project metadata and batched telemetry storage, accessed through Rust. Use prepared statements, bounded batches, explicit transactions, schema migrations, integrity checks and recovery tests. Do not commit to a custom raw binary format unless measured SQLite results fail agreed acceptance thresholds.
7. **Data contracts:** versioned canonical contracts shared across native and WASM builds. Raw source observations remain immutable and separate from normalized, derived and recommended values. Units, timebases, provenance, quality flags and capability states are explicit.
8. **Dependencies and packaging:** prefer a small dependency set; record direct and transitive dependencies, licenses, security advisories and update policy. WebView2 availability and installation/runtime failure must be handled explicitly.

## Evidence already available

- Rust core native and WASM builds pass; deterministic parity harness produced identical checksums for 1k, 10k and 100k sample fixtures.
- Native Rust AC acquisition spike completed a 30-second Windows 10 test at a 100 Hz physics polling target: 3,001 samples, zero missed slots; UDP packets were received. This is limited single-machine evidence, not a long-duration losslessness guarantee.
- Tauri 2 desktop host and companion lifecycle passed owner-run Windows 10 smoke tests.
- Owner confirmed the current desktop build connects to AC2014 and displays live values correctly.
- Named-pipe happy path and malformed zero-length-client recovery passed; all 19 transport-independent protocol unit tests passed.
- The live display polls at 100 ms (10 Hz); companion acquisition cadence is independent.
- The 50 Hz unified PowerShell diagnostic did not sustain its target and is explicitly not used as production acquisition evidence.

## Remaining verification gates before M1 closure and product implementation

- **SQLite feasibility:** prototype passed atomic batch, concurrent-reader, multi-channel, bounded-queue/backpressure, orderly reopen and controlled process-termination recovery tests on Windows 10. SQLite is recommended as the initial persistence candidate subject to production safeguards. Disk-full/busy, arbitrary corruption/truncation, process RSS, power-loss/hardware failure, production migrations and backup/export recovery remain implementation/release tests; see Issue #8.
- IPC: verify unauthorized logon identity denial where testable, remote-client rejection, slow-client timeout, oversized/malformed frame handling, flood/backpressure behaviour, service crash and restart without orphan processes.
- Capture: deterministic replay under UI stalls/restarts, bounded queue behaviour, explicit overflow/gap accounting, UDP source validation and reconnect/timeout state transitions.
- Packaging: clean install/launch/close/restart, WebView2 missing-runtime handling and companion packaging.
- Compatibility: retain Windows 11 as a target; establish a repeatable external/CI or borrowed-machine verification route. Windows 10 22H2 remains a compatibility target subject to explicit end-of-support caveats.
- Complete dependency/license inventory and review.
- Approve the canonical physical schema and measurable verification thresholds.

## Consequences

### Positive
- One engineering implementation serves native desktop and browser analysis.
- Acquisition is isolated from UI stalls and can be supervised independently.
- No mandatory cloud backend or browser-to-localhost attack surface is required for the initial release.
- Rust is used consistently for native capture, shared calculations and persistence boundaries.

### Trade-offs and risks
- Rust/WASM build and debugging complexity is higher than a TypeScript-only core.
- Browser support depends on WebAssembly compatibility and disciplined separation from native-only APIs.
- Tauri requires WebView2 handling and Windows build tooling.
- Named-pipe access control and SQLite recovery must be demonstrated, not assumed.
- A 100 Hz acquisition target and 10 Hz display refresh are prototype settings, not yet universal production guarantees.

## Rejected or deferred alternatives

- **TypeScript-only engineering core:** remains technically viable but would diverge from the proven Rust core prototype and require a second implementation or a rewrite. Reconsider only with concrete maintenance/performance evidence.
- **Direct browser-to-localhost companion API:** deferred to avoid introducing a first-release network permission, origin and authentication boundary.
- **Custom binary raw storage from day one:** deferred until SQLite is benchmarked against explicit requirements.
- **Mandatory cloud account/database:** rejected for the initial product because local-first privacy and near-zero operating cost are project requirements.

## Approval

On 2026-12-02, the project owner approved this technology direction **provided that it introduces no mandatory cost**. The cost constraint above is part of the decision, not an optional preference.

Architecture direction is accepted. This does not mean the disposable prototypes are production-ready or that M1 is closed. Remaining M1 gates are: a reconciled canonical data contract and traceable implementation backlog; IPC security/resilience disposition; dependency/license inventory; verification thresholds and a Windows 11 verification route; packaging/WebView2 feasibility; and owner review of residual risks. Production-level disk-full/corruption, power-loss, memory, migration and backup/recovery tests remain required before the storage implementation is released. Any M1 deferral must be explicitly approved and tracked with a responsible milestone and acceptance criteria. No paid service, subscription, license or infrastructure may be introduced without separate explicit owner approval.
