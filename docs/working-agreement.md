# ApexFoundry Engineering Standards

These standards apply to the design, implementation, testing, and maintenance of the application and its companion.

## Requirements traceability

Product requirements use stable identifiers such as VEH-001, TEL-001, SET-001, and LEG-001. Architecture, implementation tasks, tests, and technical documentation should reference the requirements they address. Changes to product behaviour must be reflected in the requirements.

## Data integrity and provenance

Every imported or captured value should retain, where applicable:
- source and vehicle/session identity;
- original unit and normalized unit;
- timestamp or sample position;
- parsing or acquisition status;
- whether the value is measured, parsed, derived, estimated, or predicted;
- known limitations and confidence.

Missing or invalid data must be reported rather than silently replaced with assumed values.

## Engineering calculations

Calculations must document inputs, units, assumptions, equations or method, constraints, and limitations. Outputs should be reproducible from recorded inputs. Model predictions must remain distinct from simulator measurements. Recommendations require simulator validation before being presented as proven improvements.

## Telemetry quality

Telemetry processing must account for sampling rate, timestamp alignment, missing samples, channel availability, and changes in session conditions. Comparisons should identify invalid or non-equivalent runs. Traffic, fuel, tyre state, weather, track evolution, and setup differences should be considered when data is available.

## Driver analysis

Driver familiarity and test repeatability must not be conflated. Metrics must have defined inputs and interpretation. Subjective feedback must be captured explicitly; telemetry alone cannot establish what a driver felt or intended. Any score must explain its evidence, uncertainty, and limitations.

## Live companion

The companion must minimize simulator interference and local network exposure. Data capture should be measured for reliability, timing accuracy, resource usage, and failure recovery. The live interface should prioritize actionable information and avoid distracting the driver. Alerts must have a defined purpose and validation.

## Security and privacy

Imported files and live messages are untrusted input. Validate sizes, structures, ranges, and encodings. Never execute imported content. Keep user data local by default, protect local interfaces, and never commit private data or credentials to the public repository. Review privacy impact before introducing new data flows.

## Dependencies, licensing, and contributions

Project-owned software is distributed under PolyForm Noncommercial License 1.0.0. Do not describe the project as OSI open-source or imply that commercial use is permitted. The license does not automatically cover third-party dependencies, assets, simulator data, or independently owned contributions.

Before adding a dependency or asset, record its purpose, alternatives, maintenance status, security posture, license, attribution requirements, and impact on application size and performance. Preserve required notices and ensure distribution is compatible with every applicable license. Before accepting outside contributions, establish and document contribution terms and permission to distribute the contribution under the project's licensing model. Prefer maintained, lightweight dependencies and avoid paid services unless explicitly approved.

## Verification

A feature is complete only when its acceptance criteria are met, relevant tests pass, error cases are handled, performance is acceptable, documentation is updated, and privacy/security/licensing implications have been reviewed. Test results should record inputs, conditions, expected results, observed results, and known limitations.
