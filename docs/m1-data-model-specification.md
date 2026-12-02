# M1 — Canonical Data Model Specification (Draft)

**Status:** Proposed logical contract for M1 owner approval. SQLite is the selected initial persistence candidate; the v1 SQLite schema in the disposable prototype is experimental and is not yet the approved product schema.  
**Principle:** preserve source evidence, make uncertainty explicit, and never let missing or unverified values masquerade as measured facts.

## 1. Model rules

1. **Raw data is immutable.** Source observations are retained independently from normalized, filtered, resampled or derived values.
2. **Every value has provenance.** A value must be traceable to a simulator interface, source file, logger, user input or named calculation.
3. **Units are explicit.** Unknown units remain unknown. Conversions are versioned and reversible where practical.
4. **Capabilities vary.** A missing channel or setup control is not zero and is not necessarily an error.
5. **Time is explicit.** Wall-clock UTC, monotonic acquisition time, simulator time and lap-relative time are different concepts.
6. **Identity is minimised.** Driver name and other personal identifiers are not required for the initial product workflow.
7. **Source and interpretation are separate.** A derived value never overwrites the raw source field.
8. **Version every contract.** Project files, channel definitions, parsers and calculations need schema/version identifiers.

## 2. Core entities

### Project

Represents a user's local engineering workspace.

| Field | Meaning |
|---|---|
| project_id | Stable local identifier |
| schema_version | Project format version |
| display_name | User-selected project name |
| created_at_utc / updated_at_utc | Human-readable project timestamps |
| units_preference | Display preference only; never changes stored canonical units |
| privacy_settings | Local retention, export and optional sharing preferences |
| assets | References to sessions, vehicles, tracks, setups and reports |

### Vehicle identity and capability profile

A vehicle identity must distinguish the simulator's internal car folder/model identifier from display labels and mod versions.

| Field | Meaning |
|---|---|
| vehicle_id | Stable identity within the project |
| simulator_id | Original Assetto Corsa 2014 |
| internal_model_id | Simulator car folder/model name |
| display_name | Optional user-facing label |
| source_version | Mod/package version when known |
| physics_fingerprint | Optional hash of accessible physics/configuration inputs |
| capability_profile_id | Link to detected capabilities |
| provenance | Where identity and metadata were discovered |

The capability profile records each supported parameter/channel and its state: `available_validated`, `available_unverified`, `missing`, `unsupported`, `invalid`, or `unknown`. It also records source path/field, parser version, unit status and validation evidence.

### Track identity

Track identity must separate internal folder name, layout/configuration and display label. Track geometry or map assets must have their own provenance and confidence; an internal name alone does not establish a correct circuit map.

### Setup definition

Describes the controls available for a particular car/configuration.

| Field | Meaning |
|---|---|
| setup_definition_id | Stable identity/version |
| vehicle_id | Applicable vehicle |
| control_id | Canonical setup control |
| source_section / source_key | Original INI section and key |
| display_label | Human-readable label |
| value_type | Numeric, integer, enum, boolean or text |
| min / max / step / default | Only when present and understood |
| unit | Explicit or unknown |
| availability_state | Supported/unknown/etc. |
| provenance | Source file, version and parser |

### Setup snapshot

Represents a saved setup or a captured in-session setup state.

It references the vehicle and (where relevant) track, records original file provenance and raw values, and links each value to a setup definition when available. It must not silently clamp values or substitute defaults when a definition is missing. Comparisons must report unmatched controls and schema differences.

### Session

Represents one continuous simulator run/capture.

| Field | Meaning |
|---|---|
| session_id | Stable session identifier |
| project_id | Owning project |
| simulator_id / build | Simulator and observed build |
| vehicle_id / track_id | Detected identities |
| session_type | Practice, qualifying, race, hotlap, etc., when validated |
| started_at_utc | UTC anchor |
| monotonic_start | Local monotonic clock anchor |
| ended_at_utc | Optional |
| state | Connecting, recording, paused/suspended, stopping, complete, incomplete |
| state_events | Timestamped state transitions and reasons |
| capture_sources | Shared memory, UDP and optional adapters |
| recording_health | Gaps, malformed data, overload, recovery and integrity summary |

A simulator restart or new session creates a new session record unless a future, explicitly validated continuation rule says otherwise.

### Lap and sector

Lap boundaries may originate from simulator graphics state, UDP lap/spot events, logger metadata or validated track-position transitions. Store the boundary source and confidence. Do not silently treat heuristic normalized-position wraps as authoritative lap events.

A lap records session, index, start/end timestamps, validity state, timing source, sector references and relevant condition context. A sector records its source boundary, order and timing. Invalid or incomplete laps remain identifiable and are excluded from comparisons only with a recorded reason.

### Channel definition

Defines a channel independent of any one session.

| Field | Meaning |
|---|---|
| channel_id | Stable canonical identifier |
| label | Human-readable name |
| physical_quantity | Speed, acceleration, pressure, temperature, etc. |
| canonical_unit | Unit used for validated normalized values |
| source_fields | Supported source interface/file mappings |
| semantic_status | Validated, provisional or unknown |
| applicability | Vehicle/session/channel capability conditions |
| conversion_id | Versioned conversion rule, if any |

Raw AC fields with unresolved units or axes must be represented as raw channels rather than assigned a false canonical unit.

### Sample and sample block

A sample is one source observation or derived value. For efficient storage, samples may be grouped into blocks; the logical semantics remain the same.

