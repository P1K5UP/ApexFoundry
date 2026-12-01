# ApexFoundry — Product Definition

## Purpose

ApexFoundry is a racing-simulator engineering application for analysing the relationship between vehicle setup, vehicle behaviour, circuit characteristics, and driver performance.

The first supported simulator is the original Assetto Corsa. The application is intended to support both Kunos vehicles and third-party cars where their data can be read and used appropriately.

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

### Live race-engineer companion
A local companion application is intended to connect to an active Assetto Corsa session. It will collect useful live session and telemetry data available through supported and permitted interfaces. Its planned role is similar to a race engineer's workstation: show vehicle and session state, driver inputs, tyre and fuel information where available, sectors, lap comparisons, trends, and relevant alerts or recommendations.

The companion must identify unavailable channels and distinguish direct observations from inferred values and engineering recommendations. Live monitoring must be tested for timing accuracy, reliability, performance overhead, and driver distraction.

## Product constraints

- Local-first processing and storage; no remote upload by default.
- Free to use, with recurring costs kept as close to zero as practical.
- No account requirement planned for the initial version.
- No optional tracking, advertising, or analytics planned for the initial version.
- Capability-based support for cars, data files, and telemetry channels.
- No modification of original game physics files.
- Respect game terms, mod permissions, software licenses, and third-party intellectual property.
- Do not claim affiliation with Assetto Corsa, Kunos Simulazioni, or 505 Games.

## Interface design

ApexFoundry uses graphite, white, and orange. Dark mode uses graphite backgrounds with light text; light mode uses white backgrounds with graphite text. Orange is reserved for accents and important states. The interface follows the operating-system theme by default and offers an in-app override. Both themes require deliberate contrast and accessibility design.

## Intended technical shape

The product is expected to have a browser-based engineering interface and a local companion process for simulator integration. The exact frontend structure, bridge language, communication protocol, storage model, and dependencies remain subject to architecture work and benchmarking.

## Non-goals

ApexFoundry is not a substitute for simulator testing, a guarantee of lap-time gains, a tool for modifying or redistributing proprietary game content, or a system that assumes subjective driver feedback can be inferred from telemetry alone.
