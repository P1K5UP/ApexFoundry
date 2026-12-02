# M1 — Technical Architecture and Investigation Plan

## Purpose

M1 converts the approved product definition into a technically verified architecture and an executable development plan. It does not authorize implementation of product features. The output must identify what the original Assetto Corsa (2014) actually exposes, what can be accessed reliably and permissibly, and how ApexFoundry can capture and analyse it without compromising simulator performance or user privacy.

## Baseline test environment

- Operating system: Windows 10 (developer environment); Windows 11 is also a required desktop compatibility target.
- Simulator: original Assetto Corsa (2014), Steam App ID 244210.
- Reported Steam Build ID: 14923034.
- Reported Content Manager: 0.8.2895.40668 (x86).
- Reported Custom Shaders Patch: 0.3.1.
- Content Manager and CSP are optional test-environment components, not assumed dependencies.
- Baseline tests must distinguish original simulator interfaces from optional extension capabilities.

These environment details are developer-reported and should be rechecked when tests are run. Record exact OS build, simulator build, car, track, session type, settings, and relevant extension versions with each test.

## Preliminary desk-research findings (not yet validated on the project test system)

### Original AC UDP remote telemetry

A reproduced copy of the 2014 Kunos remote-telemetry protocol document identifies a UDP client handshake and subscription model, including continuous update and lap/spot-event subscriptions. The document specifies UDP port 9996 and describes a per-physics-step update message containing speed, accelerations, lap timing/count, throttle, brake, clutch, RPM, steering, gear, wheel angular speed, slip/load/tyre-related values, normalized track position, slope, and car coordinates. It also describes lap/spot events. See the [protocol reproduction and source attribution](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html), which attributes the original document to Kunos programmer Giovanni Romagnoli.

Important limitations:
- The document explicitly does not explain how to enable remote telemetry in the game.
- It is a historical 2014 protocol document; current behaviour on Steam Build 14923034 must be tested.
- The listed fields are not proof that every field is populated or reliable for every car/session.
- UDP delivery characteristics, packet loss, ordering, timestamps, and reconnect behaviour need measurement.
- The protocol's per-physics-step statement must be confirmed empirically, not treated as a guaranteed sample rate.

A first read-only availability probe has been added at [tools/probes/Probe-AcSharedMemory.ps1](../tools/probes/Probe-AcSharedMemory.ps1). It attempts read access to the three named mappings and reports whether Windows can open them. It does not read or parse telemetry values and does not modify simulator data. Run it only while AC2014 is in an active driving session. A successful result confirms mapping availability only; structure correctness and data quality still require separate tests.

