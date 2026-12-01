# Product Decision Log

| ID | Date | Area | Current position |
|---|---|---|---|
| DEC-001 | 2026-12-01 | Identity | ApexFoundry is an independent project. |
| DEC-002 | 2026-12-01 | Simulator | Original Assetto Corsa (2014), commonly called AC2014, is the initial target; Assetto Corsa Competizione is not in the initial scope. |
| DEC-003 | 2026-12-01 | Data privacy | Local-first processing and private-by-default storage. |
| DEC-004 | 2026-12-01 | Visual identity | Graphite and white surfaces with orange accent; OS theme default and user override. Exact color tokens remain open. |
| DEC-005 | 2026-12-01 | Cost | Free to use; recurring costs should remain as close to zero as practical. |
| DEC-006 | 2026-12-01 | Product scope | Includes future driver acclimatization, test repeatability, and a live race-engineer companion. |
| DEC-007 | 2026-12-01 | Architecture | Adopt an interface-independent engineering core with desktop and browser interfaces as the intended product direction. Detailed architecture and delivery sequence remain open. |
| DEC-008 | 2026-12-01 | Software license | Adopt PolyForm Noncommercial License 1.0.0 for project-owned software, with the required notice `Copyright 2026 P1K5UP`. Commercial purposes require separate permission. |
| DEC-009 | 2026-12-01 | Project model | ApexFoundry is intended to be free to access and source-available for permitted noncommercial purposes. It is not formally OSI open-source. Contribution governance remains open. |
| DEC-010 | 2026-12-01 | First usable release | Target a combined first release: a useful offline engineering workflow plus basic live Assetto Corsa session monitoring and recording. Keep advanced optimization, driver acclimatization scoring, and sophisticated race-engineer recommendations for later stages. |
| DEC-011 | 2026-12-01 | Operating systems | Windows 10 is the initial development and test environment; Windows 10 and Windows 11 are both intended desktop support targets. Compatibility must be verified on both rather than assumed. |
| DEC-012 | 2026-12-01 | Telemetry recording | Default to automatic recording when driving is detected, while providing a future user setting to choose automatic, manual start, or prompt-before-recording modes. |
| DEC-013 | 2026-12-01 | Telemetry capture scope | Capture and preserve all useful channels exposed through supported and permitted interfaces, using capability detection; do not assume all channels exist for every car or session. Preserve original samples separately from derived data. |
| DEC-014 | 2026-12-01 | Offline analysis workflow | Use a layered session-analysis experience: session overview first, automatic comparison against the best valid lap by default, user-selected lap comparisons also supported, and deeper synchronized telemetry/channel/corner exploration available on demand. |
| DEC-015 | 2026-12-01 | Comparison and weakness analysis | Use track-distance alignment as the primary lap-comparison method when reliable position data exists, retain time-based analysis, and identify specific performance weakness points with evidence, quantified deltas where supported, and clearly separated observations, inferences, and improvement suggestions. |
| DEC-016 | 2026-12-01 | Comparison validity | Evaluate relevant condition differences and data quality before treating laps or segments as comparable. Disclose known and unknown context, lower confidence or flag/exclude materially non-comparable data, and explain the limitation rather than presenting misleading precision. |
| DEC-017 | 2026-12-01 | Driving weakness analysis | Analyse eight driving/vehicle areas where reliable data permits, but make the first usable release focus on measured differences, visual comparisons, and evidence-backed observations. Defer advanced automated diagnoses and improvement recommendations for progressive validation. |
| DEC-018 | 2026-12-01 | Live engineering interface | Preserve comprehensive capability-aware telemetry capture independently of display complexity, and provide both a compact driver-focused view and a detailed engineer-workstation view suitable for a second monitor. |
| DEC-019 | 2026-12-01 | Live-session review | Permit review of completed laps and available trends during an active recording session, provided analysis is isolated or scheduled so it cannot compromise telemetry capture reliability or simulator performance. |

