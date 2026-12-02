# M1 — Disposable Technology Prototype Plan

**Status:** Planned verification spike; not product implementation.  
**Purpose:** Prove or reject the proposed Tauri 2 + Rust companion/core + named-pipe + SQLite direction before M1 approval.  
**Driving requirement:** No additional on-track simulator capture is required.

## 1. Prototype principles

- Build the smallest throwaway proof needed to test architecture risks.
- Do not build product screens, setup optimization, vehicle parsers or polished UX.
- Do not modify simulator files or write to simulator memory.
- Use deterministic replay and synthetic telemetry for load and recovery tests.
- Use the existing AC2014 probes only as evidence for interface shape and realistic workload.
- Keep the prototype on a separate branch or isolated directory; do not merge prototype-only code into the product baseline without review.
- Record exact toolchain versions and every direct/transitive dependency.
- Delete prototype artifacts after the decision unless a component is explicitly approved for reuse.

## 2. Prototype components

### P0 — Toolchain and desktop shell
- Install the Rust stable toolchain and Tauri 2 prerequisites.
- Build a minimal Tauri window with a bundled local HTML/TypeScript frontend.
- Detect WebView2 availability and display a clear actionable message if absent.
- Confirm clean start, graceful close and restart.
- Do not load remote scripts or remote UI resources.

### P1 — Local companion process and secure IPC
- Protocol specification: [Local Companion and IPC Protocol](m1-companion-ipc-protocol.md).
- Build a separate Rust executable and launch it from the desktop shell without shell mediation.
- Supervise startup, readiness, orderly shutdown, forced termination and bounded restart behaviour.
- Expose typed health/version, session status and shutdown operations first; capture start/stop requests must return an explicit not-implemented result until a real recorder exists.
- Use versioned, length-prefixed binary messages with strict size limits, request IDs, partial-I/O handling and bounded timeouts.
- Apply an explicit pipe security descriptor restricted to the current logon SID; reject remote clients and do not rely on Windows default pipe ACLs.
- Verify malformed clients cannot crash or pin the service, and verify unauthorized clients are rejected.
- Keep native process and pipe operations outside the WebView; frontend receives only narrow typed Tauri commands.
- The transport-independent frame codec is implemented in `prototypes/rust-core/src/companion_protocol.rs`; the owner verified all 19 Rust tests passing on Windows 10 on 2026-12-01. The first Windows transport spike is now implemented in `src/bin/companion-service.rs`, with a smoke client in `src/bin/companion-smoke-client.rs`. The service derives the current logon SID from TokenGroups, applies a protected DACL for that SID, rejects remote clients, enforces a five-second bounded frame-read deadline, and keeps one client connection open for sequential request/response exchanges. The smoke client checks health/version, idle status, NotImplemented capture responses and shutdown. Owner Windows build/run verification, negative ACL tests, malformed-client recovery and process supervision remain open.

### P2 — Simulator adapter proof
- Open original AC shared-memory mappings read-only with explicit mapping-size and offset checks.
- Implement UDP handshake/subscription and receive in an independent loop.
- Keep shared-memory polling and UDP draining independently scheduled.
- Use separate bounded queues; record queue depth, overflow and monotonic receive/read timestamps.
- If the simulator is unavailable, the service remains healthy and reports disconnected state.
- Reinitialise safely when mappings disappear or UDP times out.
- Do not add any unvalidated channel calculations.
- First Rust spike added at `prototypes/rust-core/src/bin/ac-acquisition-spike.rs`; the owner completed a 30-second Windows 10 run with 3,001 shared-memory samples at 100 Hz, 3,455 valid UDP packets and zero bounded-queue overflows. See the recorded P2 result below.

### P3 — Capture and storage proof
- Record source observations with monotonic timestamps, UTC anchor, packet ID, source identity and raw payload fields.
- Write using batched SQLite transactions on a dedicated storage worker.
- Persist session state and mark incomplete sessions after forced termination.
- Use deterministic replay at baseline and stress rates above the observed UDP stream.
- Simulate slow disk, database busy, disk full and process termination.
- Reopen the project and verify all committed samples, session state and integrity metadata.

