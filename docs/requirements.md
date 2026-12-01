# Requirements Register

**Status:** Initial draft — review required. IDs are stable references for design, implementation, tests, and decisions.

## Product and scope

| ID | Requirement | Priority | Status |
|---|---|---:|---|
| PRD-001 | Initial simulator target is original Assetto Corsa. | Must | Proposed |
| PRD-002 | Support Kunos and modded cars through capability detection. | Must | Proposed |
| PRD-003 | Do not assume every car exposes identical parameters or channels. | Must | Proposed |
| PRD-004 | Do not modify original vehicle physics files. | Must | Proposed |
| PRD-005 | Report supported, unavailable, inferred, and unsupported data distinctly. | Must | Proposed |
| PRD-006 | Setup analysis covers meaningful parameters and handling behaviour, not one global slider. | Should | Proposed |

## Engineering and validation

| ID | Requirement | Priority | Status |
|---|---|---:|---|
| ENG-001 | Combine data analysis, mathematical models, simplified physics, and simulator validation. | Must | Proposed |
| ENG-002 | Label measured, parsed, derived, estimated, and predicted values. | Must | Proposed |
| ENG-003 | Expose units, assumptions, limitations, and confidence where applicable. | Must | Proposed |
| ENG-004 | Do not guarantee lap-time improvement; validate recommendations in the simulator. | Must | Proposed |
| ENG-005 | Support repeatable baseline-versus-change comparisons. | Should | Proposed |

## Telemetry and circuit analysis

| ID | Requirement | Priority | Status |
|---|---|---:|---|
| TEL-001 | Evaluate telemetry acquisition through a local companion process. | Must | Proposed |
| TEL-002 | Support telemetry-file import where feasible. | Should | Proposed |
| TEL-003 | Detect and report channel availability. | Must | Proposed |
| CIR-001 | Plan circuit visualization using available position and track data. | Should | Proposed |
| CIR-002 | Distinguish recorded driver line, estimated ideal line, and validated optimized line. | Should | Proposed |
| CIR-003 | Plan speed, braking, throttle, steering, and performance-delta overlays. | Could | Proposed |

## Privacy, security, and legal

| ID | Requirement | Priority | Status |
|---|---|---:|---|
| LEG-001 | User data remains local by default. | Must | Proposed |
| LEG-002 | No account required for initial version unless a documented need is approved. | Must | Proposed |
| LEG-003 | No optional tracking, analytics, advertising, or telemetry upload initially. | Must | Proposed |
| LEG-004 | Future sharing or remote processing requires clear user choice and documented handling. | Must | Proposed |
| LEG-005 | Review third-party software, assets, game data, and mod licenses before use or distribution. | Must | Proposed |
| LEG-006 | Complete appropriate privacy, security, and legal review before public release. | Must | Proposed |
| LEG-007 | Publish accurate privacy, storage, terms, IP, and independence notices as legally required. | Must | Proposed |

## Usability, cost, and maintainability

| ID | Requirement | Priority | Status |
|---|---|---:|---|
| UX-001 | Provide light/dark themes with graphite/white surfaces and orange accent. | Should | Proposed |
| UX-002 | Follow OS theme by default and allow in-app override. | Should | Proposed |
| UX-003 | Design for readable contrast, keyboard use, and reduced motion. | Should | Proposed |
| OPS-001 | Product is free to use. | Must | Proposed |
| OPS-002 | Minimize recurring operating costs, targeting approximately €0 where practical. | Must | Proposed |
| OPS-003 | Minimize dependencies and review maintenance, security, and licenses. | Should | Proposed |
| OPS-004 | Never put private user data, credentials, telemetry, or proprietary game/mod files in this public repository. | Must | Proposed |

## Lifecycle and open questions
A requirement becomes Approved only after review. Approved requirements must be traceable to design decisions, implementation tasks, tests, and documentation. Changes must be recorded in the decision log.

Open questions: which AC telemetry interfaces and formats are reliable and permissible; feasibility of packed game data access; representative compatibility test cars; channel consistency; bridge-language benchmarks; browser and hardware targets; and eventual software license.
