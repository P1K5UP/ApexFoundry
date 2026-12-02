# M1 Exit Review — Technical Architecture and Feasibility

**Review date:** 2026-12-02  
**Status:** Prepared for project-owner decision; M1 is not yet closed.  
**Decision authority:** Project owner.

## 1. Purpose and exit standard

M1 must leave ApexFoundry with an evidence-backed architecture, known technical boundaries, an approved logical data contract, measurable verification strategy, documented risks and a traceable M2 backlog. M1 does not require production feature implementation or a polished desktop UI.

A prototype pass is evidence for feasibility only. It does not make prototype code production-ready or waive later release acceptance tests.

## 2. Completed M1 outcomes

| Area | Outcome |
|---|---|
| Product and platform direction | M0 approved. Original Assetto Corsa (2014) is the initial simulator; ACC is excluded. Desktop live race-engineer workstation and static/offline browser interface share one engineering core. |
| Cost/privacy constraints | Zero mandatory monetary cost; local-first/private-by-default; no mandatory account, cloud database, telemetry service or paid runtime. |
| Original AC interfaces | Shared memory and localhost UDP feasibility demonstrated on the developer's AC2014 installation. Rust native acquisition prototype passed a 30-second Windows 10 run at 100 Hz physics polling; owner verified live desktop values and 100 ms display refresh. No more driving is planned. |
| Vehicle/setup feasibility | Read-only unpacked INI/text-LUT subset and separate setup-definition/saved-setup model documented. Packed ACD decoding excluded from first release. |
| Offline telemetry feasibility | Generic CSV is the first import candidate with explicit profiles; MoTeC LD deferred until a lawful real sample is available. No unsupported format claim is made. |
| Shared core | Rust native and WebAssembly builds and deterministic parity prototype passed. |
| Desktop/companion direction | Tauri 2 host, Rust companion and Windows named-pipe prototype operate together on the Windows 10 development machine. Live capture is verified; IPC negative/resilience gaps remain. |
| Persistence feasibility | SQLite prototype passed atomic batch, concurrent-reader, multi-channel, repeated and extended workloads, bounded-queue/backpressure, controlled slow-writer, graceful reopen and forced process-termination recovery checks. |
| Architecture decision | ADR-0001 and ADR-0002 record the shared-core/local-first direction and the Rust/Tauri/companion/SQLite technology direction. ADR-0002 is owner-approved subject to zero mandatory cost. |

## 3. M1 blockers requiring explicit disposition

These items must not be silently represented as passed.

### 3.1 IPC security and bounded I/O — Issue #9

Source review confirms:
- the companion builds a protected DACL for the current logon SID and requests remote-client rejection;
- the server validates bounded versioned frames and applies a five-second inbound-frame read deadline;
- the Tauri host's synchronous pipe exchange has no explicit I/O deadline. The blocking worker protects the WebView thread, but a stalled exchange can pin the worker/manager mutex; the shutdown deadline does not bound the preceding pipe exchange;
- cross-logon denial, remote rejection, slow-client/flood behaviour and forced-crash recovery are not fully verified.

**Proposed disposition:** carry Issue #9 into M2 as a blocking foundation task. Do not rely on the current IPC for a production workflow or package a public release until host-side I/O and shutdown are bounded and the security/resilience acceptance tests pass. The issue remains open.

### 3.2 Dependency reproducibility and license inventory

Known direct dependencies are recorded in [M1 Dependency, License and Runtime Inventory](m1-dependency-license-inventory.md). The Rust core lockfile is committed, but the desktop Tauri Cargo lockfile and frontend npm lockfile are not committed in the branch. Transitive license review is incomplete.

**Proposed disposition:** complete and commit the desktop lockfiles and generate the direct/transitive dependency and license reports at the start of M2 build foundations. No new dependency may be introduced before its provenance, maintenance, security and license terms are reviewed. Formal legal review remains a pre-public-release gate.

