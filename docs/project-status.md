# Project Status

**Current stage:** M0 — Product definition  
**Implementation:** Not started  
**Repository:** https://github.com/P1K5UP/ApexFoundry

## Product definition

The initial product target is original Assetto Corsa. The intended application combines vehicle data interpretation, telemetry and circuit analysis, setup engineering, and eventually a local live race-engineer companion.

Driver acclimatization and test repeatability are now included in the future product scope. They will be based on repeatable evidence and structured driver feedback, with circuit familiarity kept distinct from test consistency.

## Repository contents

- README and product definition.
- Requirements register.
- Development roadmap.
- Decision log.
- Privacy, security, legal, and IP plan.
- Development standards.

## Current decisions

- Project name: ApexFoundry.
- Initial simulator: original Assetto Corsa.
- Visual direction: graphite/white with orange accent; system theme default and user override.
- Privacy direction: local-first, private by default.
- Product direction includes offline analysis and a future live companion.

## Open technical questions

- Which Assetto Corsa interfaces expose the required live session and telemetry data?
- Which vehicle files can be read reliably and permissibly, including packed data?
- Which representative cars and mods should be used for compatibility testing?
- Which bridge technology offers the best reliability and low overhead?
- How should telemetry be synchronized and stored locally?
- How should driver familiarity and test repeatability be quantified and calibrated?
- What information belongs on the live race-engineer display, and what would be distracting?
- Which software license is appropriate after IP and dependency review?

## Next work

Review the revised product documentation and requirements. Confirm the intended scope before architecture work begins. No application code or simulator integration has been started.