### P4 — Shared-core parity
- Implement authoritative domain and calculation logic in the UI-independent Rust core.
- Build the same Rust core for native Windows and WebAssembly.
- Compare deterministic fixtures and numerical outputs across targets.
- Keep simulator acquisition, filesystem and IPC outside the browser-facing core.
- Run browser-heavy analysis in a Web Worker; demonstrate that it does not block the UI thread.

### P5 — Browser export/import proof
- Export a small session/project bundle from the desktop prototype.
- Import the user-selected bundle in the static browser application.
- Confirm that offline analysis uses the same Rust/WebAssembly core and produces equivalent results.
- Confirm that the browser application has no live simulator connection in the first-release scope.

## 3. Mandatory security tests

- Named pipe DACL denies Everyone, anonymous users, different local users and other logon sessions.
- IPC rejects malformed, truncated, oversized and unsupported-version messages.
- Tauri frontend has default-deny capabilities and only the commands required by the primary window.
- No arbitrary shell, process execution, filesystem traversal or unrestricted network capability is exposed to the frontend.
- Content Security Policy blocks remote scripts, frames, objects and unexpected connections.
- Imported files are treated as hostile: test path traversal, oversized files, malformed archive entries, decompression expansion and invalid metadata.
- No telemetry, project content, driver identity or analytics are sent externally.
- Dependency inventory includes exact version, source, license, maintenance status and known security advisories.

## 4. Performance and reliability measurements

Record:
- shared-memory polling interval distribution and missed schedule slots;
- UDP packet receive count, inter-arrival distribution, malformed packets and receive gaps;
- per-stage processing time and CPU usage;
- queue depth, high-water mark, overflow count and backpressure events;
- SQLite transaction latency, sustained write rate, database size and query latency;
- memory use and process startup/shutdown time;
- capture continuity during deliberate UI stalls, browser closure and companion restart;
- recovery results after forced process termination and simulated disk errors.

Do not declare success based only on average throughput. Report worst-case intervals, percentiles, queue high-water marks and any data loss.

## 5. Windows compatibility matrix

| Environment | Purpose | Required evidence |
|---|---|---|
| Windows 10 22H2 | Compatibility target for existing users | Build, install, WebView2 detection, launch, capture replay, named pipe, storage recovery |
| Windows 11 current supported release | Primary desktop target | Same tests plus clean install/update |
| Windows 10 older than 22H2 | Not in initial compatibility commitment | No promise unless later explicitly added |

Windows 10 reached end of general support in October 2025. Compatibility testing is not a security endorsement. Windows 11 is the primary target; Windows 10 22H2 is a best-effort compatibility target with a documented OS end-of-support caveat.

A Windows 11 test machine is required before claiming Windows 11 compatibility. A Windows 10 result cannot be extrapolated to Windows 11 or vice versa.

## 6. Decision outcomes

The prototype ends with one of three outcomes:

- **Accept proposed stack:** all critical security, lifecycle, compatibility and integrity gates pass; performance is adequate for measured workload.
- **Accept with scoped change:** one component is replaced (for example storage or IPC) while the shared-core/local-first direction remains.
- **Reject and reassess:** a critical platform or security requirement cannot be met without disproportionate complexity.

A prototype pass does not by itself authorize a public release. M1 still requires the final requirements traceability, first-release support boundary, dependency/license review, legal plan and project-owner approval.

## 7. Required outputs

- Reproducible prototype instructions and toolchain manifest.
- Architecture diagram updated to match measured process boundaries.
- IPC protocol and threat model.
- Performance and reliability results.
- Windows 10/11 compatibility results, clearly distinguishing untested environments.
- Dependency/license inventory.
- Updated ADR-0002 recommendation with accept/change/reject outcome.
- M1 closure review and proposed M2 issue list.


## 8. Rust-first core and cross-target benchmark requirements

The project owner has approved a Rust-first direction for the disposable prototype. The prototype must now demonstrate one UI-independent Rust workspace with separate native and WebAssembly build targets.

Minimum modules to prove:
- domain types and schema/version contracts;
- channel capability, validity and provenance rules;
- telemetry packet/value normalization and time alignment;
- deterministic lap/sector and comparison calculations;
- a representative compute-heavy analysis fixture;
- storage-facing data contracts (database access remains native-only).

Build the same calculation modules for:
1. native Windows execution used by the desktop application and companion;
2. WebAssembly execution used by the static browser analysis interface.

