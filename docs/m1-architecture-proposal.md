# M1 — Draft System Architecture Proposal

**Status:** Architecture proposal for review; not an approved implementation decision.  
**Scope:** ApexFoundry first usable release, original Assetto Corsa (2014), Windows 10/11 desktop target, local-first operation.

## 1. Architecture objective

ApexFoundry should have one engineering domain model and one authoritative implementation of engineering calculations, used by both the desktop race-engineer application and the browser analysis interface. Simulator access must remain local. Recording must continue independently of rendering, analysis, or user-interface responsiveness.

The architecture must:
- work without Content Manager, CSP, a user account, cloud backend, or paid service;
- support the original AC shared-memory and UDP interfaces as complementary sources;
- preserve raw observations and their provenance before normalization or analysis;
- represent unavailable, unknown, invalid and unsupported channels explicitly;
- protect capture from UI stalls, expensive calculations and transient failures;
- keep user projects and telemetry local unless the user explicitly exports or shares them;
- allow optional CSP capabilities without making them dependencies.

## 2. Proposed logical components

### A. Simulator acquisition adapters

A local acquisition service owns all simulator-facing resources.

**Shared-memory adapter**
- Opens the original AC physics, graphics and static mappings read-only.
- Uses version-aware structure definitions and bounds checks.
- Records packet IDs and local monotonic observation timestamps.
- Reinitializes safely when the simulator closes, restarts or changes session.

**UDP adapter**
- Performs the documented handshake and subscription lifecycle.
- Receives and validates datagram size/type before decoding.
- Records local receive timestamps, packet counters where available, and malformed/gap diagnostics.
- Handles timeout, dismiss, reconnect and port conflicts without blocking shared-memory acquisition.

**Optional extension adapters**
- Detect CSP or other optional capabilities separately.
- Never assume an extension is installed or enabled.
- Tag every extension-provided field with its source and version.

The two original-AC adapters should remain independently operable. A failure in UDP must not stop shared-memory capture, and vice versa.

### B. Capture coordinator and raw recorder

A capture coordinator combines adapter outputs into a time-ordered local session stream.

Required behaviour:
- Timestamp each observation using a high-resolution monotonic clock; retain a UTC/session anchor separately for human-readable timelines.
- Preserve source packet identifiers, receive order, simulator/session identifiers and source provenance.
- Record raw values before unit conversion, filtering, interpolation or derivation.
- Make gaps, invalid samples, restarts and dropped observations explicit.
- Prioritise durable capture over live analysis and UI updates.
- Use bounded buffering and backpressure with an explicit overload policy; never silently discard data.
- Flush in batches and recover or clearly mark an interrupted/incomplete session after a crash.

The PowerShell investigation probes are not production capture code. In particular, the unified probe's missed 50 Hz schedule slots demonstrate that the current diagnostic loop should not be carried into the product. The separate 10 Hz scheduler pass is useful evidence but does not define the required production sampling cadence. A production collector must be benchmarked with lower-overhead acquisition and independent UDP draining, shared-memory sampling and disk writing.

### C. Normalization and canonical data model

A normalization layer converts supported source fields into canonical units and names only when the conversion is evidenced. It must retain the original raw value and source field.

Each value should be able to express:
- source and field identity;
- raw and normalized representation;
- unit and conversion version;
- observation timestamp and source sequence/packet ID;
- validity and quality flags;
- car, simulator build, session, track and logger context;
- whether the value is measured, simulator-calculated, or ApexFoundry-derived.

Unknown units or semantics remain raw. They must not be assigned guessed units or fed into calculations that require calibrated inputs.

### D. Shared engineering core

This is the single domain layer for:
- vehicle and setup models;
- circuit and session models;
- telemetry synchronization and resampling;
- lap/sector/corner analysis;
- engineering calculations and comparison logic;
- uncertainty, data quality and evidence reporting.

The desktop and browser interfaces must not independently reimplement these rules. The implementation technology is deliberately not selected in this proposal. M1 must compare a shared native library/service approach with a portable core that can also compile to WebAssembly, and verify the practical implications before an ADR selects one.

