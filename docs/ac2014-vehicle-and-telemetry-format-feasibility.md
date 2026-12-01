# AC2014 Vehicle, Setup and Offline Telemetry Format Feasibility

**Status:** Preliminary desk-research assessment; no application parser or importer is approved by this document.  
**Scope:** Original Assetto Corsa (2014) only. ACC formats and interfaces are excluded.

## Executive assessment

ApexFoundry can plan a useful first-release workflow around three distinct sources of information:

1. **Live simulator state:** the original AC shared-memory mappings and UDP remote-telemetry stream. Both have already been exercised on the project test installation. They overlap on several driving channels and complement one another in session metadata and channel coverage.
2. **Vehicle physics/configuration:** readable car data files where an unpacked `data/` directory is available, plus a cautious, separately reviewed path for packed `data.acd` archives. Availability varies by car and mod.
3. **Driver setup and historical telemetry:** user setup `.ini` files and third-party logger exports. Generic CSV is the most practical initial offline import target. MoTeC `.ld` is a valuable candidate, but it must not be promised until real files from the supported AC logger workflows are tested.

The product must not require Content Manager, CSP, a third-party archive extractor, a paid telemetry tool, or a cloud service for its baseline workflow. Optional sources can add capabilities, but their absence must be reported clearly rather than treated as an error or silently guessed.

## 1. Vehicle physics/configuration data

### 1.1 Unpacked car data

Original AC car folders can contain a `data/` directory with INI and lookup-table files. Public technical references identify important examples:

| File | Typical engineering relevance | Initial parser stance |
|---|---|---|
| `car.ini` | Mass, dimensions, steering and vehicle-level values | High-priority candidate |
| `engine.ini`, `power.lut` | Engine characteristics and torque/power curves | High-priority candidate |
| `drivetrain.ini` | Gearbox, differential and drivetrain configuration | High-priority candidate |
| `tyres.ini` and tyre LUTs | Tyre dimensions and model parameters | High-priority candidate; careful unit/model interpretation |
| `suspensions.ini` | Suspension geometry, springs and dampers | High-priority candidate |
| `brakes.ini` | Brake configuration and torque | High-priority candidate |
| `aero.ini` and aero LUTs | Aerodynamic surfaces and coefficient curves | Candidate; model-specific structures |
| `setup.ini` | Which setup controls exist and their UI ranges/steps | Separate setup-schema parser |
| Other INI/LUT/RTO files | Electronics, fuel, damage, aero maps and other systems | Capability-driven, incremental support |

These are examples, not a guaranteed manifest. Files and sections vary by vehicle, mod author, version and physics implementation. The parser must inventory files and sections actually present, preserve unknown sections, and distinguish absent, unsupported, malformed and unrecognised values.

