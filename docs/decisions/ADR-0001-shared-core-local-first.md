# ADR-0001: Shared Engineering Core and Local-First Desktop/Browser Architecture

- **Status:** Accepted at product/architecture-direction level
- **Date:** 2026-12-01
- **Decision owners:** ApexFoundry project owner
- **Related requirements:** PLT-001, PLT-002, PLT-003, PLT-004, PLT-005, TEL-007, LEG-001, LEG-002

## Context

ApexFoundry needs both a dedicated desktop application for live race engineering during Assetto Corsa sessions and a browser interface for offline telemetry review, setup comparison, reports and project workflows.

The two interfaces must not implement separate versions of engineering calculations or silently diverge in how vehicle, setup, telemetry, lap, sector and data-quality information is interpreted. Live simulator access is local to the Windows machine and cannot be provided by a static hosted website alone. User telemetry and projects must remain private and local by default.

## Decision

ApexFoundry will be designed around:

1. **One interface-independent engineering core** containing canonical domain models, normalization rules, analysis and engineering calculations.
2. **A first-class desktop application** that provides the live race-engineer experience and supervises the local simulator companion.
3. **A browser interface** for appropriate offline analysis and project workflows, reusing the same engineering core and canonical data contracts.
4. **A local acquisition/companion layer** for original Assetto Corsa interfaces and durable recording.
5. **Local-first storage and privacy** with no mandatory account, cloud database or telemetry upload in the initial product.
6. **Capability-aware data handling** that distinguishes validated, provisional, missing, unsupported, invalid and unknown data.

The desktop and browser interfaces are presentation/workflow surfaces. Neither may become a separate source of truth for engineering rules.

## Boundaries deliberately not decided here

This ADR does not select:
- programming language for the companion or engineering core;
- desktop UI toolkit or shell;
- process layout;
- IPC/API protocol;
- database or raw telemetry file format;
- production sampling cadence or performance thresholds;
- optional extension/plugin architecture;
- detailed first-release screen layouts.

Those choices require the M1 technology comparison, implementation feasibility and verification evidence. They must be recorded in separate ADRs rather than inferred from this decision.

## Consequences

### Positive
- Desktop and browser workflows can share the same definitions and calculations.
- Live simulator access remains local and does not depend on cloud infrastructure.
- Offline analysis remains possible without the simulator running.
- Capture can be designed to continue independently of UI responsiveness.
- Optional CSP and third-party data sources can be added without making them baseline dependencies.

### Costs and constraints
- A local companion and a secured interface between it and the UI are required.
- The engineering core must remain independent of UI frameworks and host-specific APIs.
- Cross-runtime consistency tests are required if the core is executed in more than one runtime.
- The project must design durable local storage and explicit import/export rather than relying on hosted services.

## Verification

This decision is considered implemented only when:
- desktop and browser surfaces consume the same canonical model and engineering-core contract;
- no duplicated engineering calculations exist in separate UI implementations;
- live capture continues independently of browser rendering and analysis load;
- browser live access, if provided, uses a secured local companion;
- projects and telemetry remain local unless the user explicitly exports them.

## References

- [M1 draft system architecture proposal](../m1-architecture-proposal.md)
- [M1 technology options and benchmark plan](../m1-technology-options-and-benchmark-plan.md)
- [M1 canonical data model specification](../m1-data-model-specification.md)
- [Product requirements](../requirements.md)
