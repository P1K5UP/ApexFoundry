# ApexFoundry Requirements

This document defines the functional and quality requirements for the product. Requirement identifiers are used to connect product behaviour to design, implementation, and verification.

## Vehicle data

| ID | Requirement | Priority |
|---|---|---|
| VEH-001 | Read supported original Assetto Corsa (2014) vehicle configuration and setup data. | Must |
| VEH-002 | Build a capability profile for each vehicle from the data actually available. | Must |
| VEH-003 | Support Kunos and modded cars where formats and permissions allow. | Must |
| VEH-004 | Identify missing, malformed, unsupported, or ambiguous parameters. | Must |
| VEH-005 | Preserve source, units, and parsing confidence for vehicle values. | Must |
| VEH-006 | Never modify original vehicle physics files. | Must |

## Telemetry and session data

| ID | Requirement | Priority |
|---|---|---|
| TEL-001 | Import supported telemetry files for offline analysis. | Should |
| TEL-002 | Investigate live telemetry acquisition from an active Assetto Corsa session. | Must |
| TEL-003 | Detect available channels and describe unavailable channels. | Must |
| TEL-004 | Preserve timestamps, units, sampling characteristics, and data provenance. | Must |
| TEL-005 | Synchronize channels for analysis by time and, where possible, track distance. | Should |
| TEL-006 | Capture useful session context where available, including car, track, session, lap, conditions, and stint information. | Should |
| TEL-007 | Keep recorded telemetry local by default. | Must |
| TEL-008 | Measure the companion's performance overhead and data-capture reliability. | Must |
| TEL-009 | Provide a user-configurable session-recording start mode: automatic, manual, or prompt; automatic is the initial default. | Must |
| TEL-010 | Capture and preserve all useful telemetry channels exposed through supported, permitted interfaces, using a capability-aware channel catalogue rather than assuming every car or session exposes every channel. | Must |
| TEL-011 | Preserve source samples separately from derived or calculated values, and identify any filtering, resampling, interpolation, or transformation applied during analysis. | Must |
| TEL-012 | Record detected active driving sessions/stints as complete as the supported interfaces permit, preserving session boundaries, interruptions, reconnects, and recording state where detectable; clearly identify partial or interrupted recordings. | Initial release target |

## Circuit and performance analysis

| ID | Requirement | Priority |
|---|---|---|
| CIR-001 | Represent a lap and circuit using available positional and track data. | Should |
| CIR-002 | Visualize recorded racing line and distinguish it from estimated or validated reference lines. | Should |
| CIR-003 | Visualize speed, braking, throttle, steering, and performance deltas where channels permit. | Should |
| CIR-004 | Support lap, sector, and corner comparisons. | Must |
| CIR-005 | Account for differing conditions and invalid comparison segments where data permits. | Should |

## Offline session analysis

| ID | Requirement | Priority |
|---|---|---|
| ANA-001 | Provide a session overview showing recorded laps, lap and sector times, available session conditions, and useful reference laps. | Initial release target |
| ANA-002 | Allow users to compare any two or more selected laps where the recorded data supports comparison. | Initial release target |
| ANA-003 | Provide automatic comparison against the session's best valid lap as the default reference where a suitable best lap exists. | Initial release target |
| ANA-004 | Allow the user to change the comparison reference and select specific laps rather than being limited to the automatic reference. | Initial release target |
| ANA-005 | Provide progressively deeper analysis, from session summary to synchronized telemetry traces and channel/corner exploration, without overwhelming the default view. | Initial release target |
| ANA-006 | Clearly identify unavailable channels, invalid laps, incomplete samples, and comparison limitations rather than implying unsupported precision. | Must |
| ANA-007 | Use track-distance alignment as the primary basis for lap and telemetry comparison when reliable track-position data is available, while retaining time-based alignment and analysis. | Initial release target |
| ANA-008 | Identify specific circuit locations and driving phases where measurable performance is lost or differs between laps, using available telemetry and clearly stated comparison assumptions. | Initial release target |
| ANA-009 | Explain potential causes and improvement opportunities at identified weakness points, distinguishing measured observations, inferred explanations, and recommendations. | Future |
| ANA-010 | Quantify performance differences where the underlying data supports it, and communicate uncertainty, data quality, and confidence rather than presenting unsupported precision. | Must |
| ANA-011 | Allow simple summaries and progressively detailed engineering views of the same analysis, including synchronized traces and relevant channel/corner context. | Initial release target |
| ANA-012 | Assess and disclose relevant differences in comparison conditions, including fuel, tyre state, weather, track temperature/state, traffic, setup, and track evolution where data is available. | Must |
| ANA-013 | Adjust comparison confidence and flag or exclude materially non-comparable laps or segments when condition differences or data quality make a reliable comparison impossible. | Must |
| ANA-014 | Analyse braking, corner entry, minimum speed/apex, mid-corner, corner exit, acceleration, gear changes/power delivery, and tyre/vehicle-state influences where relevant reliable channels are available; identify unsupported areas explicitly. | Initial release target |
| ANA-015 | In the first usable release, prioritize measured differences, visual comparisons, and straightforward evidence-backed observations; do not present unsupported causal diagnoses or automated improvement prescriptions as established facts. | Initial release target |
| ANA-016 | Progressively develop deeper automated diagnoses and testable improvement recommendations, explicitly separating confirmed measurements, likely explanations, possible explanations, and unknowns, and identifying evidence and validation needed. | Future |

