# ApexFoundry — Product Definition

## Purpose and mission

ApexFoundry is a free-to-access, source-available racing-simulator engineering platform intended to make professional-grade racing engineering tools accessible for permitted noncommercial use.

The initial simulator target is the original Assetto Corsa (2014), commonly called AC2014. Assetto Corsa Competizione is not included in the initial scope. The platform is intended to analyse the relationship between vehicle setup, vehicle behaviour, circuit characteristics, and driver performance.

ApexFoundry is independent. It is not affiliated with or endorsed by the developers or publishers of Assetto Corsa.

## Product areas

### Vehicle intelligence
A vehicle data system reads available configuration and setup information and builds a capability profile for each car. Parameters are not assumed to exist universally. The system records units, source, parsing status, and limitations. Original physics files are treated as source data and are not modified.

### Circuit intelligence
Circuit analysis represents the route and the driver's progress around it. Planned visualizations include recorded racing line, speed, braking, throttle, steering, sector boundaries, and lap deltas. Recorded driver paths, estimated reference paths, and validated optimized paths must be visually distinguishable.

### Telemetry and session analysis
Telemetry processing aligns available channels over time and distance. It supports lap and sector comparison, corner analysis, driver-input analysis, and examination of vehicle response. Data quality, missing channels, timing, and session conditions affect what conclusions can be drawn.

### Setup engineering and optimization
Setup analysis combines configuration data, simplified physical models, mathematical calculations, telemetry, and simulator testing. The system should explain why a change is suggested and identify its assumptions and expected effects. Optimization is iterative: candidate changes are tested, measured, and refined. No calculation can guarantee a faster lap in every condition.

### Driver acclimatization and repeatability
A future driver model will assess how familiar a driver appears to be with a circuit and how consistently they can reproduce a test. Potential inputs include racing-line variation, braking-point consistency, speed traces, corner execution, lap and sector variation, and structured driver feedback.

Circuit familiarity and test repeatability are related but distinct. A familiarity measure should describe evidence of learning and coverage of the circuit; repeatability should describe the consistency of comparable runs. Neither should be reduced to lap time alone. Traffic, fuel, tyre state, weather, track evolution, setup changes, and other confounding factors must be accounted for where data is available.

### Live race-engineer application
A dedicated desktop application is intended to be a first-class part of ApexFoundry. Its live race-engineer view will be designed for use during active sessions, showing relevant vehicle, driver, stint, and session information. Potential displays include driver inputs, tyre and fuel information where available, sectors, lap comparisons, trends, and carefully designed alerts or recommendations.

The application must identify unavailable channels and distinguish direct observations from inferred values and engineering recommendations. Live monitoring must be tested for timing accuracy, reliability, performance overhead, and driver distraction.

## Platform direction

ApexFoundry will be designed as one platform with an interface-independent engineering core and multiple ways to access it:

- **Desktop application:** the dedicated engineering workstation, including the intended live race-engineer experience.
- **Browser interface:** suitable workflows such as telemetry review, setup analysis, comparisons, reports, and project management.
- **Shared engineering core:** vehicle models, telemetry processing, engineering calculations, optimization logic, and common data structures should not be duplicated across interfaces.
- **Local data acquisition and storage:** a companion/data layer will communicate with Assetto Corsa through supported and permitted interfaces and keep user data local by default.

This is the chosen product direction, not a finalized technical architecture. The exact interface split, protocols, packaging, bridge technology, storage design, and delivery sequence must be evaluated during architecture work. The project is not committing to two independent implementations.

## First usable release target

The first usable release will combine two deliberately limited but useful capabilities:

1. **Offline engineering workflow:** import supported vehicle/setup information and telemetry, inspect available data, compare laps and sectors, and review driving traces.
2. **Basic live race-engineer workflow:** connect locally to an active original Assetto Corsa session through a verified interface, display a basic set of available vehicle/session measurements, and record detected driving sessions/stints as completely as the supported interfaces permit for later analysis. Recording must preserve session boundaries and identify interruptions or partial captures where detectable.

The desktop application is the primary home for live monitoring. The browser interface will provide appropriate offline review and analysis workflows. Both interfaces must use the shared engineering core rather than duplicate engineering logic.

The first release is not intended to include advanced automatic setup optimization, fully calibrated driver-acclimatization scoring, predictive engineering recommendations, or sophisticated live alerts. These remain later capabilities.

This scope is a product target, not a claim that the required simulator channels or interfaces have already been validated. M1 must establish technical feasibility, measurable acceptance criteria, and a realistic sequence before implementation commitments are made.

## Operating-system support

Windows 10 is the initial development and test environment. The desktop application and local Assetto Corsa companion are intended to support both Windows 10 and Windows 11. The project will verify compatibility on both systems; support is not considered established until the relevant test matrix passes. Minimum supported Windows builds and any OS-specific limitations will be defined during M1.

## Product constraints

- Free to access for purposes permitted by the PolyForm Noncommercial License 1.0.0; commercial purposes require separate permission.
- Source-available, not formally OSI open-source, because commercial use is restricted.
- Recurring costs kept as close to zero as practical.
- Local-first processing and storage; no remote upload by default.
- No account requirement planned for the initial version.
- No optional tracking, advertising, or analytics planned for the initial version.
- No mandatory paid service for core functionality.
- Capability-based support for cars, data files, and telemetry channels.
- No modification of original game physics files.
- Respect game terms, mod permissions, software licenses, and third-party intellectual property.
- Do not claim affiliation with Assetto Corsa, Kunos Simulazioni, or 505 Games.

## Interface design

ApexFoundry uses graphite, white, and orange. Dark mode uses graphite backgrounds with light text; light mode uses white backgrounds with graphite text. Orange is reserved for accents and important states. The interface follows the operating-system theme by default and offers an in-app override. Both themes require deliberate contrast and accessibility design.

## Software licensing

Project-owned software is licensed under the PolyForm Noncommercial License 1.0.0, with the required notice `Copyright 2026 P1K5UP`; the complete terms are in the repository's [LICENSE](../LICENSE) file. The license permits noncommercial use, modification, and redistribution subject to its terms. Commercial purposes require separate permission from the relevant rights holder. Because commercial use is restricted, ApexFoundry is source-available rather than formally OSI open-source.

This license does not automatically cover third-party dependencies, game or mod data, assets, or contributions with separate ownership or license terms. Their terms and attribution requirements must be reviewed and preserved. Contribution governance and rights records must be established before accepting external contributions.

## Non-goals

ApexFoundry is not a substitute for simulator testing, a guarantee of lap-time gains, a tool for modifying or redistributing proprietary game content, or a system that assumes subjective driver feedback can be inferred from telemetry alone.
