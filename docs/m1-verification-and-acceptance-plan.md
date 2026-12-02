# M1 — Verification and Acceptance Plan

**Status:** Draft verification strategy. Numeric performance limits remain evidence-driven and are not invented here.  
**No additional on-track capture is currently required.**

## 1. Verification principles

- Every Must and initial-release requirement must map to at least one test or a documented reason it cannot yet be tested.
- Test evidence records software version, OS build, simulator build, car/track/session where applicable, test inputs, expected result, actual result and limitations.
- Deterministic fixtures and replay are preferred for repeatable tests. Live simulator tests are reserved for requirements that cannot be established offline.
- Raw data integrity takes priority over live analysis and rendering.
- Unknown or unvalidated channels must be excluded from calculations that require validated units or semantics.
- Tests must cover successful, missing, malformed, interrupted and adversarial inputs.
- A passing test on one Windows build, car or mod is not a universal compatibility guarantee.

## 2. Current baseline evidence

The M1 investigation has demonstrated on the developer's reported Windows 10 / AC2014 Steam Build 14923034 environment:
- all three original-AC shared-memory mappings can be opened read-only;
- selected shared-memory fields change plausibly during driving;
- physics and graphics packet IDs progress during repeated sampling;
- the UDP handshake and RTCarInfo stream work;
- cross-source speed, throttle, brake, RPM representation and gear comparisons broadly agree, with asynchronous outliers;
- lap and sector progression is observable;
- UDP sustained capture showed no malformed packets and no receive gap above 250 ms during the reviewed 180-second capture;
- a fixed 10 Hz shared-memory polling scheduler completed a 60-second run without missed schedule slots;
- a separate native Rust acquisition spike completed a 30-second Windows 10 run at a 100 Hz physics polling target with 3,001 samples and zero missed slots, while receiving UDP packets; this is a short single-machine test, not a long-duration losslessness guarantee;
- the owner verified that the latest Tauri live-acquisition UI connects to AC2014 and displays the available live information; a subsequent 100 ms (10 Hz) UI polling change is committed and awaits a local smoke check. UI refresh cadence is independent of companion acquisition cadence.

The unified PowerShell probe did not sustain its requested 50 Hz target: mean interval 27.75 ms, 2,514 missed slots in 180 seconds. This is a probe-loop limitation and a production architecture warning, not a simulator capability verdict. The production collector must be independently designed and benchmarked. No further driving capture is required solely to repeat these results.

Known conservative channel policy is recorded in the [AC2014 telemetry channel matrix](ac2014-telemetry-channel-matrix.md) and [canonical data model specification](m1-data-model-specification.md).

## 3. Verification matrix