### E. Local project storage

Storage remains on the user's machine by default.

The storage design should separate:
1. project/session metadata and indexes;
2. immutable raw telemetry/capture segments;
3. normalized and derived analysis results;
4. user-authored setup notes and structured driver feedback;
5. export packages.

M1 should benchmark an embedded relational database (for metadata, indexes and transactional state) against append-only chunked files for high-volume raw samples. A hybrid design is a candidate, not yet a decision. File formats need schema versions, checksums, crash recovery and migration rules. No telemetry or physics files belong in the public GitHub repository.

### F. Desktop race-engineer application

The desktop application is the primary live product surface. It should:
- start and supervise the local acquisition service;
- show connection, session and recording health;
- provide a compact low-distraction view and a detailed engineer workstation;
- allow completed-lap review while recording continues;
- show data gaps, unavailable channels and warnings clearly;
- never control the simulator or write to car physics files.

The exact desktop framework and packaging approach remain open for the technology comparison.

### G. Browser analysis interface

The browser interface should support offline project review, lap comparison, telemetry visualization, setup comparison, reports and project organization.

A static hosted website can distribute the interface but cannot itself read Windows shared memory or receive arbitrary local UDP traffic. Live browser access therefore requires the local companion. The browser can also work without that companion by importing a user-selected project/export.

The browser and desktop must consume the same canonical project and engineering interfaces. The browser is not a separate implementation of the engineering rules.

## 3. Proposed runtime and data flow

```mermaid
flowchart TD
    AC[Assetto Corsa 2014]
    SM[Read-only shared-memory adapter]
    UDP[UDP telemetry adapter]
    EXT[Optional extension adapters]
    CAP[Capture coordinator]
    RAW[Raw session recorder]
    NORM[Normalization and quality layer]
    CORE[Shared engineering core]
    STORE[Local project storage]
    DESK[Desktop race-engineer UI]
    WEB[Browser analysis UI]
    EXP[Explicit export / import]

    AC --> SM
    AC --> UDP
    AC -. optional .-> EXT
    SM --> CAP
    UDP --> CAP
    EXT --> CAP
    CAP --> RAW
    RAW --> STORE
    RAW --> NORM
    NORM --> CORE
    CORE <--> STORE
    CORE --> DESK
    CORE --> WEB
    STORE --> EXP
    EXP --> WEB
```

This is a logical architecture. It does not prescribe process boundaries, programming language, IPC protocol, database, UI toolkit or packaging technology.

## 4. Local interface and security boundary

The local companion is a security boundary because a browser page may connect to it.

If a loopback HTTP/WebSocket API is selected:
- bind only to loopback interfaces, not all network interfaces;
- use an unpredictable per-launch capability/token for local clients;
- validate request origin and apply a strict allowlist;
- reject cross-origin state-changing requests by default;
- expose the minimum read-only telemetry/project operations needed by the UI;
- keep filesystem access, arbitrary command execution and simulator writes out of the browser API;
- use explicit user confirmation for import/export and any future destructive operation;
- do not expose credentials, driver identity or unrelated local files;
- document the local service, ports, firewall behaviour and shutdown lifecycle.

A Windows named-pipe IPC design may be safer/easier for a desktop-only client, but browser access would need a separate supported bridge. Compare both options and their attack surfaces before choosing.

## 5. Technology decision still required