### Comparison validity and condition context
Lap and segment comparisons must consider relevant conditions when data is available, including fuel load, tyre state, weather, track temperature and state, traffic, setup configuration, and track evolution. The system should distinguish known differences, unknown conditions, and assumptions. It must not silently treat materially different runs as equivalent. Where differences or missing context undermine reliability, it should flag the comparison, reduce its confidence, or exclude affected laps/segments from a particular analysis with an explanation. The absence of a channel must not be interpreted as proof that a condition was unchanged.

## Setup engineering

| ID | Requirement | Priority |
|---|---|---|
| SET-001 | Analyse setup parameters that are actually available for the selected car. | Must |
| SET-002 | Explain the expected effect and assumptions behind each proposed adjustment. | Must |
| SET-003 | Generate candidate setup changes subject to vehicle-specific constraints. | Should |
| SET-004 | Compare baseline and changed setups using repeatable simulator tests. | Must |
| SET-005 | Distinguish model predictions from measured simulator outcomes. | Must |
| SET-006 | Never guarantee a lap-time improvement. | Must |

## Initial usable release scope

The first usable release is planned to include a focused offline engineering workflow and basic live original Assetto Corsa (2014) session monitoring. The following existing requirements form the initial scope baseline; detailed acceptance tests and channel-level availability will be defined during M0/M1 review.

- Vehicle data: VEH-001, VEH-002, VEH-004, VEH-005.
- Offline telemetry: TEL-001, TEL-003, TEL-004, TEL-005, TEL-007.
- Basic live acquisition and recording: TEL-002, TEL-006, TEL-008, TEL-009, TEL-010, TEL-011, TEL-012.
- Lap and sector review: CIR-004, with CIR-003 where the imported or live channels support it.
- Setup and vehicle context: SET-001 and comparison of baseline versus changed configurations where the available data supports it.
- Shared application foundation: PLT-001 through PLT-005.
- Basic live companion: CMP-001, CMP-002, and a limited form of CMP-003.

The initial live display is limited to verified available session and vehicle measurements. It must not imply that unavailable data is present. Recording must preserve timestamps, units, provenance, and local-first storage. The recorder should retain all useful channels exposed by the supported interface, not only channels currently shown on screen. Channel availability may vary by vehicle, session, simulator version, and optional extension. Original samples must remain distinguishable from derived or transformed data. The initial recording mode defaults to automatic session recording when driving is detected; users must be able to change the mode to manual start or a prompt before recording. Exact detection conditions and safeguards will be defined and tested during M1.

Advanced optimization, automated setup recommendations, calibrated driver-acclimatization scores, predictive engineering, and sophisticated live alerts are explicitly outside the first usable release.

## Driver acclimatization and test repeatability

