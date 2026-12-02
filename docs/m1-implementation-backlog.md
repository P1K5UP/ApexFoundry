# M1 — Proposed Implementation Backlog

**Status:** Proposed M2/M3+ sequencing baseline, pending final M1 exit approval. ADR-0002 architecture direction is owner-approved; product implementation begins only after the M1 exit decision.  
**Traceability:** requirement identifiers refer to `docs/requirements.md`.

## Delivery rules

- Convert approved work packages into individual GitHub Issues after the M1 exit review.
- Each implementation issue must have one clear outcome, dependencies, requirement links, acceptance tests and a definition of done.
- Keep unvalidated channels out of calculations and recommendations.
- No issue may silently expand the first-release scope.
- Do not merge third-party code or dependencies without provenance, maintenance, security and license review.

## M2 — Application foundations

| Proposed ID | Work package | Requirement links | Dependencies | Acceptance outcome |
|---|---|---|---|---|
| AF-M2-001 | Establish reproducible build, test, formatting and static-analysis pipeline; commit Rust/npm lockfiles and complete dependency/license inventory | OPS-002, OPS-003, PLT-001, OPS-004–006 | M1 exit; inventory in `docs/m1-dependency-license-inventory.md` | Locked local build; dependency/license reports; automated tests and CI report failures clearly; no mandatory paid tooling |
| AF-M2-002 | Finalize and implement versioned project and canonical domain contracts | PLT-001, PLT-004, TEL-004, TEL-011 | Owner approval of `docs/m1-data-model-specification.md` | Project/session/vehicle/track/lap/channel/provenance contracts serialize, validate and migrate; raw/normalized/derived data remain distinct |
| AF-M2-003 | Implement SQLite-backed local project storage and recovery | TEL-007, TEL-011, LEG-001, OPS-003 | AF-M2-002; ADR-0002; SQLite feasibility evidence in [Issue #8](https://github.com/P1K5UP/ApexFoundry/issues/8) | Create/open/close project; bounded writer; integrity checks; disk-full/busy and corruption handling; migrations; interrupted-write recovery; local deletion/export/backup |
| AF-M2-004 | Implement capability and data-quality framework | VEH-002, VEH-004, VEH-005, TEL-003, ANA-006, ANA-010 | AF-M2-002 | Missing, unsupported, unknown, invalid and validated values remain distinguishable |
| AF-M2-005 | Build shared engineering-core module and deterministic test fixtures | PLT-001, PLT-004, PLT-005 | M1 core ADR | Same calculations and model contracts callable from desktop and browser without duplicated rules |
| AF-M2-006 | Productize Tauri desktop shell, packaging and WebView2 lifecycle | PLT-002, OPS-007, UX-001–003 | ADR-0002; Windows 11 verification route; WebView2 plan | Clean install, launch, update and shutdown; missing-runtime handling; user data preserved; Windows 10/11 claims supported by evidence |
| AF-M2-007 | Build browser interface shell and project navigation | PLT-003, PLT-004, UX-001–003 | AF-M2-002, AF-M2-005 | Static browser UI opens/imports local project exports; same core contracts and theme rules |
| AF-M2-008 | Harden and productize the local companion named-pipe IPC boundary | PLT-005, LEG-001–004, LEG-007 | ADR-0002; [Issue #9](https://github.com/P1K5UP/ApexFoundry/issues/9) must pass before production use | Current-logon ACL and remote rejection verified; host/server I/O and shutdown deadlines bounded; malformed/slow/flood clients rejected safely; no arbitrary shell/file access |

## M2 sequencing notes

- The current desktop scaffold is an engineering prototype, not the finished live race-engineer workstation. UX-001 is tracked in [Issue #7](https://github.com/P1K5UP/ApexFoundry/issues/7); establish workflows/design tokens early and implement the workstation progressively alongside M2/M3 features rather than blocking core foundations on visual polish.
- Issue #9 is a blocking M2 foundation task: do not ship or rely on the current unbounded host-side named-pipe exchange for production workflows until its acceptance criteria pass.
- SQLite is the selected initial persistence candidate, not an unconditional production approval. Carry the disk-full/corruption, memory, migration and backup/recovery safeguards from Issue #8 into AF-M2-003.
- Windows 11 and packaged WebView2 verification are first-release gates. Windows 10 development success is not a Windows 11 compatibility claim.
- Keep the first release zero-cost to build and operate; any proposed expense requires explicit project-owner approval before adoption.

## M3 — Vehicle intelligence

| Proposed ID | Work package | Requirement links | Dependencies | Acceptance outcome |
|---|---|---|---|---|
| AF-M3-001 | Inventory and parse supported unpacked car INI files | VEH-001–006 | AF-M2-004; lawful fixture corpus | Read-only parser handles approved files and reports unknown/missing/malformed values |
| AF-M3-002 | Parse supported LUT formats and references | VEH-001–005 | AF-M3-001 | LUT values and source links are preserved; unsupported variants are explicit |
| AF-M3-003 | Parse car setup definitions | VEH-001–005, SET-001 | AF-M3-001 | Setup controls, ranges, steps, defaults and units represented only where evidenced |
| AF-M3-004 | Parse user-saved setup snapshots | SET-001, SET-004, LEG-007 | AF-M3-003 | Saved setup values linked to correct car and track; compare with clear unmatched-value warnings |
| AF-M3-005 | Add vehicle capability report and UI | VEH-002–005 | AF-M3-001–004 | User sees supported, missing, unknown and unsupported vehicle data with provenance |
| AF-M3-006 | Decide whether packed ACD support is legally and technically viable | VEH-001, VEH-003, VEH-005, LEG-005 | Legal review and independent feasibility | Explicit supported/deferred decision; no unauthorized redistribution or unreviewed GPL dependency |

## M4 — Circuit intelligence foundations

| Proposed ID | Work package | Requirement links | Dependencies | Acceptance outcome |
|---|---|---|---|---|
| AF-M4-001 | Define circuit and layout identity model | CIR-001–005 | AF-M2-002 | Track and layout identifiers remain distinct; map provenance captured |
| AF-M4-002 | Import supported track geometry/metadata | CIR-001–003 | AF-M4-001; permitted sample assets | Geometry validated and source identified; unsupported layouts reported |
| AF-M4-003 | Build map and coordinate transform layer | CIR-001–003 | AF-M4-002 | Correct coordinate orientation/scale tests with known fixtures |
| AF-M4-004 | Build distance-alignment primitives | CIR-004, ANA-007–008 | AF-M4-003; AF-M5 telemetry | Distance alignment exposes uncertainty and fallback behaviour |

## M5 — Telemetry acquisition and import

| Proposed ID | Work package | Requirement links | Dependencies | Acceptance outcome |
|---|---|---|---|---|
| AF-M5-001 | Implement read-only shared-memory adapter | TEL-002–004, TEL-010, TEL-012, CMP-001–002 | AF-M2-008; M1 interface ADR | Version/bounds checks; lifecycle recovery; validated fields only |
| AF-M5-002 | Implement UDP telemetry adapter | TEL-002–004, TEL-008, TEL-010, TEL-012 | AF-M2-008; M1 interface ADR | Handshake, subscription, validation, timeout/reconnect and malformed-packet handling |
| AF-M5-003 | Implement capture coordinator and raw recorder | TEL-004, TEL-007–012 | AF-M2-003, AF-M5-001–002 | Raw samples retained with timestamps/provenance; overload and interruption visible |
| AF-M5-004 | Implement session state machine and recording modes | TEL-006, TEL-009, TEL-012 | AF-M5-001–003 | Automatic/manual/prompt modes; clear partial/incomplete session state |
| AF-M5-005 | Implement generic CSV import profiles | TEL-001, TEL-003–005, ANA-006 | Real AC logger sample; AF-M2-004 | Import preview, channel mapping, units/timebase validation and safe rejection |
| AF-M5-006 | Validate and optionally implement MoTeC LD import | TEL-001, TEL-003–005 | Real ACTI/Telemetrick sample; license review | Explicit support/defer decision; preserve channel-specific timebases |
| AF-M5-007 | Implement recording-health and connection UI | TEL-008, TEL-012, CMP-003, CMP-008 | AF-M5-001–004 | User sees source status, gaps, session state and recording integrity |

## M6 — Telemetry analysis and first usable offline workflow

| Proposed ID | Work package | Requirement links | Dependencies | Acceptance outcome |
|---|---|---|---|---|
| AF-M6-001 | Implement lap/sector model and validity | CIR-004, ANA-001–006 | AF-M5-003–005 | Laps/sectors trace to source boundaries; incomplete/invalid laps flagged |
| AF-M6-002 | Implement time and distance channel alignment | TEL-005, ANA-007 | AF-M6-001, AF-M4-004 | Alignment method and uncertainty are visible; no silent interpolation |
| AF-M6-003 | Implement session overview and reference-lap selection | ANA-001–004 | AF-M6-001 | Best valid lap default; user can select any supported comparison |
| AF-M6-004 | Implement synchronized telemetry views | ANA-005, ANA-011, CIR-003 | AF-M6-002 | Multi-channel traces remain synchronized and identify missing data |
| AF-M6-005 | Implement measured delta/weakness analysis | ANA-008, ANA-010, ANA-014–015 | AF-M6-002–004 | Differences are measurable and localized; explanations remain conservative |
| AF-M6-006 | Implement comparison context and confidence | ANA-006, ANA-012–013 | AF-M2-004, AF-M6-001 | Known/unknown conditions and non-comparable segments are disclosed |

## M7+ — Later engineering capabilities

These are intentionally not part of the initial implementation commitment:
- setup calculations and model validation (SET-001–006);
- candidate setup optimization (SET-003 and future requirements);
- advanced causal diagnosis and recommendations (ANA-009, ANA-016);
- driver acclimatization and repeatability scoring (DRI-001–006);
- advanced live race engineering, trends and alerts (CMP-004–010).

## Cross-cutting release gates

| Proposed ID | Work package | Requirement links | Acceptance outcome |
|---|---|---|---|
| AF-QA-001 | Windows 10/11 compatibility matrix | OPS-007 | Clean installation, capture, update, recovery and uninstall verified on both |
| AF-QA-002 | Capture/storage performance and stress testing | TEL-008, TEL-010–012 | Evidence-derived throughput, jitter, resource and recovery thresholds passed |
| AF-QA-003 | Security/privacy review | LEG-001–007 | Local API, import, data flow, retention and deletion reviewed and tested |
| AF-QA-004 | Dependency and license audit | OPS-002, OPS-004–006, LEG-005 | Dependency inventory and license compatibility reviewed before distribution |
| AF-QA-005 | Accessibility and usability verification | UX-001–003, CMP-008–010 | Keyboard, contrast, reduced motion and live-view readability reviewed |
| AF-QA-006 | Public release legal review | LEG-006 | Appropriate legal review completed before public release |

## Backlog governance

The above IDs are planning identifiers, not GitHub Issue numbers. After M1 exit approval, create individual M2 issues in dependency order, link requirements and existing Issues #7–#9 where applicable, assign explicit acceptance tests, and sequence them through the repository's agreed workflow. Do not open every future-stage task at once; create detailed issues when their dependencies and scope are ready.