Required sample metadata:
- session and channel identifiers;
- raw value and representation;
- optional normalized value and unit;
- monotonic timestamp and UTC mapping;
- source packet ID/sequence where available;
- source adapter and source field;
- quality flags;
- provenance and parser/normalizer version.

Do not assume all channels share one sampling rate or that samples from different interfaces are atomic. Synchronization and interpolation must produce new derived samples with their own provenance.

### Data quality and provenance

Each observation may carry multiple quality flags, for example:
- non-finite;
- outside validated range;
- stale or repeated source packet;
- timestamp uncertain;
- source mismatch;
- asynchronous cross-source comparison;
- suspected transient/impact;
- parser warning;
- unit unknown;
- sample gap before/after;
- interpolated/resampled;
- rejected from calculation.

Provenance records source type, source identifier, parser/adapter version, source file or interface field, simulator build, capture settings and any transformation chain. File hashes may identify imported files without uploading or exposing their contents.

### Driver feedback

Structured subjective feedback is distinct from telemetry. It should include session/lap/sector/corner association where known, timestamp, question/scale version, driver-entered response, optional note and provenance. Do not infer driver confidence or subjective handling feel from telemetry alone.

### Analysis result

An analysis result records:
- analysis type and algorithm version;
- input session/lap/setup references;
- selected reference and alignment method;
- included/excluded channels and reasons;
- conditions considered and missing context;
- measured outputs;
- derived explanations and confidence/uncertainty;
- limitations and reproducibility metadata.

Measured observations, inferred causes and recommendations must be separate result categories.

## 3. Time and synchronization model

ApexFoundry must not conflate:
- **UTC wall-clock time:** useful for display and correlation with user notes;
- **monotonic acquisition time:** primary ordering/interval clock within one process run;
- **simulator time:** game-reported session/lap timing, which may reset or pause;
- **lap-relative distance/time:** analysis coordinates derived from a validated lap boundary and alignment model.

Each capture process records a mapping between monotonic time and UTC at startup and after relevant clock discontinuities. Source packet IDs are retained but are not treated as universal timestamps. Cross-source comparisons carry measured or estimated time skew and must not imply atomic snapshots.

## 4. Data lifecycle

1. **Acquire:** receive raw simulator/file/user data and timestamp it.
2. **Validate:** check structure, type, finite values, packet/session continuity and known bounds.
3. **Preserve:** persist raw observations and provenance.
4. **Normalize:** add canonical values only where units and conversions are supported.
5. **Synchronize:** align channels as a derived operation with explicit method and uncertainty.
6. **Analyse:** calculate laps, deltas and engineering metrics from eligible inputs.
7. **Present:** show data quality, missing context and confidence with results.
8. **Export/delete:** act only on user request, with clear scope and confirmation where destructive.

## 5. Initial channel policy from current AC2014 evidence

| Channel group | Current product-data policy |
|---|---|
| Speed, throttle, brake, RPM, gear | Validated on the tested build with cross-source comparisons; preserve source and timing differences |
| Fuel | Dynamic and available in shared memory; unit/semantics still require confirmation before engineering calculations |
| Lap/sector/session state | Observed progressing; lifecycle and restart handling remain to be implemented and tested |
| Heading rate and local yaw relationship | Strong correlation observed in one capture; preserve sign and treat as provisional until coordinate conventions are formally approved |
| Lateral acceleration relationship | Strong correlation observed for the tested capture; axes/signs require explicit model definition |
| Longitudinal acceleration | Correlation insufficient; raw-only |
| Steering | Dynamic, but steering scale/ratio and interpretation unresolved; raw-only for calculations |
| Wheel slip/load/camber/suspension | Dynamic, with invalid extremes/transients observed; raw-only until filtering, units and validity are validated |
| Tyre pressure/core temperature/wear | Dynamic; units and wear semantics not universally established; raw-only |
| TC/ABS raw indicators | Raw-only; do not infer Boolean or percentage semantics from constants |
| Driver name | Exclude from initial collection and persistence by default |

This table is a conservative policy, not a declaration that all listed values are production-ready.

## 6. Storage implications and M1 decision

SQLite is selected as the initial local persistence candidate under ADR-0002, based on the Windows 10 disposable prototype. The prototype schema v1 demonstrates sessions, atomic sample batches, raw float-bit preservation, optional normalized values, units, quality flags and integrity events. It is not the final product schema.

The product storage implementation must preserve the logical distinctions above and support schema migrations, interrupted-write detection, integrity checks, efficient lap/channel range reads, project export/import and local deletion. The current evidence does not establish power-loss durability, disk-full/corruption recovery, process memory limits or production backup/restore behaviour; those remain implementation/release acceptance tests. Public GitHub must contain schemas and synthetic fixtures only, never private user telemetry.

## 7. Remaining contract decisions for M2 design

- finalize canonical channel identifiers and unit registry with explicit validated/provisional/raw-only states;
- define timestamp precision, monotonic-to-UTC mapping and serialization boundaries;
- finalize project package/export format and migration compatibility policy;
- specify retention defaults and deletion semantics;
- approve the minimum validated channel set for first release;
- map each logical entity and field to versioned serialization, storage and test contracts.

The logical entities and invariants in this document are the M1 architecture baseline proposed for owner approval. Detailed physical schema, serialization and migrations are M2 design/implementation work, not permission to treat the experimental SQLite schema as production-ready.