A small TypeScript implementation may be used as a benchmark baseline, but it is not the intended second production calculation engine.

Measure native Rust, Rust/WASM and TypeScript baseline using identical deterministic fixtures. Record median and tail latency, throughput, peak memory, initialization time and UI responsiveness. Browser heavy work must run in a Web Worker or equivalent worker context, never block the main UI thread. Test browser behaviour without cross-origin isolation; do not make shared-memory WebAssembly threads a first-release prerequisite.

The prototype must verify exact or explicitly tolerance-bounded parity between native and WebAssembly outputs. If the browser target cannot meet acceptable performance or compatibility, keep the desktop fully Rust-based and narrow/defer browser workflows rather than creating divergent TypeScript engineering calculations.

The acquisition and recording path must remain in native Rust and run independently of UI rendering. Use bounded queues with explicit overflow/backpressure metrics; no unbounded buffering and no silent sample loss.


## 9. Recorded Rust core gate result (2026-12-01)

The owner verified on Windows 10 Home 22H2 (build 19045), AMD Ryzen 7 8745HX, Rust 1.100.1 and Node.js 26.13.0:
- Native unit tests: 8 passed, 0 failed.
- Native release build: passed.
- wasm32-unknown-unknown release build: passed.
- Native and WebAssembly deterministic benchmark checksums matched exactly for 1,000, 10,000 and 100,000 samples.
- Median benchmark times were recorded in GitHub issue #4. These are microbenchmark results only and do not establish end-to-end performance.

The core build/parity gate is passed for the current prototype. The native acquisition spike and transport-independent IPC codec have both passed their current prototype gates. The first Windows named-pipe service/client smoke exchange has also passed on the owner's Windows 10 machine (see P1 result below). Remaining P1 gates are negative access-control tests, malformed/slow-client recovery, process supervision and Tauri host integration. No additional simulator driving is required.


### P0 — Tauri desktop shell: partial pass (2026-12-01)

The owner pulled the repository version of the Tauri 2 shell, completed the frontend production build after the Vite 8 minifier correction, completed the Rust host check, and launched `npm run tauri dev` on Windows 10 Home 22H2. The ApexFoundry window opened, remained running, and basic frontend interaction (including the current theme control) worked.

**Gate result: PARTIAL PASS.** This verifies the basic Tauri/WebView2 development launch on this Windows 10 environment. It does not close all P0 criteria: clean close/restart, missing-WebView2 handling, packaged installation, Windows 11, and final application identity remain untested. The generated UI is explicitly a disposable scaffold and is not accepted as the product interface. The product desktop application is intended to be a live Assetto Corsa race-engineer workstation; its workflow and information hierarchy must be designed around live session engineering, not a generic dashboard. UI polish is deferred until the functional architecture and workflows are established.

The development run emitted Windows `EBUSY` file-watcher warnings for locked Rust build artefacts while compiling, but the build completed and the application launched. Treat these as development watcher warnings unless they cause reproducible reload or shutdown failures; do not misclassify them as compilation failures.

### P2 — Native Rust AC acquisition spike: first successful run (2026-12-01)

The owner executed the corrected Windows Rust acquisition binary for 30 seconds with AC2014 in an active session. The read-only physics mapping opened; the UDP handshake/subscription succeeded. Results: 3,001 shared-memory samples at 100.0 Hz, 3,001 distinct increasing packet IDs, zero missed 100 Hz slots, 3,455 valid RTCarInfo packets, zero malformed/other packets, 8.680 ms mean UDP receive interval, 29.792 ms maximum observed gap, and zero overflows in the 8,192-entry bounded queue. Elapsed capture time was 30.01 seconds.

**Gate result: PASS for this tested installation and capture.** This is evidence that native Rust can concurrently poll AC2014 shared memory and receive its UDP stream at the prototype's target cadence. It is not a zero-loss guarantee, does not establish atomic snapshots or simulator timestamps, and does not test reconnect/restart recovery or Windows 11. The spike remains disposable; production adapter approval is still part of M1 architecture review.


### P1 — Windows named-pipe service/client smoke test: pass (2026-12-01)