### 3.3 Canonical data contract

The logical model defines raw immutability, provenance, explicit units/timebases, capability states, quality flags and separation of measured, inferred and recommended values. The SQLite schema v1 is experimental, not the product schema.

**Required owner decision:** approve the logical invariants in [M1 Data Model Specification](m1-data-model-specification.md) as the M2 design baseline. Exact channel IDs, physical schema, serialization and migrations are detailed M2 design work.

### 3.4 Performance thresholds

Measured evidence is available for AC source sampling and synthetic SQLite ingestion, but no production guarantee should be inferred from a single Windows 10 machine or from unpaced synthetic producer benchmarks.

**Proposed disposition:** M1 approves the measurement method and records current baselines; M2 must derive numeric limits from the finalized first-release channel inventory and expected source rates. Before live recording is released, verify sustained capture, queue bounds, gap accounting, storage latency, CPU/memory, disk growth and simulator frame-time impact with deterministic replay and appropriate live tests.

### 3.5 Windows 11, packaging and WebView2

The prototype has only been owner-tested on Windows 10. Tauri bundling is disabled and clean-install/WebView2-missing-runtime behaviour has not been demonstrated.

**Proposed disposition:** retain Windows 11 as a target but make no compatibility claim until tested on an actual Windows 11 environment. Define a no-cost verification route and complete packaging/WebView2 work in M2 before first usable release.

### 3.6 Real telemetry fixtures

No representative lawful AC logger CSV or MoTeC LD file has been validated.

**Proposed disposition:** keep CSV import as a candidate, not a supported universal format. Move representative sample validation and parser acceptance into M5; do not claim importer compatibility before those tests pass.

### 3.7 SQLite production safeguards

SQLite feasibility is recommended, but disk-full/busy behaviour, arbitrary truncation/corruption, process RSS, power-loss/hardware-failure durability, production migrations and backup/export recovery were not proven by the disposable prototype.

**Proposed disposition:** carry these as mandatory M2 storage implementation/recovery tests and first-release gates. Keep Issue #8 open until the owner accepts closing the feasibility experiment with these explicit carry-forwards; do not claim those failure modes passed.

## 4. Explicitly not M1 blockers

- Final live race-engineer workstation visual redesign: tracked in [Issue #7](https://github.com/P1K5UP/ApexFoundry/issues/7), planned progressively in M2/M3.
- Advanced analysis, setup optimization, driver acclimatization and predictive recommendations: later milestones.
- Packed ACD decoding and MoTeC LD import: deferred by first-release scope.
- Formal legal review, finalized CLA and public-release security audit: M10/pre-release gates; no external contributions are to be merged before the contributor agreement and policy are finalized.

## 5. Proposed M1 exit decision

M1 can close without pretending every future release test has passed, provided the project owner explicitly accepts all carry-forwards in Section 3 and the following are complete:

- [ ] Owner approves the logical data model invariants as the M2 baseline.
- [ ] Owner accepts Issue #9 as an M2 blocking foundation task, with no production use/release before its security and bounded-I/O acceptance criteria pass.
- [ ] Owner accepts Issue #8 as a completed feasibility experiment with SQLite production safeguards carried as mandatory M2/first-release tests.
- [ ] Owner accepts desktop dependency lockfiles/license inventory as an M2 build-foundation task, with no unreviewed dependencies.
- [ ] Owner accepts Windows 11 and packaging/WebView2 verification as M2/first-release gates; no compatibility claim before evidence.
- [ ] Owner accepts real CSV/LD sample validation as M5 work and no compatibility claim before evidence.
- [x] M2 backlog baseline reconciled against requirements, dependencies, acceptance outcomes and carry-forward risks in `docs/m1-implementation-backlog.md`; individual GitHub issues are to be created after M1 approval.
- [ ] Final M1 exit approval is recorded in GitHub.

**Until the owner approves this disposition, M1 remains open.**