# Project Status

**Current stage:** M1 — Technical architecture and investigation  
**Implementation:** Disposable M1 technology prototypes only; product implementation has not started  
**Repository:** https://github.com/P1K5UP/ApexFoundry

**M1 progress snapshot (2026-12-02):** The project owner approved ADR-0002's Rust shared core, Tauri 2 desktop, Rust companion, named-pipe IPC, static/offline browser interface and SQLite-first local persistence direction, subject to the hard zero-mandatory-cost constraint. The latest Windows 10 desktop build has been owner-verified against active AC2014; the live display refreshes at 100 ms independently of the companion's 100 Hz acquisition target. Original AC shared-memory and UDP feasibility work and vehicle/setup/telemetry-format feasibility work are complete at the documented scope; no further on-track capture is planned. The Rust/WASM core parity, native acquisition, Tauri/companion lifecycle and active capture prototypes have passed their recorded Windows 10 checks. Named-pipe framing tests and malformed zero-length-client recovery pass, but IPC negative-security/resilience coverage remains incomplete in [Issue #9](https://github.com/P1K5UP/ApexFoundry/issues/9). SQLite feasibility now has owner-verified atomic batch, concurrent-reader, repeatable 12-channel, 3-million- and 12-million-observation, bounded-queue/backpressure, controlled slow-writer, graceful reopen and forced-process-termination recovery evidence. The owner-reported latest run passed `cargo fmt --check` and `cargo test --locked --features sqlite-storage-spike` (27 library tests and 3 companion-service tests); SQLite is recommended as the initial persistence candidate subject to production safeguards. Disk-full/corruption, process RSS, power-loss durability, production migrations and backup/restore remain release implementation tests, not claimed passes. M1 is **not yet closed**: the canonical logical data contract needs owner approval; dependency/transitive-license inventory, verification thresholds, packaging/WebView2 plan, Windows 11 verification route, IPC issue disposition and a traceable implementation backlog still require reconciliation and exit review. The final desktop live race-engineer workstation redesign is tracked in [Issue #7](https://github.com/P1K5UP/ApexFoundry/issues/7) and is not an M1 blocker.

**Current M1 documents:** [M1 exit review](m1-exit-review.md) · [Technical investigation](m1-technical-investigation.md) · [Vehicle and telemetry format feasibility](ac2014-vehicle-and-telemetry-format-feasibility.md) · [Architecture proposal](m1-architecture-proposal.md) · [Data model](m1-data-model-specification.md) · [Technology options and benchmark plan](m1-technology-options-and-benchmark-plan.md) · [Verification plan](m1-verification-and-acceptance-plan.md) · [Implementation backlog](m1-implementation-backlog.md) · [Dependency/license inventory](m1-dependency-license-inventory.md) · [ADR-0001](decisions/ADR-0001-shared-core-local-first.md) · [Accepted ADR-0002](decisions/ADR-0002-technology-stack-and-runtime-boundaries.md) · [SQLite prototype #8](https://github.com/P1K5UP/ApexFoundry/issues/8) · [IPC resilience #9](https://github.com/P1K5UP/ApexFoundry/issues/9)

## Product definition

ApexFoundry is a free-to-access, source-available racing-simulator engineering platform for permitted noncommercial use, initially targeting original Assetto Corsa (2014 / AC2014), not Assetto Corsa Competizione. Its mission is to make professional-grade racing engineering tools accessible without a purchase cost while restricting commercial use of project-owned software.

The chosen product direction is one shared, interface-independent engineering core, accessed through a dedicated desktop application and a browser interface. The desktop application is the live race-engineer workstation for Assetto Corsa sessions: it must prioritize reliable capture, session/vehicle state, recording health, live driver/vehicle information and engineer review while a session is in progress. It is not intended to be a generic multipurpose dashboard or a collection of decorative navigation cards. The browser interface will support suitable offline analysis and project workflows. The exact technical architecture, division of features, and delivery sequence remain open for M1.

The intended platform includes vehicle data interpretation, telemetry and circuit analysis, setup engineering, and eventually a local live race-engineer companion. Driver acclimatization and test repeatability are included in future product scope, based on evidence and structured driver feedback.

## First usable release direction

**Selected:** a combined first release with a focused offline engineering workflow and basic live Assetto Corsa session monitoring/recording. The desktop application is the primary live interface; the browser interface supports suitable offline analysis. Both share the same engineering core. Advanced setup optimization, driver-acclimatization scoring, predictive recommendations, and sophisticated live alerts are deferred. This target remains subject to M1 feasibility checks and measurable acceptance criteria.

## Offline analysis direction
The selected workflow is layered: start with a session overview of laps, sectors, and available conditions; use the session's best valid lap as the default comparison reference; allow users to select any laps for direct comparison; and provide deeper synchronized telemetry and channel/corner exploration on demand. The default reference is a convenience, not a restriction. Missing channels, invalid laps, and comparison limitations must be made clear. Detailed interaction design and measurable acceptance criteria remain open.

## Comparison and weakness-analysis direction
Track-distance alignment is the primary comparison method when reliable track-position data is available; time-based analysis remains supported. Analysis should identify specific circuit locations or driving phases where performance differs, quantify deltas where supported, and explain potential causes and improvement opportunities. Measured observations, inferred explanations, and recommendations must be clearly distinguished, with data limitations and uncertainty communicated. Simple summaries and deeper engineering views should expose the same underlying evidence.

## Live-session review direction
The live engineer workstation should support reviewing completed laps and available trends while recording continues. This is conditional on protecting capture reliability and simulator performance: analysis must not block or silently compromise telemetry acquisition, and recording health or data gaps must be visible. Detailed implementation and performance limits remain for M1 investigation and testing.

## Live interface and data-display direction
The product should capture and preserve as much useful data as supported and permitted interfaces reliably expose, using capability detection and respecting data quality, privacy, and performance constraints. Display simplicity must not limit the underlying recording scope. The live desktop experience is intended to provide both a compact, driver-focused view that is easy to read with minimal distraction and a detailed engineer-workstation view suitable for a second monitor. Users should be able to switch between levels of detail without changing what is captured. Exact layouts and channel presentation remain open for M1 and usability testing.

## Driving weakness-analysis direction
The planned analysis covers braking and brake release, corner entry, minimum speed/apex, mid-corner behaviour, corner exit and throttle application, acceleration/straight-line performance, gear changes and power delivery, and tyre/vehicle-state influences where relevant reliable data exists. Unsupported areas must be identified rather than inferred from unavailable channels. The first usable release will prioritize measured differences, visual comparisons, and straightforward evidence-backed observations. Advanced automated causal diagnosis and improvement recommendations will be developed progressively and validated before being presented as engineering guidance. Measurements, explanations, recommendations, uncertainty, and unknowns must remain clearly distinguished.

## Comparison validity and condition context
Lap and segment comparisons must account for relevant conditions wherever data is available, including fuel load, tyre state, weather, track temperature/state, traffic, setup configuration, and track evolution. Known differences, unknown context, and assumptions must be distinguished. Missing data must not be treated as evidence that conditions were equal. Material differences or insufficient data should reduce confidence, trigger a clear warning, or exclude affected comparisons where necessary, with an explanation. Trustworthy conclusions take priority over apparently precise results.

## Telemetry recording preference
The selected default is automatic telemetry recording when driving is detected in an active Assetto Corsa session. A future user setting must offer all three modes: automatic recording, manual start, and prompt-before-recording. The exact driving-detection logic and safeguards remain for M1 investigation.

## Telemetry capture direction
The recorder is intended to capture all useful channels exposed by supported and permitted interfaces, not only those displayed in the initial live dashboard. Capture will be capability-aware: available channels may differ by vehicle, session, simulator build, and optional extension. Original samples must remain distinguishable from derived or transformed data. CSP-specific data may be considered as an optional capability, not a required dependency. The detailed channel inventory and sampling strategy remain subject to M1 investigation.

## Operating-system target

Windows 10 is the initial development and test environment. Windows 10 and Windows 11 are both intended desktop support targets. Compatibility still needs to be established through testing; minimum supported builds and any OS-specific limitations remain open for M1.

## Available simulator test environment

The developer reports having Content Manager and Custom Shaders Patch (CSP) installed alongside the original Assetto Corsa. The reported Content Manager version is 0.8.2895.40668 (x86), and the reported CSP version is 0.3.1. These versions are developer-reported and have not been independently verified. They are available as part of the initial test environment, but ApexFoundry must not assume Content Manager or CSP is installed or make either a mandatory dependency without a separately justified and approved decision. Baseline behaviour should be tested against the original simulator interfaces wherever possible, with optional-extension behaviour identified separately.

The Steam installation reports **App ID 244210** and **Build ID 14923034** for Assetto Corsa. The App ID identifies the Steam product; the Build ID records the installed Steam build and will be used as the current reproducible test-environment reference. This is a Steam build identifier, not a human-readable game version. It has been reported by the developer and has not been independently verified.

## M1 test results

### Original AC shared-memory mapping availability — PASS

The developer ran the read-only PowerShell probe while Assetto Corsa was active. Windows successfully opened all three expected named mappings: `Local\\acpmf_physics`, `Local\\acpmf_graphics`, and `Local\\acpmf_static`.

This confirms mapping availability on the reported developer test installation only. It does not yet verify memory structure layouts, offsets, field interpretation, update rates, timestamp integrity, or telemetry quality. The next investigation step is read-only structure and data validation against documented original-AC definitions and known simulator states.

## Repository contents

- README and product definition.
- Requirements register.
- Development roadmap.
- Decision log.
- Privacy, security, legal, and IP plan.
- Development standards.
- M1 technical investigation plan.

## Current decisions

- Project name: ApexFoundry.
- Initial simulator: original Assetto Corsa (2014 / AC2014); Assetto Corsa Competizione is out of initial scope.
- Product model: free to access for permitted noncommercial purposes; source-available, not formally OSI open-source.
- Software license: PolyForm Noncommercial License 1.0.0, with required notice `Copyright 2026 P1K5UP`.
- Architecture direction: shared engineering core with desktop and browser interfaces.
- Desktop application: first-class product interface, intended to include live race engineering.
- Browser interface: intended for suitable analysis, setup, reporting, and project workflows.
- Visual direction: graphite/white with orange accent; system theme default and user override.
- Privacy direction: local-first, private by default.
- Core product functionality should not require paid services.

## Open technical and governance questions

- Which Assetto Corsa interfaces expose the required live session and telemetry data?
- Which vehicle files can be read reliably and permissibly, including packed data?
- Which representative cars and mods should be used for compatibility testing?
- Which bridge technology offers the best reliability and low overhead?
- How should the shared engineering core be packaged and exposed to each interface?
- Which workflows belong in the desktop application, browser interface, or both?
- How should telemetry be synchronized and stored locally?
- How should driver familiarity and test repeatability be quantified and calibrated?
- What information belongs on the live race-engineer display, and what would be distracting?
- What contribution agreement or process should be used to document external contributions and rights?
- Which third-party components or assets require separate license and attribution treatment?

## Next work

M0 product definition and exit criteria have been approved. M0 review issue #1 is closed. M1 is active, tracked in [M1 issue #4](https://github.com/P1K5UP/ApexFoundry/issues/4). The disposable Tauri shell is a technical feasibility prototype, not product UI implementation. Next: implement and verify the P1 Rust companion-process lifecycle and secure named-pipe IPC before proceeding to storage/recovery and end-to-end capture resilience. No further on-track driving is planned.


### Original AC shared-memory field snapshot — PRELIMINARY PASS

The developer ran the read-only `Read-AcSharedMemory.ps1` diagnostic three times: once stationary in the pits, once while driving, and once later while back at low speed. All three snapshots completed successfully without reported script errors.

Observed values:

| Field | Stationary pits | Driving | Later, low speed |
|---|---:|---:|---:|
| Physics packet ID | 2279 | 12081 | 18144 |
| Throttle | 0 | 0 | 0 |
| Brake | 0 | 0 | 0 |
| Fuel | 30.00000 | 29.42027 | 29.31527 |
| Raw gear value | 1 | 5 | 4 |
| RPM | 900 | 6134 | 1113 |
| Speed (km/h) | 0.000319 | 179.7153 | 10.48999 |
| Graphics packet ID | 1495 | 8213 | 12017 |
| Simulator status | 2 | 2 | 2 |
| Session type | 0 | 0 | 0 |
| Current time | 0:07:740 | 0:37:143 | 0:55:338 |
| Completed laps | 0 | 0 | 0 |
| Current sector index | 0 | 0 | 1 |

All snapshots reported shared-memory version 1.7, Assetto Corsa version 1.16.4, one session, one car, car model `gt4_bmw_m4`, and track `tmm_lausitzring`.

The packet IDs advanced across snapshots, and fuel, RPM, raw gear, speed, and sector index changed plausibly with the reported simulator states. The gear field is a raw encoded value, not a display gear number; under the documented convention (0 reverse, 1 neutral, 2 first), raw values 5 and 4 correspond to fourth and third gear respectively.

**Assessment:** preliminary pass for successful read-only access and plausible field interpretation on this specific installation (reported Steam Build ID 14923034; AC version 1.16.4). This does not yet prove every offset, the complete structures, exact sample rates, timestamps, channel quality, or behaviour across other builds/cars. The game timer values are simulator session times, not wall-clock timestamps, and must not be used to calculate acquisition rates.

**Next validation:** run a short repeated sampler with wall-clock timestamps and packet IDs to measure observed update behaviour and data freshness; cross-check fields against controlled simulator actions (including throttle and brake application, gear changes, and session transitions). Continue to treat shared memory as a candidate acquisition path, not an approved final architecture.


### Original AC shared-memory repeated sampling — PRELIMINARY PASS

The developer ran the read-only `Sample-AcSharedMemory.ps1` probe successfully during an active AC2014 session. It captured 150 samples over 14,908.1 ms, with an observed average sampler interval of 100.1 ms. All 150 physics packet IDs and all 150 graphics packet IDs were distinct.

Both packet IDs therefore changed between every pair of observations at the probe's approximately 10 Hz cadence during this capture. This supports the feasibility of repeated read-only sampling on the tested installation. It does not establish AC's internal update frequency, prove that every simulator update was captured, measure packet loss between observations, establish physics/graphics synchronization, or validate every field offset and meaning. The CSV has not yet been inspected, so detailed throttle/brake response remains unverified.

The generated CSV is private session-derived telemetry and was not committed to the public repository. Next step: inspect the CSV locally for timestamp progression, packet-ID deltas, duplicate/stale observations, and channel behaviour, then perform any targeted controlled-state test still needed.


### Repeated shared-memory CSV inspection — preliminary PASS

The developer supplied the CSV from the 15-second read-only sampler. All 150 rows were inspected locally; the CSV itself was not added to the public repository.

Observed results:
- 150 samples spanning 14,883.8 ms between the first and last sample timestamps; mean interval 99.9 ms (the console's overall capture measurement was 14,908.1 ms, with a reported 100.1 ms average).
- 150 unique physics packet IDs and 150 unique graphics packet IDs. Both packet IDs increased on every observed row transition; no non-increasing packet-ID transitions were found.
- Physics packet-ID increments between observations averaged 33.3 (range 24–42); graphics increments averaged 25.4 (range 16–32). These are observed counter deltas at the sampler cadence, not verified simulator update rates.
- Throttle varied from 0 to 0.54295; brake varied from 0 to 0.4409748. Throttle was nonzero in 93 rows and brake in 41 rows.
- Speed varied from approximately 0 to 80.19 km/h; RPM from 900 to 9,191; raw gear values observed were 1, 2, and 3. Fuel decreased from 30.00000 to 29.92887.
- StatusRaw, SessionRaw, CompletedLaps, and CurrentSectorIndex remained constant throughout this capture (2, 0, 0, and 0 respectively).

**Assessment:** preliminary PASS for repeated read-only sampling, packet-counter progression, and response of selected dynamic fields to the captured driving activity on this installation. The throttle/brake response is now demonstrated in this sample, unlike the earlier three snapshots where both were zero.

**Limitations:** this single capture does not establish AC's internal update rates, prove that all simulator updates were observed, quantify lost updates between samples, prove physics/graphics synchronization, or independently validate every field offset, scale, and meaning. The CSV's fixed session/status fields do not test session transitions or lap/sector changes. The raw gear values remain encoded (0 reverse, 1 neutral, 2 first, etc.), not display gear numbers. Keep the CSV private and out of the public repository.


### Original AC UDP remote telemetry — investigation started

The original-AC UDP remote-telemetry protocol is now the next interface under test. The documented protocol uses UDP port 9996, a 12-byte handshake (three 32-bit integers), and a subsequent subscription for continuous vehicle updates. A separate spot-event subscription is documented for lap-related events. The continuous update structure is documented with speed, accelerations, lap timing/count, throttle, brake, clutch, RPM, steering, gear, wheel/tyre-related values, normalized track position, and car coordinates. These are protocol-document claims, not yet verified on the developer's installation.

A read-only diagnostic has been committed at [tools/probes/Probe-AcUdpTelemetry.ps1](../tools/probes/Probe-AcUdpTelemetry.ps1). It sends the documented handshake to localhost UDP port 9996, subscribes to continuous updates only after receiving a response, reports packet counts/sizes/timing, does not save payloads, and sends a dismiss operation during cleanup. It does not yet parse or validate telemetry field values.

The documented Kunos protocol reference does not explain how to enable the service. Secondary contemporary project evidence reports that the original PC game may respond without additional enablement, but this must be established by the hands-on test. No configuration change is requested at this stage.

**Next test:** run the UDP probe while AC2014 is active in Practice. Record the console summary. If no handshake response arrives, report that exact result; do not change configuration or firewall settings yet. A no-response result is inconclusive until endpoint, local service state, and possible software conflicts are investigated.


### Original AC UDP remote telemetry — PRELIMINARY PASS

The developer ran the read-only UDP probe against the active AC2014 installation. The handshake to `127.0.0.1:9996` returned 408 bytes. During the subsequent 10-second subscription capture, the probe received 1,203 packets: all 1,203 were classified by the documented RTCarInfo first-byte identifier, all were 328 bytes, and no other packet types were observed. Mean inter-arrival interval was 8.32 ms, with an observed range of 0.19 to 28.26 ms. The receive rate across the first-to-last packet span was 120.2 packets/s.

**Assessment:** preliminary PASS for local handshake and continuous receipt of consistently sized RTCarInfo-format packets on the tested installation. This confirms UDP is a viable live-telemetry candidate alongside shared memory.

**Limitations:** the probe did not decode payload fields, so field offsets, alignment, units, scales and semantics remain unvalidated. The observed receiver rate is not proof of the simulator's internal physics update frequency, and this single capture does not establish packet loss, ordering, end-to-end latency or long-duration reliability. No telemetry payload was saved or committed.

**Next:** validate selected RTCarInfo fields against controlled driving actions, then compare channel overlap and gaps between UDP and shared memory. Do not select one interface until the comparison is complete.


### UDP field validation probe prepared — awaiting developer test

A read-only [Validate-AcUdpFields.ps1](../tools/probes/Validate-AcUdpFields.ps1) diagnostic has been added. It parses selected RTCarInfo values after validating the 328-byte packet size and compares speed, throttle, brake, RPM, and raw gear with nearby reads from original AC shared memory. It also reports ranges for clutch, steering, lap time, normalized track position, and UDP packet intervals. No telemetry payloads or CSVs are saved.

The parser offsets are grounded in the original protocol description and independent implementations but remain to be verified against controlled actions on the developer's installation. The next test is a 20-second controlled Practice capture: stationary/coasting briefly, throttle and acceleration with gear changes, then braking when safe. Small differences between UDP and shared-memory readings are expected because the two interfaces are not sampled atomically.

No architecture choice has been made; both interfaces remain candidates.


### UDP field validation and shared-memory comparison — preliminary PASS

The developer completed a 20-second controlled capture using `Validate-AcUdpFields.ps1`: 2,329 valid 328-byte RTCarInfo packets, zero invalid packets and zero other packets. UDP channels responded plausibly: speed 0–132.63 km/h, throttle 0–1, brake 0–1, RPM 900–9,267, raw gear 1–4, and normalized track position 0.0654–0.1072. Mean UDP inter-arrival interval was 8.59 ms (range 0.88–62.58 ms).

At 194 paired observations, mean absolute differences against nearby shared-memory reads were 0.014 km/h speed, 0.0002 throttle, 0.0001 brake, and 5.2 RPM; raw gear had zero mismatches. Maximum absolute differences were 0.126 km/h, 0.0119, 0.0163, and 157.8 RPM respectively.

**Assessment:** preliminary PASS for plausible selected UDP field response and strong agreement of overlapping channels on this installation. These are near-time, non-atomic reads. Steering scale, full-lap position progression, lap/sector/session transitions, and long-duration packet reliability remain unvalidated.

**Next:** run a full-lap validation of normalized track position and lap-time behavior, then build the UDP/shared-memory channel-coverage matrix before selecting an acquisition strategy.


### Next live-data test — full-lap progression

The UDP validation probe now defaults to a 120-second capture and reports normalized track-position first/last values, likely position-wrap count, lap-time first/last values, and likely lap-timer reset count. These counters are diagnostic heuristics, not definitive event detection. The next test is to begin near the start/finish line and complete at least one full lap during the capture, validating position progression and lap-time behaviour. The probe remains read-only and does not save telemetry payloads.


### UDP follow-up — full-lap test not yet completed

A further 20-second local capture at Spa returned 2,548 valid 328-byte RTCarInfo packets and no malformed/other packets. The developer had not progressed beyond the first hairpin at Turn 1 when capture ended, so this is not a full-lap test. Overlapping UDP/shared-memory channels continued to agree closely overall (212 pairs; zero gear mismatches; mean absolute differences: speed 0.027 km/h, throttle 0.0009, brake 0.0001, RPM 3.0).

Several parsed values need further validation: clutch remained fixed at 1.000; steering reached 250; lap time reached a minimum of 8 ms; and normalized track position spanned 0.0000–0.9999 despite the short driving sequence. Do not treat these as validated fields or infer a completed lap from the position range. The throttle maximum difference was 0.1200, larger than in the previous capture.

The local script used for this run reported a 20-second capture. The repository probe has now been updated to default to 240 seconds (configurable up to 300 seconds) for longer circuits such as Spa. Next: replace the local copy, confirm it prints a 240-second capture, and perform a deliberate full-lap test. Continue to treat position wraps and lap-time resets as diagnostic indicators pending validation.


### UDP full-lap progression — preliminary PASS

A 240-second read-only AC2014 Practice capture at Spa received 29,936 valid 328-byte RTCarInfo packets, with no invalid-sized or other packets. Normalized track position ranged from 0.0000 to 1.0000 (first 0.0416, last 0.0009). The probe detected two likely position wraps and two likely lap-time resets; the first/last lap-time values were 89,691 ms and 74 ms. These two independent heuristic indicators agree and provide strong evidence of two start/finish transitions, but are not authoritative lap-event detection.

At 2,494 paired observations against nearby shared-memory reads, there were zero raw-gear mismatches. Mean absolute differences were 0.018 km/h speed, 0.0003 throttle, 0.0001 brake, and 2.9 RPM. Reads are not atomic. Clutch remained fixed at 1.000; steering ranged from -238.545 to 250.000; and lap time reached 2 ms. Clutch, steering scale, and lap-time boundary behaviour remain unresolved.

**Assessment:** preliminary PASS for full-lap position progression and lap-timer reset behaviour on the tested Spa session. UDP and shared memory remain complementary candidates; no acquisition architecture is selected.

**Next:** build a UDP/shared-memory channel-coverage matrix, then plan sustained-capture reliability testing and investigate the remaining anomalous fields.


### AC2014 telemetry channel matrix — created

Added [docs/ac2014-telemetry-channel-matrix.md](ac2014-telemetry-channel-matrix.md), separating validated, observed-but-unresolved, documented-only, and not-established channels across UDP remote telemetry and Windows shared memory.

Current evidence supports both interfaces as viable and potentially complementary: UDP provides a validated continuous stream and cross-checked speed, throttle, brake, RPM and gear; shared memory additionally provides a validated fuel read and documented graphics/static metadata. Most wheel, tyre, suspension, damage, orientation, session-lifecycle and car-capability channels remain untested. Clutch, steering scale and lap-time boundary behaviour remain unresolved.

**No acquisition architecture is selected.** Next: targeted read-only validation of high-value shared-memory channels, UDP field-semantics checks, session/lap lifecycle testing, and sustained-capture reliability measurement.


### Next M1 hands-on test — additional physics channels

Added the read-only [Probe-AcPhysicsChannels.ps1](../tools/probes/Probe-AcPhysicsChannels.ps1) diagnostic. It samples documented SPageFilePhysics fields and reports ranges for steering, motion/G forces, four-wheel slip/load/pressure/angular speed/wear/dirt/core temperature/camber/suspension travel, and selected DRS/TC/ABS/damage/pit indicators. It reads no player identity, saves no telemetry, and never writes to simulator memory.

The next test is a 20-second Practice capture: remain stationary briefly, then drive through corners and use acceleration/braking when safe. Run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcPhysicsChannels.ps1"
```

Share the console output only. The documented offsets and units remain provisional until the test results are reviewed.


### Additional shared-memory physics channels — preliminary PASS

The developer ran the read-only `Probe-AcPhysicsChannels.ps1` for 20 seconds in AC2014 Practice: 297 samples, 297 distinct physics packet IDs, and zero non-increasing transitions. The probe returned varying steering, velocity, acceleration, orientation, four-wheel slip/load/pressure/angular speed/camber/suspension travel, tyre wear, and core-temperature values. Tyre dirt, DRS, tyres-out, pit limiter, and damage remained zero; TC and ABS each remained at 0.120.

This is a preliminary PASS for repeated reads and observed variation on the tested installation, not full semantic/unit validation or cross-car compatibility. In particular, TC/ABS 0.120 must not be interpreted as Boolean flags; constant fields need controlled tests. The telemetry channel matrix now distinguishes these newly observed channels from fully validated channels.

**Next:** targeted controlled validation of units, wheel ordering, tyre/suspension response and assist semantics; investigate UDP clutch/steering/lap-time boundaries; then test session lifecycle and sustained capture. No acquisition architecture is selected yet.


### Next M1 test — velocity-vector consistency

Added the read-only `tools/probes/Probe-AcVelocityConsistency.ps1` diagnostic. It compares `speedKmh` with the magnitude of the three shared-memory velocity components converted under the metres-per-second hypothesis. Default capture is 30 seconds; no files are created.

Run during AC2014 Practice, remaining stationary briefly before accelerating and slowing safely:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcVelocityConsistency.ps1"
```

This tests a unit/conversion hypothesis on the current installation. It does not validate coordinate axes or cross-car compatibility. Review the console summary before proceeding to wheel-speed/radius checks.



### Velocity-vector consistency — preliminary PASS

The developer completed the 30-second read-only velocity cross-check: 479 samples, 30,037.4 ms elapsed, and zero non-finite samples. The shared-memory speed field averaged 78.867 km/h; the velocity-vector magnitude converted using ×3.6 averaged 78.866 km/h. Mean absolute difference was 0.0010 km/h and maximum difference was 0.0956 km/h across the capture; 369 samples were at or above 5 km/h.

**Assessment:** strong preliminary support for velocityX/Y/Z being metres per second and their vector magnitude converting to `speedKmh` with a factor of 3.6 on this AC2014 installation. This is an internal consistency check, not validation of coordinate axes, sign conventions, atomicity, or cross-car/build compatibility.

**Next:** test wheel angular speed against vehicle speed and effective tyre radius, accounting for slip and loaded radius. No acquisition architecture is selected yet.



### Next M1 test — wheel angular speed / effective radius

Added the read-only [`Probe-AcWheelRadiusConsistency.ps1`](../tools/probes/Probe-AcWheelRadiusConsistency.ps1). It compares the confirmed velocity-vector magnitude with each wheel's angular speed and calculates an implied effective rolling radius under the radians-per-second hypothesis. It reports per-wheel sample counts, median implied radius, and observed range; it creates no files and does not modify simulator memory.

Run during AC2014 Practice and drive steadily on a straight at moderate speed for most of the 30-second capture, avoiding wheelspin, braking and sharp cornering where safe:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcWheelRadiusConsistency.ps1"
```

This tests a unit/consistency hypothesis, not a direct tyre-radius measurement. Slip, loaded radius, wheel-index ordering and non-atomic reads remain limitations. Share the console summary only.



### Wheel angular-speed / effective-radius check — preliminary PASS

The developer completed the 30-second read-only probe. The capture included two turns on an oval and a light wall contact, so it was not a pure straight-line test.

- 478 samples per wheel above the 5.0 m/s threshold; no low-speed or non-finite samples.
- Implied median radii under the rad/s hypothesis: wheel 1 0.3355 m; wheel 2 0.3346 m; wheel 3 0.3472 m; wheel 4 0.3472 m.
- Observed ranges: wheel 1 0.3219–0.3367 m; wheel 2 0.3317–0.3356 m; wheel 3 0.3443–0.3508 m; wheel 4 0.3453–0.3507 m.

**Assessment:** preliminary support for wheel angular speed being radians per second on this capture. The estimates are stable and plausible as effective rolling radii, with two pairs of similar values. Wheel-index order is not yet known, so no axle/side assignment is made. Cornering, slip, loaded radius, the wall contact and non-atomic reads can affect the estimates; these are not calibrated tyre dimensions.

**Next:** validate tyre pressure, temperature and wear semantics, then investigate remaining UDP clutch/steering/lap-time anomalies and session/lap lifecycle. Acquisition architecture remains undecided.



### Next M1 test — tyre channel behaviour

Added the read-only [`Probe-AcTyreChannelBehaviour.ps1`](../tools/probes/Probe-AcTyreChannelBehaviour.ps1). It samples per-wheel pressure, core temperature and wear for 120 seconds, reporting first/last/min/max/mean/net change and distinct-value counts. It also reports packet-ID progression. No files are created and simulator memory is never modified.

Run during AC2014 Practice. Begin stationary in the pits briefly, drive normally for most of the capture, and return to the pits near the end if practical. Do not deliberately abuse the tyres:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcTyreChannelBehaviour.ps1"
```

The probe makes no assumptions about units, wear scale/direction, or wheel ordering. Wear may change too slowly to resolve in this capture. Share the console summary only.


### Tyre-channel behaviour test — completed

The 120-second read-only probe completed successfully: 1,092 samples, 1,092 distinct increasing physics packet IDs, zero non-increasing transitions and zero non-finite values.

Observed:
- Pressure: all four raw channels increased, with first-to-last changes of +3.051, +6.045, +3.201 and +4.236 respectively. Units remain unverified.
- Core temperature: all four channels increased substantially; first-to-last changes were +38.132, +75.559, +40.013 and +52.952. Units and thermal semantics remain unverified.
- Wear: all four channels decreased from near 100; first-to-last changes were -0.281, -1.257, -0.568 and -0.688. This suggests a remaining-condition convention but does not yet prove scale or direction.

**Result:** PASS for read access and dynamic response on the tested AC2014 build/capture. Units, calibration, wheel ordering, wear scale, and cross-car/build compatibility remain open. No setup recommendations may be based on these values yet.

Next: controlled fresh-tyre baseline and longer stint to validate wear direction/scale, with car, compound, track and initial tyre state recorded.


### Fresh-tyre five-minute validation — completed

A 300-second read-only capture produced 2,731 samples and 2,731 distinct increasing physics packet IDs, with no non-increasing transitions or non-finite values.

All four wheels began at pressure 31.882, core temperature approximately 12.02 and wear 100.000. At the end:
- Pressure: 35.883, 40.126, 37.811, 39.719.
- Core temperature: 62.042, 115.078, 86.132, 109.987.
- Wear: 98.646, 97.679, 98.916, 98.692.

**Finding:** wear now has strong evidence for a remaining-condition indicator: all wheels begin at 100.000 and decrease during driving. Provisionally classify it as a 0-100-style remaining-condition value, not physical tread depth. Exact normalization, nonlinearity, reset/repair behaviour and cross-car/compound compatibility remain open. Do not extrapolate tyre life linearly.

Pressure and temperature show clear per-wheel response, but units remain unverified. The temperature values are raw simulator values and must not yet be labelled Celsius.

**Next M1 task:** investigate physical wheel index mapping and validate the wear convention on a second car/compound when practical. No immediate repeat on this same car is needed.


### Wheel-index mapping — reference and oval cross-check

An original-AC telemetry reader explicitly documents the wheel-array order as FL, FR, RL, RR; the original-AC CSP helper confirms the corresponding four-element shared-memory fields. Working mapping: index 1 FL, 2 FR, 3 RL, 4 RR.

Sources: https://github.com/nobonobo/ac-telemetry and https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py

The Indianapolis oval is suitable for a physical cross-check of inside/outside loading during sustained left turns. It is not sufficient by itself to distinguish front from rear, and banking, speed, aero and setup affect load distribution.

Run `Probe-AcPhysicsChannels.ps1 -CaptureSeconds 60` during steady, consistent laps. Review wheel-load and suspension-travel patterns alongside lateral acceleration and steering. No setup changes; read-only. Mapping remains reference-derived pending review of the capture.


### Indianapolis oval wheel-array cross-check — reviewed

A 60-second read-only capture produced 894 samples with distinct increasing physics packet IDs. Mean loads were FL 2,541, FR 4,184, RL 4,697 and RR 5,763; right-side mean load was approximately 37% above left-side mean, directionally consistent with the right-side outside tyres during left-hand oval turns. Suspension-travel means showed a similar, smaller right-side difference.

The developer reported a small wall tap and occasional lifting. Zero wheel-load minima, rear wheel-slip maxima near 9.1 and a 17.145 AccGX maximum confirm that the capture contains transient/unsteady conditions. Treat this as **supportive but not conclusive** left/right cross-check evidence, not a clean load-balance test. The documented FL, FR, RL, RR array order remains high-confidence reference-derived; exact-car physical validation is not fully closed.

No repeat is required immediately. Do not derive setup recommendations from these aggregate values.


### Combined acquisition cross-check — second car/track

Completed a 120-second read-only capture using RSS Formula RSS Supreme at Autodrom Most. The script collected 910 distinct increasing shared-memory physics packet IDs and 15,107 valid UDP RTCarInfo packets, with no malformed packets or non-increasing IDs. Graphics sector/lap transitions were observed.

Cross-source comparison: mean absolute differences were 0.362 km/h for speed, 0.005 for throttle and 0.002 for brake. There were 13 gear mismatches. RPM comparison remains severely inconsistent (mean absolute difference 7,007.501 RPM) and reproduces across a second car/track; the shared-memory RPM interpretation and/or pairing method requires diagnosis before acceptance.

All four pressure and core-temperature channels changed dynamically. Wear began at 99.500 and ended slightly higher on all four channels (99.684-99.820), so the prior decreasing-wear interpretation is not universal. Keep wear semantics OPEN pending cross-car/compound investigation.

**Next:** revise the diagnostic to report raw shared-memory RPM as both Int32 and float interpretations alongside UDP RPM, and characterize sample time skew. No further user capture until the revised probe is ready.


### RPM comparison diagnosis

The 60-second instrumented capture on RSS Formula RSS Supreme / Autodrom Most collected 450 distinct increasing shared-memory physics packet IDs and 7,398 valid UDP packets. Shared-memory RPM as Int32 (offset 20) averaged 7,085.618 RPM; UDP RPM averaged 7,044.348 RPM; mean absolute difference was 51.528 RPM (maximum 1,100.343). Reinterpreting the same shared-memory bytes as float yielded 0.000 throughout and a mean difference of 7,087.485 RPM. This supports Int32 as the correct shared-memory representation and indicates the earlier large mismatch was due to comparison/pairing logic.

The previous timing statistic was not a true network arrival measurement: it timestamped packet processing after dequeue, while the shared-memory snapshot had already been taken. The combined probe has been revised to drain UDP first and refresh shared memory before comparing. One short confirmation capture is needed to validate the corrected pairing path; no additional extended driving session is requested.


### Corrected RPM pairing confirmation — completed

A 60-second read-only capture with the revised UDP-first/shared-memory-refresh sequence collected 462 distinct increasing shared-memory physics packet IDs and 7,436 valid UDP packets, with no malformed packets. Shared-memory RPM as Int32 averaged 7,272.078 RPM; UDP RPM averaged 7,254.026 RPM. Mean absolute difference was 55.462 RPM (maximum 872.432). The same bytes interpreted as float remained 0.000 throughout. Mean absolute differences were 0.319 km/h for speed, 0.004 for throttle and 0.002 for brake; 5 gear mismatches occurred across 462 pairs.

**Result:** PASS for the shared-memory RPM Int32 representation and preliminary cross-source agreement on this AC2014 build/car/session. The prior multi-thousand-RPM discrepancy is no longer reproduced with the corrected pairing path. The observed mean difference is not a universal accuracy guarantee; instantaneous outliers and asynchronous, non-atomic sampling remain limitations.

The probe collected about 7.7 shared-memory samples per second despite its nominal 100 ms target. UDP inter-arrival averaged 8.05 ms. The reported 10.602–66.602 ms timing statistic is a host-side processing/order measure, not a simulator timestamp or definitive packet-age measurement. Acquisition cadence and timestamp semantics remain an M1 design consideration. No further repeat capture is required solely for RPM representation.


### M1 technical closure register — current direction

The corrected RPM pairing result closes the shared-memory RPM representation question for the tested AC2014 build: Int32 at offset 20, with 55.462 RPM mean absolute cross-source difference in the latest 60-second capture. Five gear mismatches and occasional instantaneous RPM/speed differences remain expected comparison limitations because UDP and shared memory are not atomic.

M1 is not complete. The remaining closure work is consolidated in the M1 closure register in docs/m1-technical-investigation.md and the Current evidence and remaining validation register in docs/ac2014-telemetry-channel-matrix.md. Highest-priority items are:
1. Fix and benchmark the combined probe's actual sampling cadence (~7.7 Hz observed against a 10 Hz target).
2. Validate UDP loss/reordering/reconnect and simulator session lifecycle.
3. Resolve or explicitly retain as raw-only the steering, dynamics coordinate conventions, tyre units/scales, wear semantics and state-flag encodings.
4. Finish representative vehicle/setup and offline telemetry format feasibility.
5. Complete Windows 10/11 and no-CSP compatibility evidence, architecture decision record, canonical data model, IPC/security/performance plan and implementation backlog.

No additional capture is requested in this status note. First improve the diagnostic tools and define a compact multi-purpose test matrix so each subsequent session answers several specific questions without redundant driving.


### Combined probe fixed-rate scheduler — validated

The combined probe was corrected so the configured sample interval is a monotonic-clock, fixed start-to-start deadline rather than a sleep added after processing. It now reports actual sample intervals, iteration processing time, missed schedule slots and maximum UDP drain batch. Commit: `39b201734f4128b0cf46fb93dd1e727453f38c07`.

Validation completed: 600 samples in 60 seconds, 100.01 ms mean interval and zero missed scheduler slots. This is a probe polling rate, not the simulator's internal physics update rate. No repeat cadence or RPM capture is required.


### Combined probe scheduler — validated

The corrected monotonic fixed-rate scheduler passed a 60-second validation on RSS Formula RSS Supreme / Autodrom Most: 600 shared-memory samples / 600 distinct increasing physics packet IDs; requested 100 ms interval; observed 90.63–111.36 ms, mean 100.01 ms; zero missed deadline slots. Processing time was 9.83–78.74 ms (mean 19.47 ms), and the UDP drain batch peaked at 19 packets. The probe parsed 7,645 valid UDP RTCarInfo packets with no malformed or other packets; UDP inter-arrival averaged 7.83 ms.

Cross-source mean absolute differences in this capture: speed 0.114 km/h, throttle 0.002, brake 0.001 and RPM 25.837; 3 gear mismatches / 600 pairs. Host receive-processing to shared-snapshot interval averaged 1.030 ms; this is not a simulator timestamp or definitive packet-age measure.

**Result:** PASS for the 10 Hz polling scheduler on the tested machine/session. No further capture is needed solely for scheduler validation. This is the probe's polling rate, not AC's internal physics update rate or a universal performance guarantee.


### On-track validation status

The unified 180-second capture is complete. No further on-track testing is planned for M1. The earlier focused dynamics-probe and unified-run instructions above are historical; the final run and stop decision below supersede them.

## Unified on-track validation — completed

Run 1 completed: 180 seconds on RSS Formula RSS Supreme / Autodrom Most. The driver reported one crash and gravel contact.

Key results:
- 6,486 shared-memory samples, all with distinct increasing physics packet IDs.
- UDP stream: 22,129 valid packets, zero malformed/other packets, no observed receive gap >250 ms.
- UDP/shared-memory mean absolute differences: speed 0.107 km/h, throttle 0.002, brake 0.001, RPM 17.276; 25 gear mismatches across 6,150 asynchronous pairs.
- Heading-rate/local-yaw relationship r=-0.984; velocity-derived lateral acceleration/accG X r=0.977; steering/local-yaw r=-0.661; longitudinal acceleration/accG Z r=0.632.
- 'TyresOut' reached 4; wheel-slip W2 had an implausible extreme outlier. The reported gravel/crash may contribute to transients, but the aggregate probe cannot identify exact incident timing.
- The unified probe did **not** sustain its 50 Hz target: 27.75 ms mean interval, 2,514 missed slots. The earlier 10 Hz scheduler validation remains a separate pass.

**On-track stop decision:** M1's planned on-track capture is complete. No second drive is requested. The 50 Hz overhead, outlier filtering, event detection and reconnect handling are software/architecture tasks, not reasons to consume another driving session. Keep uncertain channels raw-only.


## M1 vehicle and telemetry format feasibility — closed

[Issue #5](https://github.com/P1K5UP/ApexFoundry/issues/5) is complete. The [feasibility report](ac2014-vehicle-and-telemetry-format-feasibility.md) now defines the first-release boundary: read-only parsing of accessible unpacked vehicle data (controlled INI/text-LUT subset), separate read-only setup-definition and saved-setup schemas, generic CSV as the first offline import target, and explicit deferral of packed ACD decoding and MoTeC LD import. Unknown, missing and unsupported data must remain distinct and must not silently enter calculations.

This closes M1 feasibility and scope definition only. Representative lawful vehicle/setup/CSV fixtures remain required before corresponding parsers/import profiles can be declared implemented or supported. No further simulator capture is needed.


## M1 investigation update — vehicle and offline telemetry feasibility

Added [AC2014 vehicle, setup and telemetry format feasibility](ac2014-vehicle-and-telemetry-format-feasibility.md).

Current recommendations:
- Prioritise read-only parsing of unpacked car `data/` directories.
- Keep packed `data.acd` decoding optional and unresolved pending legal/licensing review; do not make third-party GPL-2.0 tooling a default dependency.
- Treat car `data/setup.ini` definitions separately from the user's saved setup `.ini` files.
- Prioritise generic CSV as the first offline telemetry import candidate; validate actual logger samples before promising support.
- Keep MoTeC `.ld` as a candidate pending a real ACTI/Telemetrick sample.
- Retain shared memory and UDP as complementary live sources.
- Do not collect driver-name fields by default; they are not needed for the initial engineering workflow.

No implementation or further on-track testing is requested. Remaining M1 work is desk research, architecture/data-model/verification decisions, legal and license boundary definition, and the implementation backlog. Any file-format support remains provisional until representative files are inspected and tested.


## M1 architecture and data-model drafts

Added:
- [Draft system architecture proposal](m1-architecture-proposal.md)
- [Canonical data model specification](m1-data-model-specification.md)

The proposed design separates simulator adapters, capture coordination/raw recording, normalization and quality checks, a shared engineering core, local project storage, desktop UI and browser UI. Shared memory and UDP remain independent, complementary acquisition sources. Capture is isolated from analysis/UI work; the browser can review imported projects without the local companion, while live access requires a local service.

The data model specifies immutable raw observations, provenance, explicit units and timestamps, capability/quality states, session/lap/sector relationships, setup definitions versus setup snapshots, and separate measured/inferred/recommended outputs.

**Not yet selected:** implementation language, desktop framework, process layout, IPC, database/file format, exact production sampling cadence, or final first-release channel whitelist. These require a comparative technical decision and user review. No implementation has started.


## M1 technology comparison

Added [technology options and benchmark plan](m1-technology-options-and-benchmark-plan.md).

The preliminary recommendation is a UI-independent JavaScript engineering core shared by browser and desktop WebView, with a separate native local companion responsible for simulator access and durable capture. C# is the first native-companion benchmark candidate; C++ is the performance comparison; Python remains suitable for diagnostic tools and data exploration. A native shared core/WebAssembly build remains a fallback if JavaScript benchmarks fail real workloads.

A hybrid storage design (transactional metadata/indexes plus append-only raw capture segments) is the leading candidate, subject to measured comparison. A .NET desktop host with reusable web UI is the first packaging candidate. No implementation language, shell, IPC or storage format has been approved. Benchmarking can begin with deterministic replay and synthetic workloads; it does not require another driving session.


## M1 verification and implementation planning

Added:
- [Verification and acceptance plan](m1-verification-and-acceptance-plan.md)
- [Proposed implementation backlog](m1-implementation-backlog.md)

The verification plan maps the current evidence and open gates across parsers, live adapters, lifecycle, imports, storage, performance, Windows compatibility, security, privacy and licensing. It records that Windows 11 validation and representative real logger samples remain pending. It also confirms no additional on-track capture is currently required.

The backlog translates approved requirements into proposed work packages for M2–M6 and cross-cutting release gates. These are planning identifiers, not GitHub issues yet. Detailed issues should be created when M1 is approved and each task is ready to start.


## Architecture direction formalised

[ADR-0001 — Shared Engineering Core and Local-First Architecture](decisions/ADR-0001-shared-core-local-first.md) records the already-approved product direction: one shared engineering core, first-class desktop application, browser interface, local simulator companion and local-first data handling. It deliberately does not choose the programming language, desktop shell, IPC protocol, database or production sampling cadence; those remain M1 technical decisions.


## M1 technology decision assessment

Added [M1 Technology Decision Assessment](m1-technology-decision-assessment.md). The leading recommendation is now Tauri 2 + a separate Rust local companion + shared TypeScript engineering core + SQLite-first local storage + Windows named-pipe IPC. The browser interface remains static/offline for the first release; live simulator capture is a desktop workflow. This recommendation replaces the earlier C#-first preference, based partly on the current .NET 10 Windows 10 support matrix. It is not yet approved: a disposable prototype and project-owner review are still required.

**Windows support note:** Windows 10 reached end of general support on 14 October 2025. ApexFoundry can target compatibility with Windows 10 22H2, but cannot make an unsupported OS secure. Windows 11 should be the primary supported platform; Windows 10 support needs an explicit caveat and version boundary.


## M1 prototype plan

Added [Disposable Technology Prototype Plan](m1-disposable-prototype-plan.md). It defines the minimum proof needed to accept or reject the proposed stack: Tauri/WebView2 shell, independent Rust companion, read-only shared-memory/UDP adapters, named-pipe IPC with explicit logon-SID ACL, SQLite capture/recovery, TypeScript desktop/browser parity, security tests and Windows 10 22H2/Windows 11 validation. The prototype uses deterministic replay and synthetic load; it does not require another driving session. It is not product implementation and remains subject to M1 approval.


## Rust-first prototype direction approved

The project owner approved the Rust-first direction for the disposable M1 prototype, prioritizing efficient live-session monitoring. The revised proposal puts simulator acquisition, data processing, vehicle/setup parsing, engineering calculations, optimization and storage access in Rust. The same UI-independent Rust core will be tested as a native desktop build and a WebAssembly browser build. TypeScript is primarily the UI/presentation layer. This is approval to test the direction, not final technology approval or authorization to begin full product implementation.


## Vehicle and telemetry format feasibility — M1 decision recorded

The M1 feasibility workstream is complete and its scope is fixed in [the format feasibility report](ac2014-vehicle-and-telemetry-format-feasibility.md).

- **Vehicle data:** first-release target is read-only parsing of accessible unpacked `data/` directories, limited to recognised INI and text-LUT structures. Capability reporting is mandatory; no universal mod compatibility claim.
- **Packed archives:** detect `data.acd`, but do not decode, extract, modify or repack it in the first release.
- **Setups:** parse car `data/setup.ini` definitions separately from user-saved setup `.ini` snapshots; read-only, no automatic game-folder write-back.
- **Offline telemetry:** generic CSV is the first import target, with explicit profiles, mapping preview and unit/timebase checks. No generic CSV schema is assumed.
- **MoTeC:** defer `.ld` until a real AC-generated sample and implementation/license validation are available.
- **Live acquisition:** shared memory and UDP remain complementary; see the AC2014 telemetry channel matrix.

Issue #5 is closed as completed. Real sample fixtures are carried into M3/M5 implementation acceptance criteria; they are not being misrepresented as already tested parser compatibility. No more driving tests are required for this workstream.


## M1 Rust acquisition prototype — first successful Windows run

The corrected native Rust spike was verified for 30 seconds against AC2014 on the Windows 10 development machine: 3,001 shared-memory samples at 100.0 Hz, no missed schedule slots or non-increasing packet IDs, 3,455 valid UDP RTCarInfo packets, no malformed packets, and no bounded-queue overflows. Both acquisition paths operated concurrently. This supports the Rust-first native acquisition direction for the tested environment; reconnect recovery, packet-loss guarantees, atomic snapshots and Windows 11 compatibility remain unverified. The spike is not production code. See the [disposable prototype plan](m1-disposable-prototype-plan.md) and [Rust prototype README](../prototypes/rust-core/README.md).


## P1 companion named-pipe smoke test — first Windows pass

The owner built and ran the release companion service and smoke client in separate terminals on Windows 10. The client received a READY health response (protocol v1, companion 0.1.0), confirmed simulator disconnected and capture inactive, received NotImplemented for capture start/stop, and completed an acknowledged shutdown. The service acknowledged shutdown and exited. This passes the same-logon-session happy-path transport smoke test only. Cross-logon/local-user denial, practical remote-client rejection, malformed/slow-client resilience, process supervision and Tauri integration remain open. See [the disposable prototype plan](m1-disposable-prototype-plan.md) and [IPC protocol](m1-companion-ipc-protocol.md).


## P1 malformed IPC client recovery — pass

The owner sent a deliberately invalid zero-length frame prefix using `companion-malformed-client`. The service logged the invalid frame length and continued running. A subsequent valid smoke client completed the full health/session/capture-status/shutdown exchange, after which the service acknowledged shutdown and exited. This passes the tested malformed-connection isolation/recovery scenario; slow-client/flood resilience and cross-logon/remote access denial remain unverified.


## P1 Tauri companion supervision — implementation committed, verification pending

The disposable desktop host now has typed companion start/status/shutdown commands, direct child-process launch (no shell), protocol-v1 health/version handshake, process-exit detection on status refresh, bounded graceful shutdown with forced termination fallback, and host-exit cleanup. The prototype frontend polls health every three seconds. Development executable resolution is documented; packaged resource handling is not implemented. This code has been committed to `m1/rust-core-prototype` but has not yet been built or run by the owner. The next verification is one consolidated lifecycle test: build companion, run desktop, start/check/stop/restart, close desktop with companion active, confirm process exit, then relaunch. Cross-logon ACL denial remains unverified and is explicitly not a pass. No simulator capture or product UI implementation is included.


## P1 Tauri companion supervision — initial owner verification

The owner successfully launched the Tauri desktop host, confirmed the frontend rendered, started the companion through the UI and stopped it without an apparent error. This is an initial partial pass for interactive process launch/stop on the Windows 10 development machine. The owner subsequently confirmed stop/restart works and that normal desktop exit leaves no companion-service process. The basic Windows 10 normal-operation lifecycle gate now passes; abrupt host-crash cleanup remains unverified. Non-fatal Windows file-watcher EBUSY warnings appeared for locked generated build artifacts; Cargo nevertheless completed and launched the desktop executable. Cross-logon ACL denial, slow-client/flood resilience, remote-client rejection, crash-orphan behaviour, Windows 11 and packaged install remain open. See [the disposable prototype plan](m1-disposable-prototype-plan.md).


The owner also closed the desktop normally while the companion was running and confirmed `Get-Process companion-service -ErrorAction SilentlyContinue` returned no process. Normal host-exit companion cleanup therefore passes on the tested Windows 10 machine. Abrupt host-crash cleanup remains unverified.


## P1 Tauri companion lifecycle — basic Windows 10 pass

The owner confirmed companion start, stop, restart, and normal desktop-exit cleanup. After closing the desktop while the companion was active, `Get-Process companion-service -ErrorAction SilentlyContinue` returned no process. This closes the basic supervised lifecycle check on the tested Windows 10 machine. Abrupt host-crash cleanup and the separately documented IPC security/resilience tests remain open.

## Next M1 prototype gate — live acquisition in companion

Next, integrate the proven read-only AC2014 shared-memory and UDP readers into the long-running companion. Implement start/stop/status over the existing typed IPC, bounded acquisition workers/queues, monotonic receive/read timestamps, explicit source-health/error reporting and clean stop/restart. The first gate is in-memory only; durable telemetry storage, crash recovery and production recording semantics are separate subsequent gates. No simulator writes, cloud services or automatic capture resumption.


## M1 companion live acquisition — implementation pending Windows verification

The companion service now has an in-memory read-only capture controller. Explicit IPC start launches independent workers for the AC2014 physics shared-memory mapping and local UDP remote telemetry; status reports source states, aggregate counters, latest raw physics values and timestamps relative to a shared monotonic capture start; stop and shutdown join the workers. The updated smoke client exercises start/status/stop/restart. No telemetry is persisted and no simulator memory is written. The owner has now passed the native Windows active-session smoke test: both physics and UDP sources reached active state, counters advanced, and stop/restart/shutdown succeeded. UI capture controls and durable storage are not yet implemented. Track in [issue #6](https://github.com/P1K5UP/ApexFoundry/issues/6).


## M1 companion live AC acquisition — initial Windows 10 smoke test passed

With Assetto Corsa 2014 in an active session, the owner ran the companion smoke client. Both sources reported active (`physics=2`, `UDP=2`); the status snapshot showed 201 physics samples and 310 valid UDP packets. Capture stop, restart with a new capture ID, second stop, and orderly service shutdown all succeeded. This is an initial short-duration in-memory acquisition pass, not a sustained-load, zero-loss, or all-channel validation. No telemetry payloads were persisted and no simulator memory was written. Next: wire capture controls and source-health/counter display into the Tauri desktop host, then design a bounded durable recording pipeline as a separate gate. Windows 11, packaged installation, abrupt host crash recovery and IPC security denial tests remain open.


## M1 Tauri live acquisition UI — implementation pending owner verification

The desktop host now exposes typed capture start/status/stop commands and the frontend includes a Live acquisition panel showing independent physics/UDP source health, sample/packet counters, missed polling slots and latest raw speed/RPM/throttle/brake/gear values. The panel is backed by the companion's in-memory acquisition controller and refreshes status periodically. The owner must build and test this integration on Windows 10 with AC2014 active. It remains a prototype: latest-value display only, no telemetry history, no durable recording and no final race-engineer workstation UI. See [desktop shell verification instructions](../prototypes/desktop-shell/README.md).


## M1 SQLite storage feasibility — initial Windows benchmark passed

The owner generated and committed the Rust core dependency lockfile (`989abf8`). On the Windows 10 development machine, the native unit tests, optimized native build, and WebAssembly release build passed. The opt-in native SQLite benchmark then committed all 250,000 synthetic samples in 250 batches of 1,000, completed 250 indexed read queries between batches, reported 192,786 samples/second over 1.297 seconds, produced a 20,623,360-byte database after WAL checkpoint, and returned `integrity_check: ok`.

This is an encouraging initial feasibility result, not an SQLite acceptance decision. The read queries are interleaved between write batches rather than sustained concurrently; workload is one synthetic channel. Sustained reader/writer concurrency, repeated and representative multi-channel workloads, memory and queue/backpressure measurements, forced termination/recovery, corruption and disk-full behaviour, dependency/license inventory, and agreed thresholds remain open. Track in [issue #8](https://github.com/P1K5UP/ApexFoundry/issues/8).


## M1 closure position (2026-12-02)

Completed feasibility evidence is not being treated as production implementation. M1 may close only after the owner approves the canonical logical data contract and the remaining architecture risks are either verified or explicitly accepted as tracked M2/M10 gates with named acceptance criteria. The current blockers are:

1. [Issue #9](https://github.com/P1K5UP/ApexFoundry/issues/9): IPC security/resilience test disposition; do not claim unverified ACL/remote/slow-client/flood/crash properties.
2. Dependency and transitive-license inventory for Rust, SQLite/rusqlite, Tauri, WebView2/build tooling and frontend packages.
3. Evidence-derived provisional capture/storage thresholds and explicit limits; no arbitrary performance guarantees.
4. Packaging/WebView2 runtime feasibility and a concrete Windows 11 verification route. Windows 10 development testing alone does not establish Windows 11 support.
5. Canonical logical model approval, storage/serialization boundaries, and requirement-to-design-to-test traceability.
6. M1 implementation backlog and exit review, including explicit carry-forward of unresolved release safeguards.

No new simulator driving is required for these closure activities. Use source review, synthetic/replayed tests, dependency metadata and documented risk decisions.
