# ApexFoundry — Project Charter

**Status:** Draft for review  
**Initial simulator:** Assetto Corsa (original)

## Vision
Build a free, independent racing-simulator engineering tool that helps sim racers understand vehicle behaviour, interpret telemetry, and develop setup changes through data analysis, mathematical modelling, simplified physics, and simulator validation. The tool must not claim that static calculations guarantee the fastest setup.

## Objectives
- Interpret available vehicle configuration and setup data.
- Support Kunos and modded cars through capability detection.
- Analyse telemetry and vehicle responses.
- Explain setup effects, assumptions, and confidence.
- Generate candidate setup changes for user-controlled simulator testing.
- Develop circuit visualizations for racing line, speed, braking, throttle, and performance deltas.
- Keep user data private and local by default.
- Keep the product free and operating costs near zero where practical.

## Boundaries
The initial target is the original Assetto Corsa. Other simulators are future possibilities, not current commitments. The tool will not modify original car physics files. Recommendations will be proposed adjustments and user-controlled exports where technically and legally appropriate. Compatibility depends on actual data availability, formats, and permissions.

## Engineering philosophy
1. Evidence first: label information as measured, parsed, derived, estimated, or predicted.
2. Validate in-simulator: simulator results and repeatable testing are practical ground truth.
3. Capability-aware: detect available parameters and channels before using them.
4. Explainable: show assumptions, units, limitations, and confidence.
5. Avoid simplistic global handling scores; assess meaningful setup parameters and corner phases.
6. Reproducible: preserve test conditions and compare changes against a baseline.

## Privacy and legal principles
Local processing and storage by default; no initial account requirement; no initial telemetry upload, analytics, advertising, or optional tracking. Future sharing or remote processing must be opt-in and reviewed. Respect applicable privacy, consumer, IP, software-license, and platform rules. Do not redistribute proprietary game files or third-party mod content. Obtain appropriate legal review before public release.

These are project intentions, not a claim that legal compliance has already been established.

## Product experience and visual identity
Professional motorsport engineering aesthetic using graphite, white, and orange. Dark theme: graphite surfaces, light text, orange accent. Light theme: white surfaces, graphite text, orange accent. Follow OS theme by default with an in-app override. Design both themes deliberately; support readable contrast, keyboard use, and reduced motion. Exact tokens remain open.

## Technical direction
A web-first static frontend and local companion process for simulator telemetry are candidates. A bridge language and libraries will be selected only after requirements and representative benchmarks. No framework, language, hosting provider, or dependency is approved by this charter.

## Success criteria
Reliable parsing with capability and provenance reporting; telemetry analysis checkable against source data; calculations with visible assumptions; setup comparisons validated through repeatable simulator testing; private-by-default data handling; documented licensing, security, and legal review before public release.

## Approval
This charter is a draft. M0 is complete only after the project owner reviews and approves the charter, requirements, governance, and deferred decisions. No implementation milestone begins before that approval and the subsequent architecture milestone.