The owner built both Windows release binaries with `cargo build --release --locked --bins` and ran the companion service and smoke client in separate terminals. The service created `\\\\.\\pipe\\ApexFoundry.Companion.v1`, reported protocol v1 and accepted the client's connection. The client received `Health: READY` with companion version `0.1.0`, confirmed simulator disconnected/capture inactive, received explicit `NotImplemented` responses for capture start and stop, and received an acknowledged shutdown response. The service reported that shutdown was acknowledged and exited.

**Gate result: PASS for the same-logon-session happy path on this Windows 10 machine.** This validates the current release binaries' basic pipe creation, connection, framed request/response sequence and orderly shutdown. It does not prove that the DACL denies a different logon session or local user, that remote connections are rejected in practice, or that malformed/slow clients cannot cause denial of service. Those remain explicit security and resilience tests; do not treat the current console messages as a security audit or production approval.


### P1 — malformed-client isolation and recovery: pass (2026-12-01)

The owner ran the release companion service, then executed `companion-malformed-client`, which sent a frame prefix declaring a zero-byte payload. The service logged `Client rejected or disconnected: invalid frame payload length: 0`. The owner then ran `companion-smoke-client`; it successfully received READY health (protocol 1, companion 0.1.0), disconnected/inactive session status, NotImplemented start/stop capture responses, and acknowledged shutdown. The service logged the shutdown acknowledgement and exited.

**Gate result: PASS for this malformed-frame recovery scenario.** The service rejected the malformed connection and subsequently served a valid client in the same process. This does not test fragmented slow-client behaviour, connection-flood resistance, or access-control denial. P1 remains open.


## P1 Tauri host supervision integration — implementation committed, owner verification pending

The Tauri Rust host now launches the separate companion executable directly without shell mediation, performs a protocol-v1 health/version handshake, retains and monitors the child process, exposes only typed start/status/shutdown commands to the frontend, and requests companion shutdown when the desktop host exits. A three-second frontend health poll displays process/IPC state. Graceful shutdown is bounded to three seconds, followed by forced termination and child reaping; startup readiness is bounded to eight seconds. Development executable resolution supports the Rust prototype's release/debug target paths and an explicit `APEXFOUNDRY_COMPANION_EXE` override. Packaged resource resolution is not implemented.

Owner verification is pending. Required single-batch test: build companion; build and launch Tauri; start/check/stop/restart via the UI; close the desktop while companion is running; verify the service process exits; relaunch and repeat. No simulator capture is activated. Cross-logon ACL denial remains explicitly unverified because a separate credentialed logon session was unavailable; do not mark the security gate passed. Slow-client/flood resilience, remote-client rejection, app-crash orphan behaviour, Windows 11 and packaged install remain open.


### P1 Tauri companion supervision — initial owner verification: partial pass (2026-12-02)

The owner pulled the integration fixes, launched the Tauri desktop host successfully, and confirmed the frontend rendered. The owner started the companion from the desktop UI; the UI reported it running successfully. The owner then stopped the companion without an apparent error. This verifies the desktop-to-companion launch and stop path at a basic interactive level on the Windows 10 development machine.

The initial lifecycle gate is now **PASS for the tested Windows 10 normal-operation path**. The owner confirmed stop followed by restart works, and separately verified that closing the desktop normally leaves no `companion-service` process. Status/health is displayed by the running UI's periodic poll. Abrupt desktop crash cleanup is still unverified. The build emitted Windows file-watcher EBUSY warnings for locked generated Rust build artifacts, but Cargo completed and launched the desktop executable; treat these as non-fatal development watcher noise for this run, not as a functional pass or failure. Cross-logon ACL denial, slow-client/flood resilience, remote-client rejection, crash-orphan behaviour, Windows 11 and packaged install remain open.


### P1 Tauri companion supervision — normal host-exit cleanup: pass (2026-12-02)

After starting the companion from the desktop application, the owner closed the desktop host normally and ran `Get-Process companion-service -ErrorAction SilentlyContinue`. The command returned no process, confirming that the companion process was no longer running after normal desktop exit on the tested Windows 10 environment. This closes the normal-exit cleanup check for this prototype. It does not establish cleanup after an abrupt host crash, forced termination, or system failure. The owner subsequently confirmed that stop followed by restart also works. Together with the normal-exit process check, this closes the basic Tauri companion lifecycle verification on the tested Windows 10 machine.


### P1 Tauri companion supervision — stop/restart and lifecycle gate: pass (2026-12-02)

