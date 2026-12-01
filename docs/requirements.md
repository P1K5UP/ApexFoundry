# Product Requirements

**Status:** Initial requirements baseline — pending project approval.

Requirement identifiers are stable references for architecture, implementation, verification, and change control.

## 1. Vehicle data and setup

| ID | Requirement | Priority | Status |
|---|---|---|---|
| VEH-001 | Support original Assetto Corsa as the initial simulator target. | Must | Proposed |
| VEH-002 | Support Kunos and modded vehicles through capability detection. | Must | Proposed |
| VEH-003 | Identify available configuration parameters and report unsupported or missing data. | Must | Proposed |
| VEH-004 | Preserve source provenance for parsed vehicle and setup values. | Must | Proposed |
| VEH-005 | Do not modify original vehicle physics files. | Must | Proposed |
| VEH-006 | Associate setup records with vehicle, circuit, session, and test conditions. | Should | Proposed |

## 2. Telemetry and session recording

| ID | Requirement | Priority | Status |
|---|---|---|---|
| TEL-001 | Provide a local companion application for Assetto Corsa integration, subject to interface feasibility. | Must | Proposed |
| TEL-002 | Capture available live telemetry during a simulator session. | Must | Proposed |
| TEL-003 | Record lap, sector, stint, and session context where available. | Must | Proposed |
| TEL-004 | Associate captured data with vehicle, circuit, setup, conditions, and session identity. | Must | Proposed |
| TEL-005 | Detect and record channel availability, sampling characteristics, and data quality. | Must | Proposed |
| TEL-006 | Support import of compatible recorded telemetry files. | Should | Proposed |
| TEL-007 | Handle session interruption, missing samples, invalid values, and reconnects without corrupting existing records. | Must | Proposed |
| TEL-008 | Keep captured data local by default. | Must | Proposed |

## 3. Driver feedback and confidence

| ID | Requirement | Priority | Status |
|---|---|---|---|
| DRV-001 | Record structured driver feedback and associate it with the relevant session and test context. | Must | Proposed |
| DRV-002 | Support feedback by lap, sector, and corner where sufficient circuit references exist. | Should | Proposed |
| DRV-003 | Distinguish subjective driver feedback from telemetry measurements. | Must | Proposed |
| CONF-001 | Develop confidence indicators based on repeatability, data quality, test comparability, and feedback consistency. | Should | Proposed |
| CONF-002 | Separate driver familiarity, test repeatability, data quality, and model confidence. | Must | Proposed |
| CONF-003 | Explain the evidence and limitations behind each confidence result. | Must | Proposed |
| CONF-004 | Do not treat confidence as a direct measure of driver pace or skill. | Must | Proposed |

## 4. Engineering analysis and optimization

| ID | Requirement | Priority | Status |
|---|---|---|---|
| ENG-001 | Combine parsed vehicle data, measured telemetry, driver feedback, mathematical models, and simulator validation. | Must | Proposed |
| ENG-002 | Classify values as measured, parsed, derived, estimated, or predicted. | Must | Proposed |
| ENG-003 | Display units, assumptions, limitations, and relevant data quality. | Must | Proposed |
| ENG-004 | Compare baseline and candidate setup tests under comparable conditions. | Must | Proposed |
| ENG-005 | Generate candidate setup changes with supporting reasoning. | Should | Proposed |
| ENG-006 | Never present an unvalidated prediction as a proven improvement or guarantee. | Must | Proposed |

## 5. Circuit analysis

| ID | Requirement | Priority | Status |
|---|---|---|---|
| CIR-001 | Build circuit representations from available position and track data. | Should | Proposed |
| CIR-002 | Display recorded driving lines and distinguish them from estimated or optimized lines. | Should | Proposed |
| CIR-003 | Support speed, braking, throttle, steering, and performance-delta overlays. | Should | Proposed |
| CIR-004 | Link driver feedback and telemetry observations to circuit locations where possible. | Could | Proposed |

## 6. Privacy, security, and intellectual property

| ID | Requirement | Priority | Status |
|---|---|---|---|
| LEG-001 | Store user projects, telemetry, setup data, and driver notes locally by default. | Must | Proposed |
| LEG-002 | Do not require an account for the initial version unless a documented need is approved. | Must | Proposed |
| LEG-003 | Do not include optional tracking, analytics, advertising, or telemetry uploads in the initial version. | Must | Proposed |
| LEG-004 | Require clear user choice and documented data handling for future sharing or remote processing. | Must | Proposed |
| LEG-005 | Review third-party software, assets, game data, and mod licenses before use or distribution. | Must | Proposed |
| LEG-006 | Complete applicable privacy, security, and legal review before public release. | Must | Proposed |
| LEG-007 | Keep credentials, private telemetry, personal data, and proprietary content out of the public repository. | Must | Proposed |

## 7. Interface, accessibility, and cost

| ID | Requirement | Priority | Status |
|---|---|---|---|
| UX-001 | Provide light and dark themes using graphite, white, and orange. | Should | Proposed |
| UX-002 | Follow operating-system appearance by default and provide an in-app override. | Should | Proposed |
| UX-003 | Support readable contrast, keyboard navigation, and reduced motion. | Should | Proposed |
| OPS-001 | Make the product free to use. | Must | Proposed |
| OPS-002 | Minimize recurring operating costs, targeting approximately €0 where practical. | Must | Proposed |
| OPS-003 | Minimize dependencies and assess maintenance, security, and licensing. | Should | Proposed |

## Requirement status

Proposed requirements are not approved until reviewed. Changes to approved requirements must retain traceability and be reflected in the decision log, architecture, tests, and product documentation.