| Area | Requirement links | Verification method | Current state / release gate |
|---|---|---|---|
| Vehicle INI/LUT parsing | VEH-001–006 | Unit tests, representative file corpus, malformed/unknown key tests, parser round-trip where safe | Desk research only; real corpus required |
| Packed archive handling | VEH-001, 003, 005, 006, LEG-005 | Legal/license review; read-only capability detection; no write-back tests | Optional and unresolved; not a first-release dependency |
| Setup definitions and snapshots | VEH-001, SET-001, LEG-007 | Parse paired car definition and saved setup fixtures; compare values/ranges and missing controls | Desk research only; representative pair required |
| Live shared memory | TEL-002–004, TEL-010–012, CMP-001–002 | Deterministic structure tests plus live mapping/field tests; version and bounds checks | Preliminary PASS on one build; lifecycle and compatibility still open |
| UDP acquisition | TEL-002–004, TEL-008, CMP-001–002 | Packet fixture tests, malformed datagrams, live handshake, timeout/reconnect, port conflict | Preliminary PASS on one build; reconnect/port conflict need software tests |
| Session/lap lifecycle | TEL-006, TEL-012, CIR-004 | State-machine unit tests, replayed transitions, partial-session recovery | Lap/sector progression observed; pause/restart/shutdown lifecycle not closed |
| Offline CSV import | TEL-001, TEL-003–005, ANA-006 | Multiple real logger samples, delimiter/encoding/decimal/header/unit cases, malformed/large file tests | Candidate only; real AC logger sample required |
| MoTeC LD import | TEL-001, TEL-003–005 | Real ACTI/Telemetrick files, metadata/channel/timebase validation, differential comparison | Candidate only; no validated sample |
| Canonical data/provenance | TEL-004, TEL-011, VEH-005, ANA-006, ANA-010 | Schema tests, property tests, source-to-derived lineage assertions | Logical model proposed for owner approval; experimental SQLite schema v1 is not the product schema; serialization/migration tests belong to M2 |
| Lap and telemetry analysis | CIR-004, ANA-001–015 | Deterministic synthetic sessions and known-delta fixtures | Requirements defined; implementation not started |
| Capture performance | TEL-008, TEL-010–012, CMP-002, OPS-007 | Deterministic replay load, live measurement, queue/disk stress, CPU/memory and simulator frame-time observation | Native 100 Hz acquisition spike passed for 30 seconds on one Windows 10 machine. Synthetic SQLite writer/queue tests committed/read back 12 million observations with zero drops and integrity `ok`; controlled 10 ms slow-writer test showed blocking backpressure and zero drops. Process RSS, disk-full, simulator frame-time impact, long-duration live capture and production thresholds remain open. The 50 Hz unified PowerShell probe is diagnostic-only and missed its target |
| Storage integrity/recovery | TEL-007, TEL-011–012, LEG-001, OPS-003 | Atomic batch tests, concurrent readers, bounded queue, slow-writer, graceful reopen, controlled process termination, disk-full/corruption and recovery tests | Disposable SQLite prototype passed atomic batch, concurrent reader, repeatable 12-channel, 3-million/12-million observation, bounded backpressure, 10 ms slow-writer, graceful reopen and forced process-termination reconciliation checks on Windows 10. Disk-full/busy, arbitrary truncation/corruption, process RSS, power-loss/hardware failure, production migrations and backup/restore remain release implementation gates |
| Windows compatibility | OPS-007 | Clean install, runtime, update, startup, shutdown and capture tests on Windows 10 and 11 | Partial Windows 10 developer-machine prototype evidence only; Windows 11 has not been tested. A no-cost external/CI or borrowed-machine verification route and WebView2/package handling plan are required |
| Local companion IPC security | LEG-001–007, PLT-005 | Named-pipe ACL denial, remote-client rejection, malformed/slow/oversized/flood clients, bounded timeouts, process crash/restart | Versioned frame codec tests and same-logon happy path/zero-length malformed-client recovery pass. Unauthorized-logon denial, remote rejection, slow-client/flood bounds, end-to-end timeouts and crash/restart recovery remain open in [Issue #9](https://github.com/P1K5UP/ApexFoundry/issues/9) |
| Privacy and licensing | LEG-001–007, OPS-004–006 | Dependency inventory/SBOM, license review, data-flow review, legal review | Planning exists; formal release review pending |
| UI usability/accessibility | UX-001–003, CMP-003, CMP-008–010 | Keyboard/contrast/reduced-motion tests, driver distraction review, responsive layouts | Design/implementation pending |

## 4. Automated test layers

### Unit tests
- INI/LUT/CSV parsing and type conversion.
- Unit conversions and explicit unknown-unit behaviour.
- Channel capability states and invalid-value rejection.
- Gear encoding, lap-boundary heuristics and state transitions.
- Timebase mapping, monotonic ordering and sample alignment.
- Data model serialization, schema versioning and migration.
- Engineering calculations using deterministic known-answer fixtures.

### Integration tests
- Shared-memory adapters against captured structure fixtures and simulated mapping disappearance.
- UDP parser against valid, truncated, malformed, unknown-version and reordered packet fixtures.
- Capture coordinator with simultaneous source streams and artificial jitter.
- Recorder with slow writes, queue pressure, disk-full and abrupt process termination.
- Browser/desktop core parity using identical deterministic inputs.

### System tests
- Live connection to AC2014 on supported Windows builds.
- Automatic/manual/prompt recording modes.
- Session start, pause, return to pits, finish, simulator restart and disconnect.
- Long-duration capture, session completion, file reopen and integrity validation.
- Live lap review while capture continues.
- Import, analysis, export and deletion entirely offline.

## 5. Performance measurement protocol

Before setting thresholds, capture baseline measurements on the developer's Windows 10 machine and at least one Windows 11 environment.

Measure:
- shared-memory poll interval distribution and missed schedule slots;
- UDP receive rate, inter-arrival jitter, malformed packet count and host-side processing delay;
- queue depth, overflow events and durable-write latency;
- CPU, memory, disk throughput and disk footprint;
- simulator frame-time impact with capture disabled/enabled;
- UI responsiveness while replaying and analysing a large session;
- time to open a project, locate a lap and load a channel range;
- recovery time and completeness after forced interruption.

Use deterministic replay to stress beyond the observed live stream without requiring repeated simulator driving. Numeric acceptance thresholds must be proposed only after these measurements and must include a safety margin.

## 6. Security and privacy test plan

- Bind local services to loopback only and verify no LAN exposure.
- Reject unapproved browser origins and requests without the per-launch capability.
- Ensure the browser API cannot execute commands, write simulator memory or access arbitrary paths.
- Test path traversal, symlink escapes, oversized files, malformed archives, decompression bombs and hostile parser inputs.
- Ensure imported file metadata and logs cannot inject markup/scripts into the UI.
- Confirm telemetry, setup data and driver names are not transmitted externally.
- Confirm no analytics, tracking, account or cloud request occurs in the initial product.
- Verify export is explicit and clearly shows what data is included.
- Verify deletion removes project-owned local data to the documented scope.
- Maintain dependency inventory and review licenses before distribution.

## 7. Release acceptance rules

A first usable release cannot be approved until:
1. every included workflow has acceptance tests linked to requirements;
2. supported input formats have representative validated fixtures;
3. unsupported or uncertain data is clearly disclosed and excluded from calculations where required;
4. live capture integrity and performance meet evidence-derived thresholds;
5. incomplete sessions and interrupted writes are detected and recoverable;
6. Windows 10 and Windows 11 compatibility is demonstrated;
7. local API and import surfaces pass security tests;
8. privacy, dependency and licensing reviews are complete;
9. product documentation, known limitations and user controls are present.

Formal legal review remains a pre-public-release gate.

## 8. Test corpus and privacy rules

- Public repository fixtures must be synthetic, minimal or explicitly licensed for redistribution.
- Real telemetry and car physics files supplied for testing remain private unless redistribution permission is confirmed.
- Test metadata should use neutral session identifiers and omit driver names.
- Record hashes and provenance without publishing file contents.
- Never ask the user to upload an entire Assetto Corsa installation or mod collection.

## 9. M1 status

The verification strategy is defined at the planning level. Production benchmarks, Windows 11 compatibility, real CSV/LD parser fixtures, complete session lifecycle tests, and formal legal/security reviews remain open. These gaps should be either closed with appropriate evidence or explicitly scoped out of the first release before M1 approval.


## Technology prototype gate

The proposed stack is evaluated through the [disposable technology prototype plan](m1-disposable-prototype-plan.md). The prototype must verify Tauri/WebView2 startup, independent Rust companion lifecycle, read-only AC adapters, user-scoped named-pipe ACLs, capture resilience under UI stalls, SQLite batch-write/recovery behaviour, browser/desktop TypeScript parity and Windows 10 22H2/Windows 11 compatibility. Use deterministic replay and synthetic stress; no additional on-track driving is required.

Windows 11 must be tested on a Windows 11 machine before compatibility is claimed. Windows 10 22H2 is a compatibility target with an explicit OS end-of-support caveat.


## M1 prototype evidence addendum — 2026-12-02

The project owner reports that the latest Windows 10 verification command completed successfully:

- `cargo fmt --check` passed.
- `cargo test --locked --features sqlite-storage-spike` passed: 27 library tests and 3 companion-service tests; all binary and documentation test targets also completed without failures.
- SQLite queue benchmark: 12,000,000 synthetic observations committed and read back; 427,117 observations/s; zero drops; bounded blocking backpressure; integrity `ok`.
- Controlled slow-writer benchmark: 300,000 observations committed and read back with an artificial 10 ms per-batch delay; 1,333.358 ms producer backpressure; zero drops; integrity `ok`.

These are owner-reported single-machine Windows 10 results. The storage feasibility recommendation is SQLite as the initial persistence candidate subject to production safeguards. It does not establish process RSS, disk-full/corruption recovery, power-loss durability or hardware-failure guarantees.

**M1 remains open.** ADR-0002 architecture direction is owner-approved subject to zero mandatory cost, but IPC security/resilience disposition, dependency/license inventory, evidence-derived thresholds, canonical logical data model approval, packaging/WebView2 feasibility, Windows 11 verification route and final traceable backlog/exit review remain outstanding. No additional on-track driving is required.