The owner confirmed that stopping the companion and starting it again through the Tauri UI works. Combined with the earlier successful desktop launch, health/status display, and normal desktop-exit check (`Get-Process companion-service -ErrorAction SilentlyContinue` returned no process after closing the desktop), the basic supervised lifecycle passes on the tested Windows 10 machine. This is not a crash-recovery or security pass: abrupt host termination, cross-logon DACL denial, practical remote-client rejection, slow-client/flood resilience, Windows 11 and packaged install remain open.

## Next prototype gate — live AC acquisition managed by the companion

The next implementation step is to move the already-tested read-only AC2014 shared-memory and UDP acquisition paths into the long-running companion service and make capture start/stop/status requests real. The first integration gate is deliberately an in-memory acquisition proof, not durable recording: one bounded capture worker, concurrent read-only physics mapping and UDP receive, monotonic timestamps, bounded queues, observable health/counters, explicit unavailable/error states, and clean stop/restart. No simulator memory writes, telemetry files, cloud access or automatic capture resume are permitted. Persistence and crash-recovery semantics follow as a separate storage gate after capture behaviour is stable.


### Next gate implementation — live AC acquisition in companion (owner verification pending)

The companion service now owns a disposable read-only in-memory acquisition controller in `prototypes/rust-core/src/ac_capture.rs`. StartCapture launches independent workers for the AC2014 physics mapping and UDP remote-telemetry stream. SessionStatus returns per-source states, counters, latest raw physics fields and source timestamps measured against a shared monotonic capture origin. StopCapture and Shutdown stop and join workers. The updated smoke client exercises start/status/stop/restart and orderly shutdown. No telemetry payloads are persisted, no simulator memory is written, and no UI capture controls are wired yet. This implementation has now passed the initial native Windows live-session smoke test described below; it is not a production recorder. See [issue #6](https://github.com/P1K5UP/ApexFoundry/issues/6).


### P1 companion live AC acquisition — Windows 10 active-session smoke test: pass (2026-12-02)

The owner ran the updated companion smoke client with Assetto Corsa 2014 open in an active session. The service reported physics source state `2` (active) and UDP source state `2` (active), with 201 physics samples and 310 valid UDP RTCarInfo packets at the status snapshot. The client then stopped capture, restarted it with capture ID 2 after ID 1, stopped again, and acknowledged service shutdown. This confirms both acquisition interfaces became active in the tested session and the in-memory capture lifecycle completed. It is a short smoke test, not a sustained-load or losslessness test; the status counters do not validate every field or prove zero packet loss. No telemetry payloads were persisted and no simulator memory was written. UI capture controls, durable recording, sustained performance, and Windows 11 remain open.


### Next integration — live acquisition controls in Tauri desktop (owner verification pending)

The Tauri host now exposes typed `capture_start`, `capture_status` and `capture_stop` commands over the existing companion pipe. It decodes the versioned 79-byte status response into source states, capture ID, physics/UDP counters, missed polling slots and latest raw physics values. The frontend now has a Live acquisition panel with separate physics/UDP health, start/stop controls and live counters/vehicle inputs. Status refresh is one second while the companion is ready. This is a functional integration scaffold; the owner must build and exercise it against AC2014 before this gate can pass. It still shows latest values only and stores no telemetry history.


### P1 Tauri live acquisition UI — owner verification: pass; 10 Hz refresh committed (2026-12-02)

The owner confirmed that the newest desktop build successfully connects to Assetto Corsa 2014 and displays the available live information correctly. This closes the owner-verification gap for the basic live acquisition UI integration on the tested Windows 10 environment. The display is a latest-value monitor, not a durable recorder; it does not validate unverified channel units/semantics or prove long-duration capture integrity.

Following the owner's request, the frontend polling interval has been changed from 200 ms (5 Hz) to 100 ms (10 Hz), retaining the in-flight IPC guard and skipping refresh while capture actions are busy. Companion acquisition remains independently scheduled at its configured 100 Hz target; a 10 Hz display refresh does not throttle or define acquisition cadence. The owner subsequently confirmed that the 100 ms build works correctly; display-refresh verification is closed for the tested Windows 10 environment. Storage, lifecycle edge cases, IPC security/resilience, packaging and Windows 11 remain open.