The historical original-AC shared-memory reference documents the three mappings and structures `SPageFilePhysics`, `SPageFileGraphic`, and `SPageFileStatic`, including a 2016 update for AC 1.5+: [AssettoCorsaMods shared-memory reference](https://www.assettocorsamods.net/threads/doc-shared-memory-reference.58/). The Custom Shaders Patch ecosystem also contains a Python reader with explicit `_pack_ = 4` layouts and the mapping names: [CSP acc-extension-apps sim_info.py](https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py). These are useful technical references, not a substitute for validating offsets against the installed build.

A second read-only diagnostic, [Read-AcSharedMemory.ps1](../tools/probes/Read-AcSharedMemory.ps1), now reads a small subset of documented fields: physics packet ID, throttle, brake, fuel, gear, RPM and speed; graphics packet ID, status, session, current time, completed laps and sector index; and static shared-memory/game version, car model and track. It deliberately avoids player-name fields and opens views with read-only access. The reported values are preliminary until checked against controlled simulator states and repeated snapshots. The diagnostic is a test instrument, not product code.

### Original AC Windows shared memory

Community C# readers describe three named shared-memory regions for static information, physics, and graphics/session information, with event/polling wrappers. One MIT-licensed example reports configurable polling intervals and uses a 10 ms default physics polling interval; that is the wrapper's polling choice, not proof of the simulator's internal update rate. See [rsys-dev/accsharedmemory](https://github.com/rsys-dev/accsharedmemory) and its upstream reference to the original Assetto Corsa shared-memory forum thread.

This is a strong candidate for direct local capture, but the exact structure definitions, memory layout, update semantics, synchronization, version compatibility, and channel meanings must be checked against reliable original-AC references and tested against the developer's installation. Do not copy third-party implementation code into ApexFoundry without reviewing its license and provenance.

### Initial investigation stance

Treat shared memory and UDP as parallel candidates until the same repeatable test sessions establish their respective coverage, timing, reliability, operational requirements, and performance impact. They may prove complementary rather than mutually exclusive. No acquisition technology or implementation language is selected by this desk research.

## Investigation workstreams

### M1.1 — Simulator interfaces and live telemetry

Identify and test original AC interfaces for:
- physics and driver-input telemetry;
- graphics, lap, sector, and track-position information;
- static/session metadata;
- session start, pause, transition, finish, and shutdown detection;
- supported polling or event mechanisms, sampling behaviour, timestamps, units, and coordinate systems.

For each channel, record its name, meaning, unit, source interface, update rate or observed sampling behaviour, validity conditions, and whether it is directly measured, simulator-calculated, or derived by ApexFoundry. Do not assume a channel exists merely because a third-party tool displays a similarly named value.

Compare original AC interfaces with optional CSP-provided capabilities. Optional features must be detected and isolated so their absence does not break baseline operation.

### M1.2 — Vehicle and setup data access

Inventory representative Kunos and modded vehicle data:
- unpacked configuration files and formats;
- packed archives and their access constraints;
- setup definitions and available setup values;
- LUT and other referenced data files;
- units, ranges, defaults, inheritance, and missing/optional parameters.

Determine what can be parsed without modifying game files or redistributing proprietary content. Record legal/technical uncertainties. Define a capability model that represents supported, unsupported, missing, and unknown parameters explicitly.

### M1.3 — Offline telemetry and import formats

Survey real files produced by AC and commonly used telemetry tools, including files the developer can lawfully provide. Establish a small representative test corpus with provenance and permission recorded. Identify candidate formats, metadata, channel naming, timestamps, units, lap boundaries, and known limitations.

Do not promise compatibility with a format until a real sample has been parsed and validated. Preserve original source samples and metadata separately from normalized and derived representations.

### M1.4 — Local companion and desktop architecture

Compare viable Windows desktop and local bridge approaches against:
- access to simulator interfaces;
- reliability and failure recovery;
- resource overhead and sampling latency;
- Windows 10 and Windows 11 support;
- packaging and update complexity;
- security of local IPC/network endpoints;
- maintainability, testability, and licensing;
- fit with the shared engineering core and browser interface.

Candidate implementation languages and frameworks are options to benchmark, not decisions already made. Do not choose solely by familiarity or theoretical performance.

### M1.5 — Shared core, storage, and browser boundary

Define boundaries between:
- simulator acquisition and local companion;
- canonical vehicle/session/telemetry models;
- analysis and engineering calculations;
- local persistence and import/export;
- desktop live interface;
- browser-based offline analysis.

Identify which components can run in-browser, which require local native access, and how both interfaces consume the same validated models and calculations. Design for local-first operation without mandatory accounts, cloud services, or paid infrastructure.

### M1.6 — Verification, performance, and data integrity

Create a repeatable benchmark and test protocol before setting numeric thresholds. Measure:
- sample loss, duplication, ordering, and timestamp integrity;
- channel update rates and jitter;
- session-boundary detection and interrupted-session recovery;
- CPU, memory, disk, and simulator frame-time impact;
- sustained capture duration and file integrity;
- behaviour under load and during simultaneous live review;
- Windows 10/11 differences.

Set acceptance thresholds from observed baseline data, representative hardware, and product needs. Do not invent arbitrary performance targets before measurement. Capture must take priority over live analysis.

### M1.7 — Security, privacy, and licensing review

Document local interfaces, permissions, imported-file threat surfaces, data locations, retention/deletion, and dependency licenses. Verify that proposed simulator access and any handling of game/mod data are compatible with applicable terms and permissions. No proprietary game or mod files are to be committed to the public repository.

## Required M1 deliverables

1. **Simulator interface report:** tested interfaces, channel inventory, units, sampling, timing, limitations, and reproducible test evidence.
2. **Vehicle-data feasibility report:** supported file inventory, parser feasibility, capability-model proposal, and unresolved access/licensing constraints.
3. **Telemetry format report:** candidate offline formats and validated sample corpus.
4. **Architecture decision record:** desktop/local bridge, shared core, browser boundary, storage, IPC, and packaging choices with alternatives and trade-offs.
5. **Data model specification:** canonical session, vehicle, track, lap, channel, sample, provenance, and data-quality structures.
6. **Verification plan:** test matrix for Windows 10/11, representative cars/tracks/sessions, capture integrity, performance, and failure recovery.
7. **Implementation backlog:** sequenced tasks linked to requirement IDs, with acceptance tests and dependencies.
8. **M1 review checkpoint:** explicit decision on feasibility, risks, scope adjustments, and approval before implementation starts.

## Exit criteria

M1 is complete only when:
- required first-release workflows have a feasible, evidence-backed technical design;
- simulator interfaces and channel availability have been demonstrated on the recorded AC baseline;
- unknown or inaccessible data is clearly separated from supported capabilities;
- desktop, browser, local bridge, shared-core, and storage responsibilities are documented;
- Windows 10/11 compatibility strategy and test matrix are defined;
- capture reliability and performance tests have measurable, evidence-derived acceptance thresholds;
- data formats, provenance, privacy, security, and licensing constraints are addressed;
- implementation tasks are traceable to approved requirements and have testable acceptance criteria;
- the user approves the architecture and M1 exit review.

**Implementation remains out of scope until the M1 exit review is approved.**


## Hands-on result — read-only shared-memory snapshots

**Preliminary result: PASS for successful reads and plausible behaviour of the selected fields on the developer's test installation.** The developer ran `Read-AcSharedMemory.ps1` in three states: stationary in the pits, driving at speed, and later at low speed. All three invocations completed and returned values from the physics, graphics, and static mappings.

| Field | Stationary pits | Driving | Later, low speed |
|---|---:|---:|---:|
| Physics packet ID | 2279 | 12081 | 18144 |
| Throttle / brake | 0 / 0 | 0 / 0 | 0 / 0 |
| Fuel | 30.00000 | 29.42027 | 29.31527 |
| Raw gear value | 1 | 5 | 4 |
| RPM | 900 | 6134 | 1113 |
| Speed (km/h) | 0.000319 | 179.7153 | 10.48999 |
| Graphics packet ID | 1495 | 8213 | 12017 |
| Status / session | 2 / 0 | 2 / 0 | 2 / 0 |
| Current time | 0:07:740 | 0:37:143 | 0:55:338 |
| Completed laps / sector index | 0 / 0 | 0 / 0 | 0 / 1 |

All three snapshots reported shared-memory version 1.7, Assetto Corsa version 1.16.4, one session, one car, car model `gt4_bmw_m4`, and track `tmm_lausitzring`.

The packet IDs advanced across snapshots. Fuel, RPM, raw gear, speed, and sector index changed plausibly with the described driving states. Gear is an encoded field rather than a display gear number; with the documented convention (0 reverse, 1 neutral, 2 first), raw 5 corresponds to fourth gear and raw 4 to third gear.

### What this result establishes

- The diagnostic can open read-only views and successfully read the selected fields on this installation.
- The selected physics and graphics values are not static snapshots; packet IDs advance and several values respond plausibly to simulator state.
- Static metadata fields return plausible version, car, and track identifiers.
- No write access to simulator memory is used by the diagnostic.

### What remains unproven

- The full structure layouts and all offsets have not been independently validated.
- Exact update rates, wall-clock freshness, sample loss, ordering, and synchronization have not been measured.
- Throttle and brake were zero in all three supplied snapshots, so their scaling and response have not yet been empirically checked.
- The result covers one reported simulator installation/build, car, and track; compatibility across versions and mods remains open.
- Simulator `currentTime` is session timing, not a wall-clock timestamp and cannot establish acquisition frequency.

### Next test

Build or run a short, read-only repeated sampler that records wall-clock timestamps alongside packet IDs and selected values. In a controlled session, deliberately apply throttle and brake, change gears, vary speed, and observe a session transition. Use this to validate field response, update behaviour, data freshness, and capture overhead. Keep the sampler as an investigation instrument; it is not product implementation.


### Repeated sampling probe — added, awaiting execution

A third read-only investigation tool is committed at [Sample-AcSharedMemory.ps1](../tools/probes/Sample-AcSharedMemory.ps1). It opens the physics and graphics mappings with read-only access, keeps those views open during a short capture, and records selected fields with UTC wall-clock timestamps and elapsed milliseconds. The default capture is 15 seconds with a 100 ms target sampling interval. It writes a CSV locally and reports sample count, observed average sampler interval, and distinct packet-ID counts.

The requested 100 ms interval is only the probe's sampling target. It is not an assertion about Assetto Corsa's internal update rate. Packet IDs and wall-clock timestamps will help distinguish sampler cadence from simulator data freshness. This probe does not yet test synchronization between physics and graphics mappings or prove that every sample contains a new simulator update.

Run from the folder containing the script while AC2014 is active:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Sample-AcSharedMemory.ps1"
```

For the most useful first test, use a Practice session and perform a controlled sequence during the 15-second capture: remain stationary briefly, apply throttle, accelerate and change gears, then apply the brake when safe. Note approximately when each action occurs. If practical, repeat a capture while driving steadily. Share the console summary and attach the resulting CSV in the project chat for analysis; do not commit telemetry CSVs or proprietary game/mod files to the public repository.

The CSV is generated in the current folder with a timestamped filename. Treat it as private session data. The sampler is an M1 diagnostic, not product code. Its actual runtime behaviour still needs validation on Windows PowerShell 5.1 and the recorded AC installation.


### Repeated shared-memory sampling — preliminary PASS

The developer ran `Sample-AcSharedMemory.ps1` successfully against the active AC2014 session. The 15-second capture completed and wrote a local CSV (not committed to the repository).

| Measurement | Observed result |
|---|---:|
| Samples | 150 |
| Elapsed capture time | 14,908.1 ms |
| Average sampler interval | 100.1 ms |
| Distinct physics packet IDs | 150 |
| Distinct graphics packet IDs | 150 |

Both physics and graphics packet IDs were distinct in all 150 sampled rows. This indicates that each mapping's packet ID changed between every pair of observations at the probe's approximately 10 Hz cadence during this capture. The sampler itself ran close to its 100 ms target.

This is a positive preliminary result for repeated read-only sampling and observed packet progression on this installation. It does **not** establish the simulator's actual internal update frequency, prove that every simulator update was captured, measure packet loss between observations, validate synchronization between physics and graphics pages, or prove all field offsets and meanings. The CSV has not yet been inspected, so controlled throttle/brake response and detailed value behaviour remain unverified.

The CSV remains private session-derived telemetry and must not be committed to the public repository. Next, inspect the CSV locally to check timestamp progression, packet-ID deltas, duplicate/stale observations, and channel response. Then run a controlled capture with clearly timed throttle, brake, gear, and session-state changes if the first CSV does not already contain enough evidence.


### Repeated shared-memory CSV inspection — preliminary PASS

The developer supplied the CSV produced by the 15-second sampler. The file was inspected locally and was not committed to the repository.

Observed:
- 150 rows; elapsed time from first to last sample: 14,883.8 ms; mean observed interval: 99.9 ms. The sampler console reported 14,908.1 ms total and 100.1 ms average interval.
- All 150 physics packet IDs and all 150 graphics packet IDs were unique. Both counters increased at every observed transition; neither had a non-increasing transition.
- Physics packet-ID increments averaged 33.3 per observation interval (range 24–42); graphics increments averaged 25.4 (range 16–32). These are counter deltas observed at roughly 100 ms sampling, not measured simulator update frequencies.
- Throttle range: 0–0.54295 (nonzero in 93 samples). Brake range: 0–0.4409748 (nonzero in 41 samples).
- Speed range: approximately 0–80.19 km/h. RPM range: 900–9,191. Raw gear values observed: 1, 2, and 3. Fuel decreased from 30.00000 to 29.92887.
- StatusRaw, SessionRaw, CompletedLaps, and CurrentSectorIndex remained constant at 2, 0, 0, and 0 throughout this capture.

### What this result establishes

- The sampler ran at approximately its requested 100 ms cadence for this capture.
- Both packet counters advanced between every pair of observations.
- Throttle and brake fields varied during the recorded driving activity, and speed, RPM, gear, and fuel also varied plausibly.
- This improves confidence that the selected dynamic fields are being read and respond to simulator activity on the tested AC installation.

### What remains unproven

- The counter increments do not establish AC's internal update frequency; multiple simulator updates may occur between observations.
- No conclusion can yet be made about updates missed between samples, packet loss at the source, or exact freshness latency.
- Physics and graphics reads are sequential and have not been proven synchronized.
- This capture did not exercise session transitions, lap completion, or sector changes; those fields remained constant.
- The complete structures, every offset, and field scales/semantics have not been independently validated.
- Only one reported AC installation/build and one capture are represented.

The CSV is private session-derived telemetry and must remain outside the public repository. No further attachment is needed for the next planned investigation unless a later diagnostic produces an ambiguity that cannot be resolved from its console summary.


## Original AC UDP remote telemetry — protocol review and first probe

### Protocol documented by Kunos (2014)

The reproduced original protocol document, attributed to Giovanni Romagnoli (Kunos Simulazioni), describes:
- UDP endpoint port 9996.
- A 12-byte handshake consisting of three 32-bit integers: identifier, version, and operation ID.
- Operation IDs: 0 handshake, 1 subscribe to continuous updates, 2 subscribe to spot events, and 3 dismiss.
- A handshake response containing car, driver, track and track-configuration identifiers.
- A continuous RTCarInfo update structure documented with speed in multiple units, ABS/TC and pit/limiter flags, three-axis acceleration, lap timing/count, throttle, brake, clutch, RPM, steering, gear, wheel angular speeds, tyre slip/load/camber/radius-related values, normalized track position, slope and car coordinates.
- A separate RTLap spot-event structure for lap-related events.

Reference: [Original AC UDP Remote Telemetry protocol reproduction](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html). The source itself explicitly does not explain how to enable the in-game service. Therefore, the protocol description is a research baseline, not proof that every field is present, correctly populated, or available on the current Steam build.

A contemporary original-AC project reports that the built-in PC UDP service responds to a handshake on port 9996 without additional enablement, and uses shared memory alongside UDP for complementary data (for example, fuel). This is secondary implementation evidence only; ApexFoundry must verify behaviour directly on the recorded installation: [OnTrack implementation notes](https://github.com/Chrixco/OnTrack).

### First read-only probe

Added [tools/probes/Probe-AcUdpTelemetry.ps1](../tools/probes/Probe-AcUdpTelemetry.ps1). The probe:
1. Opens a local UDP client to 127.0.0.1:9996.
2. Sends the documented 12-byte handshake (identifier 1, version 1, operation 0), retrying within a bounded timeout.
3. If any response arrives, sends operation 1 to subscribe to continuous updates.
4. Captures for a bounded interval and reports total packet count, packets whose first byte is the documented RTCarInfo identifier 'a', other packet count, packet-size distribution, and observed inter-arrival timing.
5. Does not write packet payloads to disk or print driver-name fields; sends operation 3 to dismiss during cleanup.

Run from the folder containing the script while original AC2014 is active in a Practice session:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\\Probe-AcUdpTelemetry.ps1"
```

The default test uses a 10-second capture and an 8-second handshake timeout. It is local-only and does not require opening firewall ports or changing simulator configuration. If it reports no handshake response, record the output and stop; do not change settings or firewall rules until the result is diagnosed.

### Interpretation limits

- A handshake response establishes endpoint responsiveness, not correct parsing of the continuous packet.
- Packet sizes and counts are transport observations, not proof of channel semantics or the simulator's internal update frequency.
- The current probe intentionally does not parse RTCarInfo fields; packet layout, alignment, field offsets, units and values need a separate validated parser/test.
- UDP delivery may exhibit loss, duplication, reordering or burstiness; measure rather than assume.
- The protocol's documented per-physics-step update claim must be tested empirically on this installation.
- UDP and shared memory may be complementary rather than mutually exclusive. In particular, verify channel overlap and gaps before choosing a single source.


### Original AC UDP handshake and continuous stream — PRELIMINARY PASS

The developer ran the read-only `Probe-AcUdpTelemetry.ps1` against the active AC2014 installation (reported Steam Build ID 14923034; AC version 1.16.4). The local UDP handshake to `127.0.0.1:9996` received a 408-byte response. After subscribing to continuous updates, the 10-second capture received 1,203 packets.

| Measurement | Observed result |
|---|---:|
| Handshake response | 408 bytes |
| Capture duration | 10.0 s |
| Total received packets | 1,203 |
| Packets classified as RTCarInfo by first-byte identifier 'a' | 1,203 |
| Other packets | 0 |
| Packet size distribution | 328 bytes x 1,203 |
| Mean inter-arrival interval | 8.32 ms |
| Observed interval range | 0.19 to 28.26 ms |
| Observed receive rate across first-to-last packet span | 120.2 packets/s |

**Assessment:** preliminary PASS for handshake responsiveness and sustained receipt of consistently sized 328-byte packets matching the documented RTCarInfo identifier on this installation. The result demonstrates that the original AC UDP remote-telemetry endpoint is operational locally without a configuration or firewall change during this test.

**Interpretation limits:** this probe classifies packets by their first byte and size; it does not parse the 328-byte payload or validate individual field offsets, alignment, units, scales, or semantics. The 120.2 packets/s figure is the observed receiver rate for this capture, not proof of the simulator's internal physics update frequency. The interval range shows timing variation at the receiver; this capture alone does not quantify packet loss, duplication, reordering, end-to-end latency, or long-duration reliability. The 408-byte handshake response size is recorded as observed and has not been decoded.

**Next investigation:** build a separate read-only RTCarInfo field-validation probe. First establish the binary layout and offsets from reliable protocol implementations/references, then compare selected UDP values (for example speed, throttle, brake, RPM, steering, gear, and position) against controlled simulator actions. Compare overlapping channels with shared memory and identify useful channels available from only one interface. Keep both acquisition paths as candidates until field coverage, timing, reliability, operational complexity, and performance have been compared.

### UDP field validation and shared-memory comparison probe — prepared

Added [tools/probes/Validate-AcUdpFields.ps1](../tools/probes/Validate-AcUdpFields.ps1). This read-only Windows PowerShell 5.1 diagnostic:
- Performs the original AC UDP handshake and subscribes to RTCarInfo updates.
- Validates the expected 328-byte packet length and declared size before reading selected fields.
- Summarizes observed speed, throttle, brake, clutch, RPM, steering, raw gear, lap time, normalized track position, and packet inter-arrival timing.
- At a configurable packet cadence, reads the overlapping speed, throttle, brake, RPM, and raw gear fields from the original AC physics shared-memory mapping and reports absolute differences and raw-gear mismatches.
- Writes no telemetry payloads or CSV files and does not modify simulator memory.

The parser uses the documented little-endian RTCarInfo layout: speed at byte offset 8, throttle 56, brake 60, clutch 64, RPM 68, steering 72, gear 76, lap time 40, and normalized track position 308. These offsets are a test hypothesis grounded in the protocol reference and independent implementations, not yet validated on this installation. The RTCarInfo header includes a four-byte identifier area and a 32-bit declared size; the probe validates the first identifier byte and declared size before parsing.

References consulted:
- [Kunos original UDP protocol reproduction](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html)
- [Independent 328-byte RTCarInfo layout and offsets](https://github.com/MacManley/assetto-corsa-udp)
- [Independent packet layout reference](https://github.com/vpicon/acudp/blob/main/UDP.md)

Run from the folder containing the script while AC2014 is active in Practice:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Validate-AcUdpFields.ps1"
```

For the 20-second default capture, begin with the car stationary/coasting for about 3 seconds, then apply throttle and accelerate/change gears for several seconds, then brake when safe. The console summary reports ranges across the capture; it does not retain a time series. The shared-memory comparison is sampled periodically alongside the UDP stream. These reads are close in time but not atomic, so small instantaneous differences are expected.

The test is intended to establish plausible channel response and quantify agreement between overlapping channels. It does not by itself prove every field semantic, exact synchronization, or cross-version compatibility. No implementation architecture is selected by this probe.


### UDP field validation and shared-memory comparison — preliminary PASS

The developer ran `tools/probes/Validate-AcUdpFields.ps1` during a 20-second controlled AC2014 Practice capture. The handshake returned 408 bytes; the capture contained 2,329 valid 328-byte RTCarInfo packets, with zero invalid RTCarInfo-sized packets and zero other packets.

| UDP field | Observed minimum | Observed maximum | Observed mean |
|---|---:|---:|---:|
| Speed (km/h) | 0.00 | 132.63 | 37.72 |
| Throttle | 0.000 | 1.000 | 0.341 |
| Brake | 0.000 | 1.000 | 0.093 |
| Clutch | 0.000 | 1.000 | 0.561 |
| Engine RPM | 900 | 9,267 | 4,493 |
| Steering (unit/scale not yet verified) | -33.885 | 8.415 | -1.074 |
| Raw gear | 1 | 4 | 2 |
| Lap time (ms) | 35,556 | 55,572 | 45,710 |
| Normalized track position | 0.0654 | 0.1072 | 0.0742 |

Mean UDP inter-arrival interval was 8.59 ms (observed range 0.88 to 62.58 ms). The receive count and mean interval are receiver-side observations, not proof of the simulator's internal physics update rate.

At 194 periodic paired observations, UDP and shared-memory comparisons were:

| Channel | Mean absolute difference | Maximum absolute difference |
|---|---:|---:|
| Speed (km/h) | 0.014 | 0.126 |
| Throttle | 0.0002 | 0.0119 |
| Brake | 0.0001 | 0.0163 |
| RPM | 5.2 | 157.8 |
| Raw gear | 0 mismatches | 0 mismatches |

**Assessment:** preliminary PASS for plausible response of the selected UDP fields under the tested driving conditions and strong agreement of the overlapping speed, throttle, brake, RPM, and raw gear channels with nearby shared-memory reads on this installation. The tested parser offsets are supported by this controlled comparison for the overlapping fields, although exact synchronization is not established.

**Limits and remaining validation:** the reads are not atomic, so differences are expected. The capture covered only a short portion of the circuit (normalized track position 0.0654 to 0.1072); it does not validate a full-lap position progression, lap/sector transitions, session transitions, or track-position wrap behavior. Steering units/scale and the exact semantics of all parsed fields remain unverified. Clutch was observed to vary between 0 and 1, but its exact interpretation and usefulness need separate assessment. Packet timing showed a 0.88 to 62.58 ms interval range; this short capture does not establish long-duration jitter, loss, reordering, or latency.

**Next investigation:** perform a full-lap capture to validate normalized track-position progression and lap-time behavior across the start/finish line, while continuing to compare the shared channels. Then complete a channel-coverage matrix for UDP versus shared memory (including fields available only through one interface), and assess sustained timing/reliability before choosing a data-acquisition strategy.


### Full-lap validation extension — prepared

Updated `tools/probes/Validate-AcUdpFields.ps1` (default capture 120 seconds) to report first/last normalized track-position values, count likely normalized-position wraps (previous value above 0.8 followed by a value below 0.2), count likely lap-timer resets (a decrease greater than 1 second after the prior timer exceeded 5 seconds), and report first/last lap-time values. It remains read-only, writes no telemetry payloads, and continues the periodic shared-memory comparison. The wrap/reset counters are diagnostic heuristics to be checked against the actual session and driving sequence, not authoritative lap-event detection.

Run while active in AC2014 Practice, begin close to the start/finish line, and complete at least one full lap during the 120-second capture. This should exercise normalized track-position progression and lap-time reset behaviour. If a safe full lap cannot be completed within the capture, rerun with a suitable duration (maximum 120 seconds per run) or report that fact with the output.


### Follow-up UDP capture — short run and anomalous fields

The developer ran the local copy of `Validate-AcUdpFields.ps1`, which reported a 20-second capture. This did not provide the intended full-lap test: the developer was at Spa and had not progressed beyond the first hairpin at Turn 1 when the capture ended.

Observed summary:
- 2,548 valid 328-byte RTCarInfo packets; zero invalid-sized or other packets.
- Speed: 7.06–242.42 km/h (mean 129.91).
- Throttle: 0–1 (mean 0.717); brake: 0–1 (mean 0.082).
- Clutch: fixed at 1.000 throughout this capture.
- RPM: 474–9,504; raw gear: 1–6.
- Steering: -10.530 to 250.000; units/scale and the 250 maximum require investigation.
- Lap time: 8–159,651 ms; the 8 ms minimum is anomalous and requires investigation.
- Normalized track position: 0.0000–0.9999. This range is not accepted as proof of a completed lap: the short driving sequence did not cross a verified start/finish line, and the position behaviour needs further validation.
- UDP inter-arrival interval: mean 7.85 ms; range 0.62–32.35 ms.
- 212 paired shared-memory observations: zero raw-gear mismatches; mean absolute differences were 0.027 km/h speed, 0.0009 throttle, 0.0001 brake, and 3.0 RPM. Maximum differences were 0.427 km/h, 0.1200, 0.0096, and 88.3 RPM respectively.

**Assessment:** packet framing and the overlapping speed, brake, RPM, and gear channels remain encouraging. The larger maximum throttle difference and the clutch, steering, lap-time, and normalized-position anomalies mean those fields must not yet be treated as validated. The capture is not a full-lap validation and does not establish lap-event detection.

**Probe correction:** the repository version of `Validate-AcUdpFields.ps1` has now been extended to a 240-second default capture, with a configurable maximum of 300 seconds, to accommodate longer circuits such as Spa. The earlier 120-second default was not present in the local copy used for this run. Before the next test, overwrite the local file from the current repository version and verify the displayed capture duration before driving.


### Full-lap UDP progression test — preliminary PASS

The developer ran the updated read-only UDP validation probe during an AC2014 Practice session at Spa. The console confirmed a 240-second capture. The probe received 29,936 valid 328-byte RTCarInfo packets, with zero invalid-sized packets and zero other packets.

Observed progression:
- Normalized track position: 0.0000–1.0000; first value 0.0416, last value 0.0009.
- Likely normalized-position wraps (previous value above 0.8 followed by below 0.2): 2.
- Likely lap-time resets (timer decrease greater than 1 second after exceeding 5 seconds): 2.
- Lap time: 2–207,966 ms; first value 89,691 ms, last value 74 ms.
- UDP inter-arrival interval: mean 8.02 ms; range 0.60–27.27 ms.

The two position-wrap detections and two lap-time-reset detections agree, providing strong evidence that the capture observed two start/finish transitions. This is a preliminary PASS for full-lap position progression and lap-timer reset behaviour on this test session. The counters remain heuristic indicators, not authoritative lap-event detection; a later validation should compare them with simulator-reported completed-lap/session data or known lap events.

The same capture continued to show close agreement between UDP and nearby shared-memory reads:
- 2,494 paired observations; zero raw-gear mismatches.
- Mean absolute differences: speed 0.018 km/h (maximum 0.363), throttle 0.0003 (maximum 0.1200), brake 0.0001 (maximum 0.0490), and RPM 2.9 (maximum 102.1).

**Fields still requiring investigation:** clutch remained fixed at 1.000; steering ranged from -238.545 to 250.000 and its units/scale remain unverified; lap time reached a minimum of 2 ms, so its boundary behaviour and field interpretation need further checking. The maximum throttle and brake differences are occasional near-time comparison deviations; reads are not atomic and the aggregate means remain small. Do not treat clutch, steering, or every lap-time sample as validated.

**Assessment:** the 240-second capture resolves the previous short-run limitation and provides credible evidence of repeated full-lap progression. UDP and shared memory remain complementary candidates; no final acquisition architecture is selected. Next, produce a channel-coverage matrix identifying fields available through UDP, shared memory, both, or neither, then design a sustained-capture reliability test and investigate the remaining anomalous fields.


### UDP vs shared-memory channel coverage matrix

Created the field-level inventory at [docs/ac2014-telemetry-channel-matrix.md](ac2014-telemetry-channel-matrix.md). It distinguishes channels validated on the test PC, observed with unresolved interpretation, documented in references only, and not established. It records the current cross-check evidence for speed, throttle, brake, RPM and gear; the successful shared-memory fuel read; UDP full-lap position/timer progression; and the unresolved clutch, steering and lap-time anomalies.

The matrix identifies shared-memory fuel and graphics/static metadata as important complements to the currently validated UDP fields. It also lists documented but untested wheel, tyre, suspension, damage, orientation, session and vehicle-capability channels. These must not be presented as supported product features until tested.

**Assessment:** both interfaces remain candidates and appear complementary. No acquisition architecture is selected. Next work is targeted read-only validation of high-value shared-memory channels, UDP field-semantics checks, session/lap lifecycle testing, and sustained-capture reliability measurement.


### Next diagnostic — additional physics shared-memory channels

Added [tools/probes/Probe-AcPhysicsChannels.ps1](../tools/probes/Probe-AcPhysicsChannels.ps1), a read-only 20-second sampler for selected fields in the documented SPageFilePhysics layout. It reports aggregate ranges for steering angle, velocity, G forces, orientation, four-wheel slip/load/pressure/angular speed/wear/dirt/core temperature/camber/suspension travel, and selected DRS/TC/ABS/damage/pit indicators. It also reports sample count and packet-ID progression. It creates no files, reads no player identity, and never writes to simulator memory.

The field offsets follow the documented original-AC structure layout with pack=4; successful execution and plausible output are still required before treating these channels as validated. Units and semantics are not assumed. This probe is an investigation tool, not product code.

Run while AC2014 is active in Practice:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcPhysicsChannels.ps1"
```

During the 20-second capture, remain stationary briefly, then drive and include steering through corners plus acceleration/braking where safe. Share the console output only. No CSV or telemetry attachment is needed.

After this field-coverage pass, investigate UDP clutch/steering/lap-time semantics and then run a sustained-capture reliability test. Do not select an acquisition architecture until those results are reviewed.


### Additional physics-channel probe — preliminary PASS for reads and observed variation

The developer ran `Probe-AcPhysicsChannels.ps1` during a 20-second AC2014 Practice capture.

- Samples: 297; elapsed: 20,031.1 ms.
- Distinct physics packet IDs: 297; non-increasing transitions: 0.
- Steering angle: -0.166 to 0.184.
- Velocity components, acceleration/G channels, heading, pitch, roll, and centre-of-gravity height returned varying values.
- All four wheels returned varying slip, load, pressure, angular-speed, camber, and suspension-travel values.
- Tyre wear and core-temperature fields returned values; tyre-dirt values remained zero.
- DRS, TC, ABS, tyres-out, pit-limiter, and damage fields were readable but remained constant in this capture (DRS/flags/damage zero; TC and ABS 0.120).

**Assessment:** preliminary PASS for successful repeated reads and plausible variation of a broad set of additional physics fields on this installation. The result materially expands the set of channels observed from shared memory and supports its complementary role alongside UDP.

**Interpretation limits:** aggregate ranges do not prove exact field semantics, units, scaling, validity conditions, or correctness across cars/builds. Do not interpret TC/ABS values of 0.120 as Boolean enabled flags; their meaning must be checked against the structure definition and controlled settings. Constant fields are not behaviourally validated. Tyre wear/temperature behaviour, wheel ordering, steering-angle units, velocity/G axes, and suspension/pressure units remain to be established. This was one 20-second capture on one reported car/track setup.

**Next:** update the channel-coverage inventory with these observations; then design targeted controlled tests for high-value tyre/wheel/suspension channels and the remaining UDP clutch/steering/lap-time anomalies. Follow with session/lap lifecycle and sustained-capture reliability tests. Do not select the final acquisition architecture yet.


### Next diagnostic — velocity magnitude consistency

Added [`tools/probes/Probe-AcVelocityConsistency.ps1`](../tools/probes/Probe-AcVelocityConsistency.ps1), a read-only 30-second sampler. It compares the independently exposed `speedKmh` field with the magnitude of the three shared-memory velocity components, converted from the metres-per-second hypothesis to km/h (`sqrt(vx² + vy² + vz²) × 3.6`). It reports aggregate differences and creates no files.

Run while AC2014 is active in Practice:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcVelocityConsistency.ps1"
```

Remain stationary briefly, accelerate to a steady speed, then slow/brake safely during the capture. Share the console output only.

**Purpose:** test the unit/conversion hypothesis and internal consistency of two independently exposed speed representations. A close match supports the hypothesis on this capture; it does not establish coordinate axes, sign conventions, or cross-car/build validity. The shared-memory snapshot is not guaranteed atomic. This test precedes wheel angular-speed/radius analysis because it provides a simpler independent check with fewer assumptions.



### Velocity-vector consistency test — preliminary PASS

The developer ran the read-only `Probe-AcVelocityConsistency.ps1` for 30 seconds during AC2014 Practice.

- Samples compared: 479; elapsed: 30,037.4 ms; non-finite samples skipped: 0.
- Shared-memory `speedKmh`: 0.001–173.490 km/h; mean 78.867 km/h.
- Velocity-vector magnitude converted using ×3.6: 0.000–173.490 km/h; mean 78.866 km/h.
- Absolute difference: 0.0010 km/h mean; 0.0956 km/h maximum.
- Samples at or above 5 km/h: 369.

**Assessment:** strong preliminary PASS for the hypothesis that velocityX/Y/Z are expressed in metres per second and that their Euclidean magnitude converts to the independently exposed `speedKmh` field using ×3.6. The close agreement across stationary and moving samples provides a useful internal consistency check for the shared-memory field interpretation on this capture.

**Limits:** the reads are snapshots, not an atomic simulator transaction. This does not establish coordinate-axis orientation, sign conventions, individual component semantics, or compatibility across cars and game builds. It validates the magnitude/unit relationship on the tested installation only.

**Next:** investigate wheel angular speed against vehicle speed and effective tyre radius. Treat the result as an empirical consistency check, accounting for tyre slip, wheel spin/lock, loaded radius, and the fact that shared-memory samples are not atomic. Do not infer a universal tyre radius from a single transient sample.



### Next diagnostic — wheel angular speed and effective radius

Added [`tools/probes/Probe-AcWheelRadiusConsistency.ps1`](../tools/probes/Probe-AcWheelRadiusConsistency.ps1). This read-only 30-second probe compares the confirmed velocity-vector magnitude with each of the four `wheelAngularSpeed` values. Under the radians-per-second hypothesis, it calculates an implied effective rolling radius as vehicle speed (m/s) divided by absolute wheel angular speed (rad/s), and reports per-wheel sample counts, medians, and ranges.

Run during AC2014 Practice:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcWheelRadiusConsistency.ps1"
```

For most useful results, drive steadily on a straight at moderate speed for most of the capture. Avoid wheelspin, braking and sharp cornering where safe. No setup or assist changes are needed. Share the console summary only.

This is a hypothesis test, not a direct measurement of tyre radius. Slip, wheelspin/lock, cornering, loaded radius, wheel-index ordering, and non-atomic snapshots can affect the result. The probe does not assign wheel indices to physical corners.



### Wheel angular-speed / effective-radius test — preliminary PASS

The developer ran the read-only `Probe-AcWheelRadiusConsistency.ps1` for 30 seconds. The driving included two turns on an oval and a light wall contact; therefore this was not a perfectly straight-line, constant-condition test.

- Samples above the 5.0 m/s vehicle-speed threshold: 478; below threshold: 0; non-finite values skipped: 0.
- Implied radius medians, assuming angular speed is rad/s:
  - Wheel index 1: 0.3355 m (range 0.3219–0.3367 m; 478 samples).
  - Wheel index 2: 0.3346 m (range 0.3317–0.3356 m; 478 samples).
  - Wheel index 3: 0.3472 m (range 0.3443–0.3508 m; 478 samples).
  - Wheel index 4: 0.3472 m (range 0.3453–0.3507 m; 478 samples).

**Assessment:** preliminary PASS for the radians-per-second interpretation. All four implied-radius series are tightly grouped within this capture, and the estimates are physically plausible as effective rolling radii. The two lower and two higher estimates form separate pairs; do not infer front/rear or left/right ordering from this result because wheel-index ordering has not been independently established.

The oval turns can affect the relationship between chassis speed and individual wheel speed because wheels follow different path lengths. The wall contact may have introduced a transient. Slip, wheelspin/lock, loaded radius, tyre condition and non-atomic snapshots also affect the estimate. These are effective-radius estimates under a kinematic hypothesis, not calibrated tyre dimensions.

**Next:** retain wheel angular speed as an observed channel with a supported rad/s interpretation on this test capture; keep physical wheel ordering and calibrated effective radius unresolved. Continue M1 with controlled validation of tyre pressure, temperature and wear semantics, then UDP clutch/steering/lap-time anomalies and session/lap lifecycle. Do not select the acquisition architecture yet.



### Next diagnostic — tyre pressure, core temperature and wear behaviour

Added [`tools/probes/Probe-AcTyreChannelBehaviour.ps1`](../tools/probes/Probe-AcTyreChannelBehaviour.ps1). This read-only 120-second probe samples the four values in each of the shared-memory wheel-pressure, tyre-wear and tyre-core-temperature arrays. For each wheel/channel it reports first, last, minimum, maximum, mean, net change and the number of distinct values at 0.001 resolution. It also reports packet-ID progression and skipped non-finite values. It creates no files and does not modify simulator memory.

Run during AC2014 Practice:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcTyreChannelBehaviour.ps1"
```

Suggested sequence: begin stationary in the pits briefly, drive normally for most of the capture, and return to the pits near the end if practical. Do not deliberately overheat, lock, spin or damage the tyres. Share the console summary only.

The probe deliberately makes no assumptions about pressure units, temperature units, wear scale/direction, or physical wheel ordering. A short capture may show pressure and temperature response but may be too short to resolve wear progression. This is a channel-behaviour test, not a setup recommendation or full semantic validation.


**PowerShell 5.1 compatibility correction:** The first published script contained Unicode dash characters in output labels. The probe has been revised to use ASCII-only text so Windows PowerShell 5.1 can parse the downloaded UTF-8-without-BOM script reliably. Use the latest version from the repository before running the test.


### Tyre-channel behaviour capture — 120-second Practice test

The developer ran `Probe-AcTyreChannelBehaviour.ps1` successfully. The read-only capture lasted 120,067.3 ms and collected 1,092 samples, all with distinct increasing physics packet IDs; there were zero non-increasing transitions and zero non-finite channel values.

Observed per-wheel raw values:

| Channel | Wheel 1 | Wheel 2 | Wheel 3 | Wheel 4 |
|---|---:|---:|---:|---:|
| Pressure first -> last | 32.145 -> 35.195 | 32.112 -> 38.156 | 33.713 -> 36.914 | 33.678 -> 37.914 |
| Pressure min..max | 32.145..35.195 | 32.112..38.156 | 33.713..37.004 | 33.678..37.914 |
| Core temperature first -> last | 15.308 -> 53.441 | 14.897 -> 90.456 | 34.917 -> 74.930 | 34.470 -> 87.422 |
| Core temperature min..max | 15.308..53.441 | 14.897..90.456 | 34.917..76.045 | 34.470..87.422 |
| Wear first -> last | 100.000 -> 99.719 | 100.000 -> 98.743 | 99.926 -> 99.358 | 99.895 -> 99.206 |
| Wear min..max | 99.719..100.000 | 98.743..100.000 | 99.358..99.926 | 99.206..99.895 |

**Preliminary interpretation:**
- All four pressure channels changed continuously and increased over the capture. The values are plausible pressure-like telemetry, but the unit and calibration remain unverified. Do not present them as PSI, bar or kPa yet.
- All four core-temperature channels changed substantially and showed per-wheel differences. This is strong evidence that the channel is live and responsive. Temperature units, thermal model, and relationship to surface/inner temperature remain unverified.
- All four wear channels decreased from values near 100. This is consistent with a remaining-condition/remaining-wear percentage convention, but one short capture does not prove the scale or direction. Wheel 2 had the largest observed decrease (1.257 raw units); do not compare wear rates across wheels without accounting for load, cornering, wheel assignment and vehicle/setup.
- The capture began with non-identical pressure, temperature and wear values, so it was not a clean cold-tyre baseline. No controlled stationary-vs-driving phase markers were recorded.

**M1 status:** PASS for repeatable read access and observed dynamic response of pressure, core-temperature and wear arrays on this AC2014 build/car/capture. Semantic validation remains OPEN: units, scales, physical wheel ordering, initialization/reset behaviour, car-to-car differences and cross-build compatibility are not established. These values must not yet drive setup recommendations.

The field names and four-element array ordering are consistent with the original-AC `SPageFilePhysics` layout documented by the Assetto Corsa Japan shared-memory reference and the CSP ecosystem's original-AC structure definition. Those references establish the field layout, not the physical units or calibration of this specific car/capture. Sources: https://labs.assettocorsa.jp/documents/reference/shared_memory and https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py

**Next validation:** establish wheel index mapping and confirm wear scale/direction using a controlled repeat capture with a fresh tyre set and a longer, uninterrupted stint. Record the car model, compound, track, session, and whether tyres were cold/warm at capture start. Keep the output to console summaries; do not upload telemetry files.


### Fresh-tyre baseline and five-minute stint — wear validation

The developer ran the read-only tyre probe for 300 seconds. Capture duration was 300,025.8 ms; 2,731 samples were collected, all with distinct increasing physics packet IDs. There were zero non-increasing transitions and zero non-finite values.

All four channels began from effectively identical fresh/cold values:
- Pressure: 31.882 on all four wheels.
- Core temperature: 12.020-12.022 across all four wheels.
- Wear: 100.000 on all four wheels.

After the five-minute capture:

| Channel | Wheel 1 | Wheel 2 | Wheel 3 | Wheel 4 |
|---|---:|---:|---:|---:|
| Pressure final | 35.883 | 40.126 | 37.811 | 39.719 |
| Pressure max | 36.029 | 40.228 | 37.910 | 39.879 |
| Core temperature final | 62.042 | 115.078 | 86.132 | 109.987 |
| Core temperature max | 63.858 | 116.352 | 87.378 | 111.981 |
| Wear final | 98.646 | 97.679 | 98.916 | 98.692 |
| Wear net change | -1.354 | -2.321 | -1.084 | -1.308 |

**Wear interpretation strengthened:** all four wheels started exactly at 100.000 and all declined during the stint, ending between 97.679 and 98.916. This is strong evidence that the field represents a remaining-tyre-condition value with 100 as a fresh baseline and decreasing values as wear accumulates. The raw range and direction are now provisionally classified as a remaining-condition percentage-like scale. The exact physical meaning, normalization, nonlinearity, reset/repair behaviour and cross-car/compound compatibility remain unverified. Do not convert these values to actual tread depth or predict tyre life from this short capture.

Pressure and core-temperature channels also begin at essentially identical cold values and diverge substantially under driving, supporting per-wheel dynamic behaviour. Their units remain unverified; do not label them PSI/bar or Celsius without an independent controlled unit check. The high core-temperature readings are raw simulator values, not yet validated against a physical temperature scale.

The five-minute result supports a fresh baseline and monotonic wear direction for this specific session/capture, but does not establish a stable wear rate: per-wheel load, cornering, tyre compound, driving, track and temperature differ. No linear extrapolation is justified.

**M1 result:** PASS for fresh baseline observation and decreasing wear response on this tested AC2014 car/session. Semantic classification: wear is provisionally a 0-100-style remaining-condition indicator, with 100 representing fresh; exact scale and universal applicability remain OPEN.

**Next:** investigate physical wheel index mapping and repeat the wear check on a second car/compound when available. Before that, preserve this capture as a baseline reference in the channel matrix; no further five-minute repeat on the same car is needed.


### Wheel-array ordering — reference evidence and oval cross-check

The original-AC telemetry reader `nobonobo/ac-telemetry` explicitly names the four wheel arrays in the order `FL, FR, RL, RR`; the original-AC CSP helper independently confirms the corresponding four-element fields and offsets. This supports the working mapping:

| Array index | Physical corner |
|---:|---|
| 1 | Front left (FL) |
| 2 | Front right (FR) |
| 3 | Rear left (RL) |
| 4 | Rear right (RR) |

Sources: https://github.com/nobonobo/ac-telemetry and https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py

Treat this as a high-confidence documented layout mapping, not yet a physical validation on the developer's exact car/build. Use the Indianapolis oval as a practical cross-check: its sustained left-hand turns should generally produce a repeatable inside/outside load difference, with the right-side tyres acting as the outside pair in left turns. Banking, speed, aero balance, setup and vehicle dynamics affect the magnitude and can complicate interpretation. This cross-check can support left/right grouping; it cannot independently establish front-versus-rear order.

**Cross-check procedure:** run `tools/probes/Probe-AcPhysicsChannels.ps1 -CaptureSeconds 60` during steady laps on the Indianapolis oval. Keep a consistent direction and pace, avoid traffic and abrupt inputs, and share the console output. Review wheel-load and suspension-travel patterns alongside lateral acceleration and steering. No setup changes are required. The probe is read-only and writes no files.

Do not infer physical corner labels from tyre temperature or wear alone. Until this cross-check is reviewed, keep the index-to-corner mapping documented as reference-derived and provisional for this exact installation.


### Indianapolis oval wheel-array cross-check — supportive, capture qualified

The developer completed a 60-second read-only capture on the Indianapolis oval. They reported a small wall tap and occasional lifting, so this is not a clean steady-state validation run.

- 894 samples; 894 distinct physics packet IDs; zero non-increasing transitions.
- Mean wheel loads (raw units): FL 2,541; FR 4,184; RL 4,697; RR 5,763.
- Combined right-side mean load was approximately 37% higher than the left-side mean, consistent with the right-side tyres being the outside pair during left-hand oval turns.
- Mean suspension travel was also slightly higher on the right: FR 0.052 vs FL 0.049; RR 0.063 vs RL 0.059.
- The capture included zero wheel-load minima, high rear wheel-slip maxima (about 9.1), and an AccGX maximum of 17.145. Lifting, transient wheel unloading and the reported wall tap can influence aggregate ranges and means.

**Assessment:** supportive directional evidence for the documented left/right grouping (indices 1/3 left, 2/4 right) on this capture. It does not independently prove physical corner assignment, and the mixed driving conditions prevent treating the mean loads as a calibrated corner-load comparison. The FL/FR/RL/RR array mapping remains high-confidence reference-derived; exact-car physical validation is not fully closed.

**Next:** no need to repeat the same test immediately. Continue with a clean, uninterrupted, steady left-turn capture only if later work requires stronger physical confirmation. Keep raw channels and uncertainty/provenance; do not use this aggregate capture to derive setup recommendations.


### Combined acquisition cross-check — second car and track

A 120-second read-only combined capture was completed with RSS Formula RSS Supreme at Autodrom Most (rss_formula_rss_supreme, rt_autodrom_most), providing a cross-car/cross-track check after the VRC Formula NA 2018 / Indianapolis captures.

- 910 shared-memory samples; 910 distinct physics packet IDs; zero non-increasing transitions.
- 15,107 valid UDP RTCarInfo packets; zero malformed or other packets.
- Graphics transitions observed across sector and lap states, including a transition to lap 1; normalized-position wrap and lap-time reset heuristics each counted once.
- UDP speed, throttle, brake, clutch, steering, RPM and gear channels varied during the session. UDP inter-arrival mean was 7.94 ms.
- 910 paired observations: mean absolute speed difference 0.362 km/h (maximum 2.443); throttle difference 0.005 mean; brake difference 0.002 mean; 13 gear mismatches.
- RPM comparison remains invalid/unresolved: mean absolute difference 7,007.501 RPM, with a minimum of 689.834 and maximum of 9,470.708. The mismatch is reproduced on a second car and track, so it is not isolated to the earlier VRC/Indianapolis combination. The current comparison reads shared-memory RPM as an Int32 at offset 20 and UDP RPM as a float at offset 68; the field interpretation, buffer/sample alignment and comparison implementation must be independently diagnosed before this channel is accepted.
- All four pressure and core-temperature channels changed substantially. Their units remain unverified.
- Wear values began at 99.500 on all wheels and ended at 99.735, 99.684, 99.820 and 99.791 respectively (small net increases). This contradicts treating a decreasing value as a universal cross-car wear convention. The earlier fresh-tyre capture supports a decreasing remaining-condition interpretation for that particular car/session, but cross-car/compound semantics are now explicitly OPEN. Do not treat the field as a calibrated wear percentage or use it for tyre-life estimates.

**Assessment:** PASS for repeatable shared-memory sampling and UDP acquisition on this second car/track; strong dynamic response for pressure and core-temperature channels; preliminary cross-source agreement for speed, throttle and brake; RPM comparison and cross-car wear semantics remain unresolved. The 13 gear mismatches and non-atomic sampling require care; no assumption is made that every mismatch is a parser defect.

**Next diagnostic:** extend the combined probe to report the shared-memory RPM raw Int32 value and its float reinterpretation alongside UDP RPM for each paired observation, including summary statistics. Also record paired sample timing or explicitly characterize the time skew. Do not ask for another driving capture until this diagnostic revision is ready.


### RPM interpretation diagnostic — RSS Formula RSS Supreme / Autodrom Most

A 60-second capture using the instrumented combined probe produced 450 distinct increasing shared-memory physics packet IDs and 7,398 valid UDP RTCarInfo packets, with no malformed packets.

- Shared-memory RPM interpreted as Int32 at offset 20: mean 7,085.618 RPM; range 1,415–9,474.
- The same four bytes reinterpreted as a float: exactly 0.000 throughout this capture. This is consistent with the Int32 interpretation and not a usable float representation.
- UDP RPM: mean 7,044.348 RPM; range 1,331.659–9,495.458.
- Absolute difference using shared-memory Int32: mean 51.528 RPM; minimum 0; maximum 1,100.343 RPM.
- Absolute difference using float reinterpretation: mean 7,087.485 RPM.

**Assessment:** The prior large combined-probe RPM discrepancy was caused by the comparison/pairing implementation, not evidence that the shared-memory RPM field should be read as a float. The current capture supports the documented Int32 read at offset 20 and shows close mean agreement with UDP RPM, with occasional larger instantaneous differences. However, the capture paired a UDP packet processed after the initial shared-memory snapshot; the reported 12.168–125.818 ms value measured host receive-processing time after that snapshot, not true network arrival time. It cannot be used as a valid sample-age or synchronization measurement.

The combined probe has therefore been revised again (commit adc0dbe) to drain queued UDP packets first, then refresh shared memory for comparison. Its new timing statistic is explicitly labelled as the interval from UDP receive processing to the subsequent shared-memory snapshot; this is a host-side ordering measure, not a network arrival timestamp. A short confirmation capture is still required to validate the revised pairing path. No long session or new car/track is needed.


### Corrected RPM pairing confirmation — RSS Formula RSS Supreme / Autodrom Most

A further 60-second read-only capture was completed with the revised UDP-first/shared-memory-refresh comparison sequence. It returned 462 shared-memory samples, all with distinct increasing physics packet IDs, and 7,436 valid UDP RTCarInfo packets; no malformed packets were observed.

- Shared-memory RPM as Int32: mean 7,272.078 RPM (range 2,800–9,530).
- UDP RPM: mean 7,254.026 RPM (range 2,800–9,588.554).
- Mean absolute RPM difference: 55.462 RPM; maximum 872.432 RPM.
- Reinterpreting the same shared-memory bytes as float again produced 0.000 throughout, confirming that this is not the correct representation.
- Mean absolute differences for speed, throttle and brake were 0.319 km/h, 0.004 and 0.002 respectively.
- Gear mismatches: 5 of 462 pairs. These and occasional instantaneous RPM/speed outliers are consistent with asynchronous sampling and transitions; the streams are not atomic.
- UDP packet inter-arrival averaged 8.05 ms. The combined probe produced 462 shared-memory samples in 60 seconds (about 7.7 samples/s), below its nominal 100 ms target; observed scheduling/processing cadence must be considered when designing acquisition.
- The reported host-side UDP/shared-memory timing statistic ranged from 10.602 to 66.602 ms (mean 18.273 ms). It is a local processing/order measure, not a simulator timestamp or a definitive packet-age measurement.
- All four pressure, core-temperature and wear channels varied during the capture. Raw units and wear semantics remain unresolved; the wear values again increased slightly from 99.500, reinforcing that no universal direction/scale should be assumed.

**Assessment:** PASS for the shared-memory RPM Int32 interpretation and preliminary cross-source RPM agreement on this car/build/session. The previous multi-thousand-RPM discrepancy is no longer reproduced with the corrected comparison path. Treat 55 RPM mean absolute difference as the observed result for this capture, not a universal accuracy guarantee. Transient maximum differences, 5 gear mismatches and non-atomic sampling remain documented limitations. The RPM representation question can be closed for the tested AC2014 build; broader car/build compatibility remains part of capability validation. Do not request another capture solely to repeat this comparison.


## M1 closure register — evidence gaps and closure rules

This register supersedes earlier provisional “next test” notes where later captures have resolved the same question. Historical entries are retained as an audit trail; current status is governed by this register and the latest channel matrix.

### Closed for the tested AC2014 installation

- **Shared-memory availability:** all three named mappings open read-only.
- **Shared-memory progression:** physics and graphics packet IDs advanced during repeated captures; no non-increasing IDs were observed in the reported probes.
- **UDP availability and packet framing:** local handshake succeeds; continuous 328-byte RTCarInfo packets are received and parsed without malformed packets in the latest captures.
- **Core overlapping channels:** speed, throttle, brake, gear and RPM have been compared across UDP and shared memory. Speed, throttle and brake show close agreement. Gear is mostly consistent, with occasional mismatches under asynchronous sampling. RPM is an Int32 at shared-memory offset 20; the corrected pairing capture yielded 55.462 RPM mean absolute difference and 872.432 RPM maximum. This closes the representation question for the tested build, not a universal accuracy guarantee.
- **Tyre channel dynamic response:** four per-wheel pressure and core-temperature fields change during driving. Their units/scales remain unknown.

### Open evidence gaps — do not silently infer values

1. **Acquisition cadence and freshness:** the combined probe achieved 462 samples in 60 seconds (~7.7 Hz) despite a nominal 100 ms target. Diagnose why the sampler misses its target, distinguish simulator update cadence from probe scheduling, and measure queue backlog, packet drops/reordering, and capture overhead. UDP receive inter-arrival (~8 ms) is not itself proof of physics update rate. Host-side processing timestamps are not simulator timestamps.
2. **Session and event lifecycle:** validate raw graphics status/session/lap/sector transitions across stationary pits, driving, pause, session change, finish, return-to-pits and simulator shutdown. Existing wrap/reset counts are heuristics, not event truth. Define state transitions only where supported by evidence.
3. **Steering:** UDP and shared-memory steering values differ in scale. Establish units, sign, range, normalization, and relation to driver steering input before deriving steering angles or comparing traces.
4. **Coordinate and dynamics conventions:** validate velocity vector units and axes, heading/pitch/roll conventions, acceleration/G axes and signs, and whether values are vehicle- or world-relative. The velocity magnitude ×3.6 consistency is strong for the tested capture; axes and sign conventions remain open.
5. **Wheel channels:** reference-derived index order is FL/FR/RL/RR, but physical cross-check remains supportive rather than conclusive. Validate wheel slip, angular speed, load, camber and suspension-travel units/semantics and zero/invalid conditions. Effective-radius estimates are not calibrated tyre dimensions.
6. **Tyre state:** pressure and core-temperature units/scales, temperature location/meaning, wear direction/scale/reset behaviour and cross-car/compound compatibility remain open. Conflicting wear direction across captures prohibits a universal remaining-life interpretation. Do not calculate tyre life or setup recommendations from raw wear yet.
7. **Fuel and vehicle state:** establish fuel units/precision, gear encoding and validity, pit limiter semantics, ABS/TC fields and other flags. Do not treat numeric fields as Boolean without confirming encoding.
8. **UDP reliability and lifecycle:** quantify packet loss/reordering, malformed packet handling, timeout/reconnect, simulator restart, port conflicts and subscription cleanup during longer and interrupted sessions.
9. **Windows and optional components:** verify the chosen acquisition path on Windows 10 and Windows 11; prove baseline operation without Content Manager/CSP and separately document optional CSP capabilities.
10. **Vehicle/setup data and offline telemetry:** complete representative lawful file-format inventory and sample-based parser feasibility. Unknown, encrypted, missing or mod-specific data must be represented as unsupported/unknown, not guessed.
11. **Architecture and performance:** benchmark candidate local bridge languages/runtimes and shared-core boundaries; define local IPC security, bounded queues, backpressure, storage integrity, recovery, CPU/memory/disk/frame-time impact and packaging.

### Closure method

- First fix the probes so they measure what they claim: monotonic timestamps, explicit sample/dequeue order, bounded non-blocking reads, counters for missed target intervals/queue backlog/errors, and no ambiguous “arrival” labels.
- Then run a compact, controlled test matrix that targets multiple independent questions per session. Each capture records AC build, OS build, car, track, session, compound, setup state and test actions. Do not ask for repeat captures when the existing evidence already answers the question.
- Use reference evidence to guide hypotheses, not as a substitute for tests. Cross-check at least two representative cars for channel capability, and distinguish baseline AC from optional CSP data.
- For every channel, record source offset/type, units, scale, coordinate/sign convention, validity conditions, observed range, sample behaviour, confidence, car/build coverage and known confounders. Unknown stays unknown.
- Define measurable acceptance criteria from the baseline before architecture approval. Capture integrity takes priority over live UI refresh; slow analysis rather than silently dropping samples.
- No production parser or engineering calculation may consume an unvalidated channel as if it were calibrated. Preserve raw values, source, timestamp basis and quality flags in the canonical model.

M1 is not ready for approval until all required first-release data paths have either passed these checks or been explicitly scoped out with a documented fallback, and the architecture decision record, data model, verification plan, legal/licensing review and implementation backlog are complete.


### Combined probe scheduler correction — validated

The combined probe previously used `Start-Sleep -Milliseconds $SampleIntervalMilliseconds` after completing all sampling, UDP draining, parsing and statistics work. Therefore the configured interval was an additional delay, not a fixed start-to-start sampling period. This made the observed ~7.7 Hz cadence unsurprising and meant the 100 ms setting was not implemented as a 10 Hz target.

The probe has now been changed to a monotonic-clock, fixed-rate scheduler. It schedules each sample against an absolute Stopwatch deadline, sleeps only for the remaining time, and skips missed deadlines rather than issuing catch-up bursts. It now reports actual start-to-start sample intervals, per-iteration processing duration, missed schedule slots and the maximum UDP packet batch drained per cycle. UDP packet accounting remains per packet; shared-memory sampling is independently scheduled.

Commit: `39b201734f4128b0cf46fb93dd1e727453f38c07`.

**Validation result:** PASS. The 60-second run on RSS Formula RSS Supreme / Autodrom Most produced 600 samples, mean interval 100.01 ms, zero missed slots, mean processing time 19.47 ms and maximum UDP drain batch 19. Full results are recorded below and in the telemetry matrix. Do not interpret 10 Hz as simulator physics update rate; it is the probe's requested polling cadence. No further cadence or RPM capture is needed.


### Fixed-rate scheduler validation — PASS

A 60-second run of the corrected combined probe on RSS Formula RSS Supreme / Autodrom Most completed with exactly 600 shared-memory samples and 600 distinct increasing physics packet IDs. The requested start-to-start interval was 100 ms; observed interval was 90.63–111.36 ms, mean 100.01 ms. No scheduler deadline slots were missed. Probe iteration processing time was 9.83–78.74 ms, mean 19.47 ms. The UDP drain batch peaked at 19 packets. The capture parsed 7,645 valid RTCarInfo packets, with zero malformed or other packets. UDP inter-arrival averaged 7.83 ms.

The shared-memory/UDP pairing remained close in time: host receive-processing to subsequent shared snapshot averaged 1.030 ms (0.542–3.854 ms). This is a local processing interval, not a simulator timestamp or proof of packet age. Cross-source mean absolute differences were 0.114 km/h speed, 0.002 throttle, 0.001 brake and 25.837 RPM; three gear mismatches occurred over 600 pairs. These values are capture-specific, not universal accuracy bounds.

**Assessment:** PASS for the probe's 10 Hz fixed-rate polling scheduler on this test machine and session. The earlier ~7.7 Hz result was caused by the old post-processing sleep implementation, not evidence that shared memory could only be sampled at that rate. The corrected probe achieved the requested mean cadence without missed deadline slots in this run. Iteration duration remained below the 100 ms period (maximum 78.74 ms), though a single run does not establish worst-case behaviour on every PC or under all loads. UDP arrives much more frequently (~7.83 ms mean), so the 10 Hz shared-memory poll is an intentional sampling choice, not the simulator's internal update rate. Retain the processing-time, jitter, missed-slot and drain-batch counters in future diagnostic versions.

No additional capture is required solely to validate the scheduler. Next work should consolidate remaining semantic/lifecycle questions into a controlled multi-purpose validation plan and complete the non-capture architecture/format investigations.


## Next focused validation — steering and vehicle-dynamics conventions

The fixed-rate acquisition probe is now validated. The next highest-value channel work is steering and vehicle-dynamics interpretation, because these channels underpin cornering, braking and driver-technique analysis.

An independent community AC1 1.16.x reader provides a more complete candidate layout and working hypotheses for the later physics fields, including `localAngularVel`, `localVelocity`, steering normalization and AC coordinate axes:
- https://github.com/raduedu/Project-MV/blob/main/mv/ac/bridge/shm_layout.py
- https://github.com/raduedu/Project-MV/blob/main/mv/ac/bridge/telemetry.py

This is reference evidence, not Kunos authority and not ApexFoundry validation. In particular, steering sign, heading convention and pitch/roll signs are explicitly not assumed.

Added [`tools/probes/Probe-AcDynamicsConvention.ps1`](https://github.com/P1K5UP/ApexFoundry/blob/main/tools/probes/Probe-AcDynamicsConvention.ps1) and [the validation protocol](https://github.com/P1K5UP/ApexFoundry/blob/main/docs/ac2014-steering-dynamics-validation.md). It uses read-only shared memory and a monotonic 50 Hz target to test:
- steering input against local yaw angular velocity;
- heading rate against local yaw angular velocity;
- lateral and longitudinal acceleration against body-frame velocity derivatives, including the `omega x velocity` rotating-frame correction.

One 60-second capture on the already-tested RSS Formula RSS Supreme / Autodrom Most setup should answer several related questions. If a check is weak or inconsistent, the affected fields remain raw-only. This probe does not depend on UDP, Content Manager or CSP and creates no files.


## Consolidated on-track validation — single unified probe

To avoid repeated isolated simulator sessions, the remaining practical live checks are consolidated into [`tools/probes/Probe-AcUnifiedValidation.ps1`](../tools/probes/Probe-AcUnifiedValidation.ps1), with the procedure in [`docs/ac2014-unified-validation-protocol.md`](ac2014-unified-validation-protocol.md).

The unified probe runs at a 50 Hz target and combines steering/yaw and heading/yaw relationships, velocity-derived acceleration checks, raw dynamics channels, four-wheel tyre and suspension channels, fuel/gear/TC/ABS/pit indicators, graphics session/lap/sector state, UDP stream timing/gaps and overlapping UDP/shared-memory comparisons. It remains read-only and writes no telemetry payloads. Units, axes, signs, wear meaning and event semantics are not automatically accepted from correlations.

**Run plan:** one 180-second capture on the existing RSS Formula RSS Supreme / Autodrom Most Practice setup, with a short stationary pit period at the start/end and normal driving with several left/right turns. A second 60-second run is conditional only if the first reveals a concrete simulator restart/reinitialization concern. If the first run is clean, no second run is required. After this, stop on-track testing; remaining M1 work is desk research, file-format feasibility, compatibility, architecture, performance/security design and documentation.

This unified test supersedes the need to run the standalone dynamics, tyre-channel and combined telemetry probes again. Their prior evidence remains in the historical investigation.


## Unified on-track validation — Run 1 results (180 seconds)

The consolidated read-only probe was run on 'rss_formula_rss_supreme' at 'rt_autodrom_most'. The driver reported one crash and some gravel contact. This is retained as a real-world imperfect capture, not treated as a clean controlled dynamics lap.

**Acquisition and event evidence**
- 180.0 s capture; 6,486 shared-memory samples and 6,486 distinct increasing physics packet IDs; no non-increasing transitions.
- Requested 20 ms (50 Hz) polling was **not sustained**: mean interval 27.75 ms, range 6.88–113.99 ms, 2,514 missed schedule slots, mean iteration processing time 11.61 ms. This run does not pass the 50 Hz probe scheduling target. The previously validated 10 Hz scheduler result remains valid. Do not infer the AC physics update rate from either probe.
- 22,129 valid UDP RTCarInfo packets; zero other or malformed packets; no observed receive gap above 250 ms; maximum host receive interval 76.70 ms. This is evidence of a continuous stream during this capture, not proof of no packet loss.
- Graphics observations advanced through laps 1–3 and sectors 0–2. Two normalized-position wraps and two lap-time resets were observed. These remain heuristic event indicators.
- 6,150 asynchronous UDP/shared-memory comparisons: mean absolute speed difference 0.107 km/h, throttle 0.002, brake 0.001, RPM 17.276; 25 gear mismatches. Gear mismatches can occur around asynchronous shifts; no evidence here of a persistent mapping error.

**Dynamics relationships**
- Steering input vs local yaw rate: Pearson r = -0.661 (n=4,604). Useful but not a calibration of steering angle, steering ratio or road-wheel angle.
- Heading rate vs local yaw rate: r = -0.984 (n=6,441), slope -0.968, intercept -0.003. Strong evidence of a consistent inverse-sign relationship for this car/capture.
- Velocity-derived lateral acceleration vs accG X: r = 0.977 (n=6,441), slope 0.959, intercept -0.145. Strong relationship under the candidate local-frame calculation.
- Velocity-derived longitudinal acceleration vs accG Z: r = 0.632 (n=6,441). Not sufficiently strong for calibrated use; retain raw-only pending future model validation, not another on-track request.

**Tyre, wheel and vehicle-state observations**
- 'TyresOut' reached 4 (mean 0.181), consistent with the reported gravel excursion, but the aggregate output cannot locate the event in time.
- Wheel-slip W2 maximum was 1,085,077, an implausible extreme outlier. Treat as invalid/saturated/near-singular telemetry until a robust validity filter is designed; never use raw extrema blindly.
- Other channels showed broad dynamic ranges, including acceleration, load, suspension travel and wheel angular speed. The reported crash may contribute to extreme transients, but the probe does not identify a collision event or isolate its samples.
- Fuel decreased from 28.291 to 24.599. Raw gear covered 1–7. TC and ABS raw values were stable at 0.060 and 0.080. These remain observed raw values, not universal units/semantics.

**Assessment and stop decision**
The run provides strong practical evidence for heading-rate/yaw-rate and lateral-acceleration relationships, plus continuous shared-memory/UDP operation during the capture. The crash/gravel event does not invalidate the entire run. The longitudinal acceleration check and steering calibration remain limited; extreme wheel-slip samples require robust rejection. The 50 Hz probe target was missed substantially, so performance must be improved in architecture (separate acquisition/UDP draining, bounded queues, lower-overhead sampling) rather than asking the driver to repeat the run.

This completes the planned on-track validation for M1. **No second on-track run is requested.** Startup/reinitialization and in-process UDP recovery can be designed and verified through focused software tests later; they are not grounds for another driving session at this stage.


## Next M1 work package — vehicle/setup and offline telemetry formats

With the unified on-track validation complete, the next task is desk-based format inventory under [Issue #5](https://github.com/P1K5UP/ApexFoundry/issues/5). Establish which AC2014 vehicle/setup and offline telemetry data can be read reliably and lawfully, including capability variation, packed/binary boundaries, provenance and validation requirements. This work informs the first-release support matrix and architecture decision record. No further driving capture is required.


## Current investigation checkpoint — vehicle and offline telemetry formats

The desk-research assessment is recorded in [docs/ac2014-vehicle-and-telemetry-format-feasibility.md](ac2014-vehicle-and-telemetry-format-feasibility.md).

Current recommendation is to begin with read-only parsing of unpacked car data directories and a capability-aware model; treat packed `data.acd` decoding as optional and unresolved pending legal/licensing review. The examined third-party `acd.py` project is GPL-2.0, so it is not approved as a dependency or code source under the project's current licensing model. Car `data/setup.ini` definitions and user-saved setup files are distinct schemas and must be parsed separately.

Generic CSV is the first offline-import candidate. MoTeC `.ld` is a valuable next candidate, but neither format is approved as supported until representative files from actual AC logger workflows have been inspected and validated. The original game is reported not to provide a native general-purpose telemetry export; logger availability and channels depend on third-party tooling. Avoid making any logger a mandatory dependency.

The live acquisition direction remains complementary shared memory plus UDP. The 180-second unified probe did not sustain 50 Hz polling, so its collection loop is not a production design. The 10 Hz fixed-rate sampler did pass on the test machine; final capture cadence and performance targets must be established through an efficient, decoupled acquisition design and measured acceptance tests. Do not interpret this probe limitation as a need for more driving tests.

The historical UDP handshake response includes a driver-name field. The initial ApexFoundry workflow does not require driver identity; acquisition should minimise or omit identity fields by default.

**Next M1 tasks:** define the vehicle-data capability subset; create the architecture decision record; define canonical data models and provenance; specify Windows 10/11 verification, capture reliability, failure recovery and security; then produce the traceable implementation backlog. No product implementation or additional on-track capture is authorised before M1 approval.


## Architecture and data-model drafting checkpoint

Two M1 draft documents have been added:
- [Draft system architecture proposal](m1-architecture-proposal.md)
- [Canonical data model specification](m1-data-model-specification.md)

The architecture draft defines independent shared-memory and UDP adapters, a capture coordinator/raw recorder, normalization and quality layer, shared engineering core, local storage, desktop race-engineer UI and browser analysis UI. It sets the requirement that capture must not be blocked by analysis or rendering, and that browser live access must pass through a secured local companion. A static hosted page alone cannot access the simulator's Windows interfaces.

The data-model draft defines immutable raw samples, source provenance, explicit timebases/units, vehicle capability states, setup-definition versus saved-setup entities, session/lap/sector relationships, quality flags and distinct measured/inferred/recommended result categories.

No programming language, desktop framework, IPC protocol, database, raw file format or production sample cadence is selected yet. These remain formal ADR decisions after comparative evaluation. No product implementation has started.


## Technology comparison checkpoint

Added [M1 technology options and benchmark plan](m1-technology-options-and-benchmark-plan.md).

The leading candidate is a UI-independent JavaScript engineering core shared by browser and desktop WebView, with a separate native local companion for simulator access and durable recording. C# is the first Windows-companion benchmark candidate; C++ is the performance comparison; Python remains useful for diagnostics and offline exploration. A native shared core with a WebAssembly build is a fallback if measured JavaScript performance is insufficient.

The leading storage candidate is a hybrid: transactional embedded metadata/indexes plus versioned append-only raw sample segments. A .NET desktop host with reusable web UI is the first packaging candidate. These are recommendations only; implementation choices require benchmark results, Windows 10/11 packaging evidence, license review and approval. The benchmark plan uses deterministic replay and synthetic data, so it does not require another on-track test.


## Verification plan and implementation backlog

Added [verification and acceptance plan](m1-verification-and-acceptance-plan.md) and [proposed implementation backlog](m1-implementation-backlog.md).

The verification plan links current evidence and open tests to requirements, including parser fixtures, live adapter lifecycle, session recovery, CSV/LD samples, capture performance, storage integrity, Windows 10/11, local API security, privacy and license checks. Windows 11 evidence and representative logger files remain open. No further on-track capture is currently required.

The backlog sequences proposed M2–M6 work packages with requirement links, dependencies and acceptance outcomes. Its AF-* identifiers are planning IDs only; create individual GitHub issues after the M1 exit review, rather than opening all future tasks prematurely.


## Architecture direction decision record

Created [ADR-0001 — Shared Engineering Core and Local-First Architecture](decisions/ADR-0001-shared-core-local-first.md). This records the accepted product/architecture direction without prematurely selecting implementation technology. The separate technology ADR remains open pending comparative evidence and project-owner approval.


## Consolidated M1 closure register — 2026-12-02

This is the current M1 gate register. Earlier chronological checkpoints remain in this document as an audit trail; this section is authoritative where earlier status text is stale.

| Workstream | Current state | Remaining M1 action |
|---|---|---|
| M1.1 Original AC interfaces | Shared memory and UDP demonstrated on the developer's AC2014 build. Native Rust acquisition spike passed a 30-second test at a 100 Hz physics polling target (3,001 samples, zero missed slots); UDP packets were also received. Owner confirms the latest Tauri build connects and displays live values correctly. | Preserve lifecycle/reconnect, source validation, and sustained-load limitations as explicit acceptance tests. No further driving capture is planned. |
| M1.2 Vehicle/setup data | Read-only unpacked INI/text-LUT subset and separate setup-definition/saved-setup paths are defined. Packed ACD is excluded from initial scope. | Representative lawful fixtures and parser tests belong to M3, not a reason to reopen M1 feasibility. |
| M1.3 Offline telemetry | Generic CSV is the first import target; logger-specific profiles require real samples. MoTeC LD is deferred pending a lawful representative file. | Keep format support claims conservative; parser implementation is later work. |
| M1.4 Desktop/local companion | Tauri 2 host, Rust companion, named-pipe IPC, supervised process lifecycle and active-session capture have passed partial Windows 10 tests. The live UI integration is owner-verified. Display refresh is now 100 ms (10 Hz); companion acquisition remains independently scheduled. | Complete IPC negative/security and resilience tests, crash/restart behaviour, and Windows 11 evidence or an explicit test plan. |
| M1.5 Shared core/storage/browser | Shared-core/local-first direction accepted in ADR-0001. Rust/WASM deterministic parity prototype passed. | Finalize technology ADR-0002, physical data model, SQLite feasibility/integrity evidence, and browser contract boundaries. |
| M1.6 Verification/performance | 10 Hz diagnostic scheduler and native 100 Hz acquisition spike passed in their respective limited tests. The 50 Hz unified PowerShell probe missed its target and is not production evidence. | Define measurable deterministic-replay, storage, IPC, capture integrity and recovery thresholds. Do not equate UI refresh with acquisition cadence or simulator internal update rate. |
| M1.7 Security/privacy/licensing | Local-first, read-only acquisition and data-minimisation boundaries documented. Named-pipe happy path and malformed zero-length client recovery passed. | Complete threat/permission review, malformed/slow-client resilience, dependency/license inventory, and privacy/data-retention contracts. Formal legal review remains a pre-release gate. |

### Evidence and scope controls

- Owner has confirmed the newest desktop build connects to AC2014 and displays the available live information correctly. The 100 ms display polling change is committed but still needs a local build/runtime smoke check; it does not change the companion's acquisition rate.
- Native Rust 100 Hz acquisition evidence is a short test on one Windows 10 installation, not a guarantee of lossless long-duration capture, UDP delivery, reconnect behaviour, or all supported systems.
- The 50 Hz unified PowerShell probe did not meet its requested cadence. Do not treat it as production code or as an AC telemetry capability limit.
- No further on-track capture is currently required. Software lifecycle and fault-injection tests should use deterministic/synthetic inputs wherever possible.
- Steering calibration, longitudinal acceleration, wheel slip/load, tyre pressure/temperature/wear semantics, TC/ABS semantics and fuel units remain raw-only or restricted unless independently validated.
- Packed archive decoding and MoTeC LD import are not baseline dependencies.
- Windows 11 compatibility has not yet been demonstrated on a Windows 11 test machine; retain it as a target and define an external/CI verification path rather than asking the owner to supply a Windows 11 machine.
- The disposable desktop scaffold is not the final product UI. The dedicated race-engineer workstation redesign is tracked in [Issue #7](https://github.com/P1K5UP/ApexFoundry/issues/7) and is not an M1 closure blocker.
- M1 remains open until ADR-0002, storage/data-model decisions, IPC resilience/security, verification thresholds, dependency/license inventory, traceable backlog and owner architecture approval are complete.

## Technology decision reassessment — 2026-12-01

Added [M1 Technology Decision Assessment](m1-technology-decision-assessment.md). The initial C#-first preference is no longer the leading recommendation because the current Microsoft .NET 10 support matrix limits Windows 10 to LTSC/Enterprise editions. The proposed stack is Tauri 2, a separate Rust companion, shared TypeScript engineering core, SQLite-first local storage and Windows named-pipe IPC. The first-release browser app is static/offline and imports user-selected exports; live capture remains in the desktop app to avoid a browser-to-localhost security boundary.

This remains a recommendation pending a disposable prototype and project-owner approval. Windows 11 should be the primary supported platform. Windows 10 22H2 compatibility may be retained with a clear end-of-support caveat; no application can restore OS security updates. The detailed evidence and prototype gates are in the assessment document.


## Disposable technology prototype plan

Added [M1 Disposable Technology Prototype Plan](m1-disposable-prototype-plan.md). The plan tests the proposed Tauri 2 + Rust companion + TypeScript core + named-pipe + SQLite-first stack without implementing product features or requiring another on-track capture. It includes a user-scoped explicit named-pipe ACL, malformed IPC tests, Tauri default-deny capabilities/CSP, independent capture under UI stalls, storage crash recovery, browser/desktop core parity and separate Windows 10 22H2 / Windows 11 evidence.

The prototype remains a gate before accepting ADR-0002 or starting M2 implementation.


## M1 vehicle and telemetry format feasibility — closure update

The format-feasibility workstream is complete. Its final first-release boundary is recorded in [AC2014 Vehicle, Setup and Offline Telemetry Format Feasibility](ac2014-vehicle-and-telemetry-format-feasibility.md), and tracking issue [#5](https://github.com/P1K5UP/ApexFoundry/issues/5) is closed.

The M1 decision is to:
- parse a controlled subset of readable, unpacked vehicle INI and text-LUT data, read-only;
- parse car setup definitions separately from saved setup snapshots, read-only;
- target generic CSV first for offline telemetry, with explicit profiles and mapping/unit/timebase validation;
- detect but not decode packed `data.acd` in the first release;
- defer MoTeC `.ld` until a real AC-generated sample is available and validated;
- retain shared memory and UDP as complementary live sources.

This closes feasibility and scope definition only. Representative lawful vehicle, setup and CSV fixtures remain required before their M3/M5 parsers/import profiles can be declared implemented or supported. No additional on-track capture is required.