### Simulator target clarification
The initial target is the original Assetto Corsa released in 2014. Assetto Corsa Competizione is not included in the initial simulator target. Support for other simulators would require a separately reviewed scope decision.

## Decision details

### Driver acclimatization and repeatability
The product should assess circuit familiarity and test-run repeatability as separate concepts. Evidence may include line, braking, speed, throttle, corner execution, lap and sector variation, and structured driver feedback. Scoring methodology remains undecided until suitable data and validation methods are established.

### Live companion
The intended desktop application is a first-class part of the product, with a live race-engineer view for active Assetto Corsa sessions. It should collect useful data through supported and permitted local interfaces. The exact channels, protocol, sampling, display, and alert behaviour depend on technical investigation and simulator data access.

### Shared engineering core and multiple interfaces
ApexFoundry will be designed around a shared, interface-independent engineering core. A desktop application is intended to provide the dedicated live-session experience. A browser interface is also intended for suitable engineering workflows such as telemetry review, setup analysis, comparisons, reports, and project management. The exact split of features, communication boundaries, packaging, and release sequence are not yet decided. This direction does not authorize building two duplicated implementations.

### Windows compatibility
Windows 10 is the initial development and hands-on test environment. Windows 10 and Windows 11 are both intended supported desktop operating systems. Compatibility must be tested on each OS, including the simulator connection, desktop packaging, permissions, data storage, and update behaviour where applicable. Minimum supported Windows builds remain to be established during M1.

### First usable release scope
The first usable release will combine a focused offline engineering workflow with basic live Assetto Corsa session monitoring. The offline side should support importing vehicle/setup information and telemetry, reviewing laps and sectors, and comparing driving data. The live side should establish a reliable local connection, display a basic set of available session and vehicle measurements, and record sessions for later analysis. Both should use the shared engineering core and local-first data handling.

This is a scope direction, not a promise that every data channel or workflow will be available. Exact acceptance criteria and feasibility depend on M1 investigation and testing. Advanced setup optimization, calibrated driver-acclimatization scoring, predictive engineering, and sophisticated live alerts/recommendations are deliberately deferred.

### Offline session analysis and lap comparison
The offline workflow should begin with a readable session overview, then make lap and sector performance easy to compare. By default, ApexFoundry should compare against the session's best valid lap when a suitable reference exists. Users must also be able to select any laps they want to compare; the automatic reference must never restrict manual investigation. Deeper synchronized telemetry traces and channel/corner exploration should be available progressively, rather than presenting every channel in an overwhelming default dashboard. The interface must communicate missing data, invalid laps, and comparison limitations honestly. The detailed interaction design and measurable acceptance tests remain to be defined.

### Comparison alignment and performance weakness analysis
Lap comparisons should use track-distance alignment as the primary method when reliable track-position data is available, so telemetry can be compared at equivalent circuit locations. Time-based alignment and views must also remain available because elapsed time is meaningful for event timing and temporal behaviour. The system must handle unreliable or missing position data explicitly and must not imply precise spatial alignment where the source data cannot support it.

Analysis should identify specific locations or driving phases where performance differs, quantify time or channel deltas where the data supports reliable measurement, and explain potential causes and improvement opportunities. It must distinguish direct measurements from inferred explanations and recommendations, disclose relevant assumptions and uncertainty, and avoid presenting speculative diagnoses as facts. Simple summaries and deeper engineering investigation should be views of the same underlying evidence.




### Reviewing a session while recording
The live engineer workstation should allow users to inspect completed laps and available session trends while the recorder continues capturing the active session. Recording reliability and low simulator overhead take priority: analysis must not block, delay, or silently drop source telemetry. The technical design should isolate or appropriately schedule analysis work, expose recording health, and make any data gaps visible. The exact live-analysis features and performance limits will be established through M1 investigation and testing.