The architecture must not choose a language based only on familiarity or theoretical speed. The M1 benchmark should compare the already-discussed candidates (Python, C# and C++) using the same representative workload.

Evaluate:
- read-only mapping and UDP support;
- sustained acquisition cadence and jitter;
- CPU and memory overhead while AC is running;
- bounded buffering and disk throughput;
- Windows 10/11 compatibility;
- packaging and update size;
- crash recovery and diagnostics;
- ability to share the engineering core with the browser;
- dependency and license compatibility;
- developer maintainability.

The shared-core comparison should include:
- native core behind a local service/API;
- portable core with a WebAssembly build;
- any practical hybrid needed to keep acquisition native and engineering calculations shared.

No technology is approved by this draft.

## 6. Failure handling and integrity requirements

The first implementation design must specify behaviour for:
- AC not running, session not active, pause/replay, simulator restart and mapping disappearance;
- UDP port already in use, handshake rejection, timeout and reconnect;
- optional extension absent or version mismatch;
- malformed or truncated packets and unsupported structure versions;
- slow disk, full disk, process crash and interrupted session;
- UI unresponsive or analysis overloaded while capture continues;
- corrupted, partially written or unsupported project files.

A session should have an explicit state such as connecting, recording, paused/suspended, stopping, complete or incomplete. State transitions and reasons must be persisted. Do not silently join two simulator runs into one session after a restart.

## 7. Recommended first-release boundaries

**Include in the initial architecture:**
- local desktop app and local acquisition companion;
- shared-memory and UDP adapters for original AC;
- local session recording with raw provenance and integrity checks;
- capability-aware car and setup inspection for readable files;
- generic CSV import as the first offline format, after sample validation;
- basic live session state and recording-health display;
- offline lap/sector and telemetry comparison using validated channels.

**Keep optional or deferred:**
- packed `data.acd` decoding;
- CSP-only data;
- MoTeC `.ld` until a real AC-generated sample is validated;
- automated setup optimization and predictive recommendations;
- advanced driver acclimatization and test-repeatability scoring;
- any cloud account, hosted database or automatic telemetry upload.

## 8. Decisions needed for the formal ADR

The formal architecture decision record should resolve:
1. process layout and local companion responsibilities;
2. desktop UI framework and packaging;
3. engineering-core implementation and browser-sharing strategy;
4. IPC/API protocol and local security controls;
5. project storage and raw telemetry file layout;
6. capture cadence, timestamp model, buffering and overload behaviour;
7. baseline versus optional simulator adapters;
8. first-release feature boundary and unsupported-data behaviour.

The next step is a measured technology and storage comparison, followed by a proposed ADR for user approval. This proposal itself does not authorize implementation.


## Technology and first-release boundary reassessment

The current leading implementation recommendation is documented in [M1 Technology Decision Assessment](m1-technology-decision-assessment.md): Tauri 2 + a separate Rust local companion + shared TypeScript engineering core + SQLite-first storage + named-pipe IPC. This supersedes the earlier C#-first preference pending prototype evidence and project-owner approval.

For the first release, live simulator capture is a desktop workflow. The static browser application focuses on offline import/review of user-selected ApexFoundry exports. This avoids requiring a hosted browser page to connect to a local service, with its additional origin/private-network security and compatibility burden. A later milestone may reconsider browser live access.

Windows 11 is the primary supported OS target. Windows 10 22H2 compatibility is a best-effort compatibility objective with an explicit OS end-of-support warning, not a promise that the operating system remains secure.


## Rust-first implementation refinement

The project owner has approved a Rust-first direction for the disposable M1 prototype. The proposed shared engineering core is now Rust rather than TypeScript. It should compile natively for desktop/live analysis and to WebAssembly for offline browser analysis where feasible. TypeScript remains the presentation layer for charts, controls, navigation and accessibility, not a parallel source of engineering calculations.

The native Rust layer owns simulator acquisition, normalization, validation, time alignment, engineering calculations, storage access, recording and lifecycle recovery. The acquisition path must be isolated from UI rendering and use bounded queues with visible backpressure/overflow metrics. SQLite is accessed through the native Rust layer.

The browser target is offline-first and uses the same Rust core compiled to WebAssembly in a worker. WebAssembly performance, memory, initialization, browser compatibility and output parity must be measured; native performance must not be assumed to transfer directly to WebAssembly. If a browser workflow cannot meet requirements, defer or narrow that workflow rather than duplicate engineering logic in TypeScript.

This is a prototype direction, not final stack approval. See the [technology decision assessment](m1-technology-decision-assessment.md) and [disposable prototype plan](m1-disposable-prototype-plan.md).
