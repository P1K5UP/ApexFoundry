# Product Decision Log

| ID | Date | Area | Current position |
|---|---|---|---|
| DEC-001 | 2026-12-01 | Identity | ApexFoundry is an independent project and is separate from FIWS. |
| DEC-002 | 2026-12-01 | Simulator | Original Assetto Corsa is the initial target. |
| DEC-003 | 2026-12-01 | Data privacy | Local-first processing and private-by-default storage. |
| DEC-004 | 2026-12-01 | Visual identity | Graphite and white surfaces with orange accent; OS theme default and user override. Exact color tokens remain open. |
| DEC-005 | 2026-12-01 | Cost | Free to use; recurring costs should remain as close to zero as practical. |
| DEC-006 | 2026-12-01 | Product scope | Includes future driver acclimatization, test repeatability, and a live race-engineer companion. |
| DEC-007 | 2026-12-01 | Architecture | Web-based engineering interface and local companion process are candidates; implementation details remain open. |
| DEC-008 | 2026-12-01 | Software license | No license selected pending ownership, dependency, and IP review. |

## Decision details

### Driver acclimatization and repeatability
The product should assess circuit familiarity and test-run repeatability as separate concepts. Evidence may include line, braking, speed, throttle, corner execution, lap and sector variation, and structured driver feedback. Scoring methodology remains undecided until suitable data and validation methods are established.

### Live companion
The intended companion connects locally to an active Assetto Corsa session and provides race-engineer-style monitoring. The exact channels, protocol, sampling, display, and alert behaviour depend on technical investigation and simulator data access.

Changes to these positions must be recorded with their rationale and impact on requirements and architecture.