### Comprehensive capture and layered live views
ApexFoundry should collect and preserve as much useful data as supported, permitted interfaces reliably expose, subject to capability detection, data quality, privacy, and performance constraints. The amount of data captured must not be reduced merely because the user chooses a simpler display. Users should be able to move between a compact, easy-to-read driver-focused view and a detailed engineer-workstation view without changing the underlying recording scope. The detailed workstation should be suitable for use on a second monitor; the compact view should prioritize glanceable information and minimizing driver distraction. Exact layouts, displayed channels, and interaction behaviour remain subject to usability testing and M1 architecture work.

### Evidence-led driving weakness analysis
The analysis scope covers braking and brake release, corner entry, minimum speed/apex, mid-corner behaviour, corner exit and throttle application, acceleration/straight-line performance, gear changes and power delivery, and tyre/vehicle-state influences. Each area is capability-aware: it is analysed only where relevant, reliable channels and context exist, and unsupported areas are identified rather than guessed.

For the first usable release, prioritize measured differences, visual comparisons, and straightforward observations directly supported by telemetry. A measured difference must not be presented as proof of its cause. More advanced diagnosis and testable improvement recommendations will be developed progressively as the underlying models and interpretations can be validated. Later analysis should distinguish confirmed measurements, likely explanations, possible explanations, and unknowns, explain its evidence and uncertainty, and describe how a proposed change could be tested. The driver or engineer remains in control; recommendations do not automatically change a setup or prescribe a driving action.

### Comparison validity and condition context
Before presenting a lap or segment comparison as meaningful, ApexFoundry should evaluate relevant context where available: fuel load, tyre state, weather, track temperature and state, traffic, setup configuration, and track evolution. The system must distinguish known conditions, unknown conditions, and assumptions; missing data is not evidence that conditions were equal. Material differences or insufficient context should lower confidence, trigger a clear warning, or cause the affected comparison to be excluded from a particular analysis, with the reason explained. The aim is trustworthy engineering evidence, not a superficially precise result.

### Telemetry recording behaviour
The intended default is automatic recording once ApexFoundry reliably detects that the user is driving in an active Assetto Corsa session. A user preference must allow switching among automatic recording, manual start, and prompt-before-recording. The exact driving-detection conditions, transition handling, and safeguards against unintended or duplicate recordings must be established through M1 investigation and testing. Recording remains local by default.

### Telemetry capture scope
The recorder should capture all useful telemetry channels exposed through supported and permitted interfaces, rather than restricting capture to the initial dashboard. This is capability-aware: channel availability can vary by car, session, simulator build, and optional extension. The application must catalogue what is available, identify missing or unsupported channels, and preserve timestamps, units, sampling characteristics, and provenance. Original samples must remain distinguishable from derived, filtered, resampled, or interpolated values. Optional CSP-specific channels may be supported where technically and legally appropriate, but CSP must not become a mandatory dependency. The exact channel list and sampling strategy require M1 interface investigation and measurement.

### Free, source-available noncommercial project
The project is intended to be free to access and use for purposes permitted by PolyForm Noncommercial License 1.0.0. The license permits noncommercial use, modification, and redistribution subject to its terms, but does not permit commercial purposes without separate permission from the relevant rights holder. ApexFoundry is therefore source-available, not formally OSI open-source. The license covers only project-owned material expressly offered under it; third-party components and assets retain their own terms. Contribution governance and ownership records remain to be established.

Changes to these positions must be recorded with their rationale and impact on requirements and architecture.


## ADR-0001 — Shared engineering core and local-first architecture

Accepted at the product/architecture-direction level on 2026-12-01. ApexFoundry will have one interface-independent engineering core, a first-class desktop application, a browser interface for appropriate offline workflows, and a local companion for simulator access and durable capture. User data remains local by default. Programming language, desktop shell, IPC, storage format and sampling cadence remain open for separate M1 decisions.

Record: [ADR-0001](decisions/ADR-0001-shared-core-local-first.md)