| ID | Requirement | Priority |
|---|---|---|
| DRI-001 | Develop a driver-acclimatization measure based on observed circuit-driving evidence. | Future |
| DRI-002 | Evaluate line, braking, speed, throttle, and corner-execution consistency where data is available. | Future |
| DRI-003 | Keep circuit familiarity distinct from test-run repeatability. | Must |
| DRI-004 | Incorporate structured driver feedback without pretending subjective states can be read directly from telemetry. | Future |
| DRI-005 | Account for traffic, fuel, tyres, weather, track evolution, and setup changes when comparing runs where possible. | Future |
| DRI-006 | Explain the evidence and uncertainty behind any familiarity or repeatability score. | Future |

## Live race-engineer companion

| ID | Requirement | Priority |
|---|---|---|
| CMP-001 | Connect locally to a running original Assetto Corsa (2014) session through a supported interface. | Initial release target |
| CMP-002 | Collect useful available session and telemetry data without modifying the game. | Initial release target |
| CMP-003 | Present a basic live view of verified available vehicle and session information. | Initial release target |
| CMP-004 | Compare current laps and sectors with selected references. | Future |
| CMP-005 | Identify trends and present relevant information without distracting the driver. | Future |
| CMP-006 | Distinguish live measurements, inferred values, and recommendations. | Must |
| CMP-007 | Continue to function privately and locally by default. | Must |
| CMP-008 | Provide distinct simple, driver-focused and in-depth engineer views of live session information, with the level of detail selectable without changing what telemetry is captured or retained. | Initial release target |
| CMP-009 | Provide an engineer-workstation layout suitable for a second monitor, alongside a compact view designed for quick reading and minimal driver distraction. | Should |
| CMP-010 | Allow review of completed laps and available session trends while live recording continues, provided analysis does not compromise capture reliability or simulator performance. | Should |

## Platform and interface architecture

| ID | Requirement | Priority |
|---|---|---|
| PLT-001 | Keep core engineering logic independent of any particular user interface. | Must |
| PLT-002 | Plan for a dedicated desktop application, including a live race-engineer experience. | Must |
| PLT-003 | Plan for a browser interface for appropriate analysis and project workflows. | Should |
| PLT-004 | Avoid duplicated business logic between desktop and browser interfaces. | Must |
| PLT-005 | Define clear, testable boundaries between interfaces, the engineering core, and local data acquisition. | Must |

## Privacy, security, and legal

| ID | Requirement | Priority |
|---|---|---|
| LEG-001 | Keep user projects and telemetry local by default. | Must |
| LEG-002 | Do not require an account for the initial product unless a need is justified and approved. | Must |
| LEG-003 | Do not include optional tracking, advertising, analytics, or telemetry upload in the initial product. | Must |
| LEG-004 | Make future sharing or remote processing explicit and user-controlled. | Must |
| LEG-005 | Review third-party software, assets, game data, and mod permissions before use or distribution. | Must |
| LEG-006 | Complete appropriate privacy, security, IP, and legal review before public release. | Must |
| LEG-007 | Do not publish private telemetry, credentials, personal information, or proprietary game/mod files in the public repository. | Must |

## Platform compatibility

| ID | Requirement | Priority |
|---|---|---|
| OPS-007 | Support Windows 10 and Windows 11 for the desktop application and local Assetto Corsa companion, with compatibility verified on both operating systems. | Must |

## Interface and quality

| ID | Requirement | Priority |
|---|---|---|
| UX-001 | Provide light and dark themes using graphite, white, and orange. | Should |
| UX-002 | Follow OS appearance by default and provide an in-app override. | Should |
| UX-003 | Support readable contrast, keyboard interaction, and reduced motion. | Should |
| OPS-001 | Keep the product free to use and minimize recurring costs. | Must |
| OPS-002 | Minimize dependencies and review their maintenance, security, and licenses. | Should |
| OPS-003 | Handle corrupt, incomplete, and unsupported input safely. | Must |
| OPS-004 | Distribute project-owned ApexFoundry software under the documented PolyForm Noncommercial License 1.0.0, permitting only uses within that license. | Must |
| OPS-006 | Require separate permission from the relevant rights holder for commercial purposes involving project-owned software. | Must |
| OPS-005 | Avoid mandatory paid services or infrastructure for core product functionality. | Must |

Requirements marked Future describe intended product capabilities, not implemented functionality. Platform requirements describe the approved product direction; detailed technical design and delivery sequencing remain subject to architecture review.
