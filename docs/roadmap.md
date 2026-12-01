# Product Roadmap

The roadmap defines the planned sequence of product capabilities. Scope and acceptance criteria for each milestone are established before that milestone begins.

| Milestone | Name | Product outcome | Status |
|---|---|---|---|
| M0 | Product Definition | Product scope, requirements, data principles, and constraints. | In progress |
| M1 | System Architecture | Application architecture, data model, interfaces, security model, and technology selection. | Not started |
| M2 | Application Foundation | Core interface, theme system, local project storage, and import/export foundations. | Not started |
| M3 | Vehicle Intelligence | Vehicle configuration parsing, setup model, and capability profiles. | Not started |
| M4 | Circuit Intelligence | Circuit representation, spatial references, and track visualization foundations. | Not started |
| M5 | Telemetry and Session Capture | Local companion, simulator connection, live telemetry acquisition, and stint recording. | Not started |
| M6 | Telemetry and Driver Analysis | Lap/sector analysis, driver feedback association, synchronization, and data-quality assessment. | Not started |
| M7 | Engineering Models | Vehicle behaviour calculations, setup effects, and model validation. | Not started |
| M8 | Test Confidence and Setup Optimization | Repeatability analysis, confidence indicators, candidate setup generation, and controlled comparison. | Not started |
| M9 | Race Engineer | Integrated session review, circuit insights, engineering explanations, and driver-facing recommendations. | Not started |
| M10 | Release Readiness | Security, privacy, licensing, legal review, performance validation, and release decision. | Not started |

## Planned product development

### M5 — Telemetry and Session Capture
The companion is intended to connect to an active Assetto Corsa session and record available information across a stint. Captured records should retain timestamps and session context, including vehicle, circuit, setup, lap and sector references, and environmental conditions where available. The final channel set depends on verified simulator interfaces and per-car capabilities.

### M6 — Telemetry and Driver Analysis
Recorded telemetry will be synchronized and analysed alongside driver feedback. Feedback should be traceable to a lap, sector, or corner when the data supports that association. Data gaps, inconsistent sampling, and uncertain references must be visible in analysis.

### M8 — Test Confidence and Setup Optimization
The confidence system is intended to quantify the reliability of evidence behind an analysis. Repeatable laps, comparable test conditions, stable telemetry, consistent vehicle response, and corroborating driver feedback may contribute. Driver familiarity, data quality, repeatability, and model confidence remain distinct measures.

Setup optimization will use controlled comparisons and candidate changes. Recommendations require simulator validation.

## Roadmap constraints

- Simulator integration depends on documented and tested access methods.
- Channel availability varies by car, mod, and session.
- Packed game data and third-party content require separate legal and technical assessment.
- Remote data services are not assumed.
- No feature is considered validated solely because it produces plausible output.
- Release readiness includes applicable external legal review.
