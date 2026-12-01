# Development and Verification Controls

## Product baseline

The approved product requirements, architecture records, and decision register define the controlled project baseline. Product behaviour and technical implementation must remain traceable to that baseline.

## Change control

Changes to product scope, data handling, supported simulator interfaces, architecture, dependencies, or release requirements must be assessed for technical, privacy, security, legal, licensing, accessibility, and cost impact. Material changes require documented approval and updates to affected records.

## Requirement traceability

Each requirement has a stable identifier. Architecture components, implementation work, verification procedures, and known limitations must reference applicable requirement identifiers.

## Verification

Verification must use repeatable test cases and representative data. Test records should include inputs, simulator and vehicle context, setup, environmental conditions where available, expected results, observed results, and known limitations.

Telemetry-derived values must retain units, timestamps, sampling characteristics, and provenance where available. Subjective driver feedback must remain distinguishable from measured channels.

Engineering models must be compared with source data and simulator behaviour. A plausible result is not sufficient evidence of correctness. Setup recommendations must be validated in the simulator before being described as verified.

## Completion criteria

A product capability is complete when:
- defined acceptance criteria are met;
- relevant automated and manual tests pass;
- invalid, missing, and edge-case data are handled;
- data integrity and performance are assessed;
- privacy and security implications are reviewed;
- third-party rights and dependency licenses are checked;
- technical and user documentation is updated;
- known limitations are recorded.

## Repository and data controls

The public repository contains source code and project documentation only where distribution is permitted. Credentials, private telemetry, personal data, proprietary game files, and mod content must be excluded. Test fixtures must be synthetic or appropriately licensed.

## Release control

A public release requires completed verification, documented limitations, dependency and license review, security assessment, privacy assessment, and applicable legal review. Release approval must be recorded.