References: [Assetto Corsa Japan Labs vehicle-data guide](https://labs.assettocorsa.jp/documents/tutorial/car_data_build) and [acd.py archive contents example](https://github.com/philippkosarev/acd.py).

### 1.2 Packed `data.acd`

Many cars distribute physics data in a packed `data.acd` archive. Public third-party tooling demonstrates that archive contents can be listed, extracted and repacked. The same tool documents that many archives lack a signature and that decryption may depend on the archive's basename or parent directory. Renaming or moving an archive can therefore prevent a tool from opening it.

Important licensing finding: the examined `acd.py` project is published under GPL-2.0. That is not a reason to copy its code or make it a dependency. Compatibility with ApexFoundry's selected PolyForm Noncommercial distribution model, dependency obligations, and the legal treatment of archive decoding must be reviewed before any reuse or implementation decision.

**Recommended policy:**
- First support user-accessible, already-unpacked `data/` directories with read-only parsing.
- Detect `data.acd` and report that physics data is packed when no readable directory is available.
- Do not modify, rename, extract into, or repack the user's game installation.
- Do not distribute Kunos or mod-author vehicle data in the repository or application package.
- Keep archive decoding as a separately gated feasibility item. If pursued, review applicable law, game/mod terms, and implementation provenance first; do not make it a first-release dependency.
- Never claim a car is fully supported merely because its archive can be listed.

### 1.3 Setup definitions versus saved setups

Two related but different file types must not be conflated:

- The car's physics `data/setup.ini` describes available setup controls and their ranges/steps/defaults (where defined).
- A driver's saved setup is an `.ini` file stored under the user's Documents setup tree, commonly `Documents/Assetto Corsa/setups/<car>/<track>/`. The saved file contains selected values, not the complete authoritative definition of every control.

Setup availability is car-specific. The same nominal setting can have different ranges, steps, units, defaults or availability across cars. Some setup controls may be absent or constrained. ApexFoundry must combine a saved setup with the matching car's setup definition where accessible, and must preserve unresolved values instead of applying generic assumptions.

**First-release boundary:** read, identify, compare and export setup files without writing into the simulator's installation. Any future write-back must be a separate explicit, backed-up, user-confirmed workflow and is not authorized by M1.

Reference for the saved-setup location: [Assetto Corsa setup location overview](https://configuracion.patagoniasimracing.cl/en/setups/ac_original). This is secondary documentation; confirm against representative user files before implementation.

## 2. Offline telemetry and logger formats

### 2.1 Original AC does not provide a native general-purpose telemetry export

Current secondary format documentation reports that original AC does not itself write a telemetry log in the way ACC does. Community tools can add logging. Two examples identified in the research are ACTI and Telemetrick; reported outputs include MoTeC i2-compatible `.ld` files and CSV. Available channels depend on the logger and configuration, not just on the simulator.

Reference: [Wild Telemetry — original Assetto Corsa format notes](https://wildtelemetry.app/en/formats/assetto-corsa). Its page explicitly notes that it has no public sample for its stated AC format verification, so its claims are discovery evidence, not proof of ApexFoundry compatibility.

### 2.2 Candidate import priority

| Format | Value to ApexFoundry | Proposed status |
|---|---|---|
| Generic CSV | Widely exportable, transparent, easy to inspect | **First offline-import candidate**, but require schema/header mapping and unit metadata |
| MoTeC i2 `.ld` from ACTI/Telemetrick | Rich multi-channel logger workflow used by AC community | **Investigate next**; no compatibility promise until real samples parse correctly |
| Logger-specific CSV | Useful where a logger exports its own channel set | Support through explicit import profiles after sample validation |
| Native replay or other binary formats | May contain useful timing/position but add reverse-engineering and compatibility burden | Defer unless a first-release requirement depends on them |

A CSV extension alone is not a schema. Files can differ in delimiter, decimal separator, encoding, metadata/header rows, units, channel names, sampling intervals, missing-value conventions and time bases. Import profiles must identify the source/logger where possible and show a channel-mapping preview before accepting data.

MoTeC `.ld` is a binary format with channel metadata and potentially different sample rates. A robust importer must preserve each channel's own sampling/timebase where present; it must not blindly assume one global sample interval or silently resample the source. Resampling and synchronization belong in a later, explicit analysis layer.

### 2.3 Required sample corpus

Before marking any offline format supported, obtain small, lawful, representative samples with provenance recorded:

- one generic CSV export from an AC-compatible logger;
- one ACTI or Telemetrick MoTeC `.ld` file, if available;
- where practical, CSV from a second logger to expose dialect differences;
- at least two car/track combinations if the logger's channel set or metadata is vehicle-dependent.

Samples should be private project test fixtures unless redistribution rights are clear. Do not commit the user's full telemetry, driver identity, account details, or proprietary car data to the public repository. Prefer synthetic/minimal fixtures for public parser tests after the schema is understood.

## 3. Live telemetry implications

The project has already validated on the reported AC2014 installation:
- access to all three original-AC shared-memory mappings;
- dynamic shared-memory physics and graphics values;
- a working UDP handshake and sustained RTCarInfo stream;
- cross-source agreement for speed, throttle, brake, RPM representation and gear in most paired observations;
- lap/sector progression and a sustained UDP capture without malformed packets or observed receive gaps above the chosen 250 ms reporting threshold.

The unified 180-second PowerShell probe did **not** sustain its requested 50 Hz shared-memory polling target. That is a limitation of the current probe/collection loop and its processing overhead, not evidence that AC cannot provide useful higher-rate data. The separate 10 Hz fixed-rate sampler passed on the test machine. Product acquisition therefore needs a more efficient, decoupled design and measured acceptance criteria; do not carry the probe's implementation directly into production.

The UDP handshake response structure documented in the historical protocol includes both car and driver name fields. ApexFoundry does not need driver identity for its initial engineering workflow. The collector should avoid reading, persisting or displaying driver-name fields unless a separately justified, explicit user feature requires them. This reinforces the local-first and data-minimisation requirements.

Protocol reference: [Kunos original-AC UDP remote telemetry document reproduction](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html).

## 4. Recommended capability and provenance model

Every discovered vehicle parameter or telemetry channel should carry, at minimum:

- stable internal identifier and human-readable label;
- source file/interface and original field/section/key;
- raw value and raw representation;
- normalized value only when unit and conversion are supported;
- unit and conversion provenance;
- availability state: `available_validated`, `available_unverified`, `missing`, `unsupported`, `invalid`, or `unknown`;
- applicable car, simulator build, logger/profile and session context;
- timestamp/timebase information for telemetry;
- quality flags and reason when a value is rejected or withheld from calculations.

Do not convert unknown values into zero, infer missing controls from another car, or present raw tyre/dynamics fields as calibrated physical measurements. Calculations must declare which validated inputs they require and refuse or lower confidence when those inputs are absent or invalid.

## 5. M1 decisions recommended by this report

1. **Approve read-only unpacked-data parsing as the first vehicle-data path.**
2. **Treat packed `data.acd` decoding as optional and unresolved**, gated by legal/licensing review and independent implementation feasibility.
3. **Treat car setup definitions and user-saved setup files as separate schemas** linked by car identity and provenance.
4. **Prioritize generic CSV import as the first offline format**, with explicit import profiles and channel mapping.
5. **Keep MoTeC `.ld` as the next candidate**, conditional on obtaining and validating a real AC-generated sample.
6. **Keep shared memory and UDP as complementary live sources**; do not choose one exclusively based on current evidence.
7. **Minimise identity data**; driver names are not required for the initial product workflow.
8. **Make capability and data-quality states first-class**, so unavailable or uncertain data cannot silently feed setup recommendations.

These are technical recommendations for the M1 architecture review, not final product approvals or legal conclusions.

## 6. Open evidence required before M1 closure

- Inspect representative unpacked Kunos and modded `data/` directories, including differences in section/key structure and LUT references.
- Inspect representative `data/setup.ini` and saved setup `.ini` files and map the schema differences.
- Obtain and inspect at least one real AC logger CSV and one real ACTI/Telemetrick `.ld` sample before committing to format support.
- Review archive-decoding legal and license implications; do not adopt GPL-2.0 tooling by default.
- Define the first-release vehicle capability subset and explicit unsupported states.
- Carry these findings into the architecture decision record, canonical data model, verification plan and implementation backlog.

## References

- [Assetto Corsa Japan Labs — vehicle data folder and principal physics files](https://labs.assettocorsa.jp/documents/tutorial/car_data_build)
- [philippkosarev/acd.py — ACD contents, filename/path behaviour and GPL-2.0 license](https://github.com/philippkosarev/acd.py)
- [Assetto Corsa setup location overview](https://configuracion.patagoniasimracing.cl/en/setups/ac_original)
- [Wild Telemetry — original AC logger formats and limitations](https://wildtelemetry.app/en/formats/assetto-corsa)
- [Kunos original-AC UDP remote telemetry protocol reproduction](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html)
