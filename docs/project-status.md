# Project Status

**Current stage:** M0 — Product definition  
**Implementation:** Not started  
**Repository:** https://github.com/P1K5UP/ApexFoundry

## Product definition

ApexFoundry is intended to be a free and open-source racing-simulator engineering platform, initially targeting original Assetto Corsa. Its mission is to make professional-grade racing engineering tools accessible without a purchase cost.

The chosen product direction is one shared, interface-independent engineering core, accessed through a dedicated desktop application and a browser interface. The desktop application is intended to provide the live race-engineer experience. The browser interface will support suitable analysis and project workflows. The exact technical architecture, division of features, and delivery sequence remain open for M1.

The intended platform includes vehicle data interpretation, telemetry and circuit analysis, setup engineering, and eventually a local live race-engineer companion. Driver acclimatization and test repeatability are included in future product scope, based on evidence and structured driver feedback.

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
- Product model: free of charge and open-source; license selection remains open.
- Architecture direction: shared engineering core with desktop and browser interfaces.
- Desktop application: first-class product interface, intended to include live race engineering.
- Browser interface: intended for suitable analysis, setup, reporting, and project workflows.
- Visual direction: graphite/white with orange accent; system theme default and user override.
- Privacy direction: local-first, private by default.
- Core product functionality should not require paid services.

## Open technical and governance questions

- Which Assetto Corsa interfaces expose the required live session and telemetry data?
- Which vehicle files can be read reliably and permissibly, including packed data?
- Which representative cars and mods should be used for compatibility testing?
- Which bridge technology offers the best reliability and low overhead?
- How should the shared engineering core be packaged and exposed to each interface?
- Which workflows belong in the desktop application, browser interface, or both?
- How should telemetry be synchronized and stored locally?
- How should driver familiarity and test repeatability be quantified and calibrated?
- What information belongs on the live race-engineer display, and what would be distracting?
- Which open-source license and contribution rules are appropriate after IP and dependency review?

## Next work

Continue M0 product definition and requirements review. The product direction is established, but the technical architecture and license are not yet approved. No application code or simulator integration has been started.
