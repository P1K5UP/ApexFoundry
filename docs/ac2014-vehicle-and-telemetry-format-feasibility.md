# AC2014 Vehicle, Setup and Offline Telemetry Format Feasibility

**Status:** M1 feasibility assessment complete; first-release support boundary defined. No parser/importer is yet implemented or declared production-compatible.  
**Scope:** Original Assetto Corsa (2014) only. Assetto Corsa Competizione and other simulators are excluded.

## 1. Executive decision

ApexFoundry has a technically feasible, low-dependency path for a useful first release, provided support is capability-based rather than promising universal compatibility with every car, mod or logger.

The first-release direction is:

1. **Vehicle physics:** read-only inspection of user-accessible, unpacked AC car `data/` directories. Parse a controlled subset of INI and text LUT structures; preserve and report unknown content rather than guessing.
2. **Packed vehicle data:** detect `data.acd`, explain that physics data is packed, and report which capabilities cannot currently be inspected. Do not unpack, modify or repack it in the first release.
3. **Setup definitions and saved setups:** treat `data/setup.ini` and user-saved setup `.ini` files as distinct schemas. Read and compare only; no automatic write-back to the game.
4. **Offline telemetry:** make generic CSV the first import target, using explicit import profiles, a mapping preview and unit/timebase validation. CSV is a container, not one universal schema.
5. **MoTeC i2 `.ld`:** defer first-release support until a real AC-generated ACTI/Telemetrick sample is available and the parser, channel metadata and timebases are validated.
6. **Live telemetry:** retain original-AC shared memory and UDP as complementary live sources. Their feasibility is already demonstrated separately in the M1 simulator investigation; this report does not replace that evidence.

This closes the M1 *feasibility and scope-definition* task. It does not claim that any file parser or offline importer has already passed implementation-level tests. Those are M3/M5 implementation acceptance gates.

## 2. Vehicle physics/configuration files

### 2.1 Unpacked `data/` directory

Original AC vehicle folders may contain a readable `data/` directory with INI configuration and lookup-table files. The exact manifest varies by car, mod, physics version and author. Common file families include:

| File family | Typical content | First-release treatment |
|---|---|---|
| `car.ini` | Vehicle-level physical/configuration values | Priority parser candidate |
| `engine.ini`, `power.lut` | Engine configuration and torque/power lookup data | Priority parser candidate |
| `drivetrain.ini` | Gearbox, differential and drivetrain configuration | Priority parser candidate |
| `tyres.ini` and referenced tyre LUTs | Tyre model parameters and lookup data | Priority parser candidate; unit/model semantics must be explicit |
| `suspensions.ini` | Suspension geometry, springs, dampers and related parameters | Priority parser candidate |
| `brakes.ini` | Brake configuration and torque-related values | Priority parser candidate |
| `aero.ini` and referenced aero LUTs | Aerodynamic configuration and coefficient curves | Conditional parser candidate |
| `data/setup.ini` | Available setup controls, ranges, steps and defaults where defined | Separate setup-schema parser |
| Other INI/LUT/RTO files | Electronics, fuel, damage, assists and specialised models | Incremental, capability-driven support |

**Boundary:** this is a prioritised file-family list, not a promise that every named file or key exists on every car. A modded car is eligible when its data is accessible and its structures are recognised; there is no blanket guarantee that every mod is fully supported.

Parser rules:
- Read only; never modify the source vehicle files.
- Inventory actual files, sections, keys and referenced LUTs.
- Preserve original key names, raw values and source paths.
- Parse known structures and known LUT row formats; retain unknown sections/rows as unparsed source information.
- Distinguish `missing`, `unsupported`, `unknown`, `invalid` and `validated`; never silently substitute zero or another car's value.
- Record car folder identity, source file, source hash where appropriate, parser/schema version and interpretation provenance.
- Do not turn a raw configuration value into an engineering quantity until its unit and meaning are supported by evidence.

The Assetto Corsa Japan Labs vehicle-data guide documents the principal files and describes `data.acd` as a packaged form of the data directory. It is a useful technical reference, not a guarantee of uniform mod structure: https://labs.assettocorsa.jp/documents/tutorial/car_data_build

### 2.2 INI and LUT feasibility

INI-style configuration is suitable for a conventional section/key parser, but a production parser still needs to handle real-world variations: optional sections, repeated or indexed keys, comments, whitespace, numeric notation, missing references and encoding differences. It must not assume one fixed schema for all cars.

Text LUTs are feasible as a separate parser for explicitly recognised row formats. Each parsed table must retain its source path and raw rows, validate numeric columns and ordering where required, and report unsupported shapes. Do not assume every file with a `.lut` extension has identical columns or semantics. RTO and other specialised formats remain out of the first-release commitment until representative examples are examined.

### 2.3 Packed `data.acd`

Some cars distribute physics data in a packed `data.acd` archive instead of an unpacked directory. Public tools demonstrate archive extraction, but implementation provenance and license compatibility matter. The examined `acd.py` project is GPL-2.0; it must not be copied into ApexFoundry or added as a default dependency without a separate license decision and legal review.

**First-release decision:**
- Detect the presence of `data.acd`.
- If no readable `data/` directory exists, report vehicle physics data as packed/unavailable for the current parser.
- Do not rename, move, extract, decrypt, modify or repack game archives.
- Do not ship Kunos or mod-author physics files, extracted archives or third-party car data.
- Keep any future archive-decoding work as a separately approved feasibility task, using independently reviewed implementation provenance and legal advice.

This is a scope and risk decision, not a conclusion that every form of archive inspection is unlawful. Legal review is required before changing it.

## 3. Setup data

There are two distinct inputs:

1. **Car setup definition:** `content/cars/<car>/data/setup.ini` when available. It describes which controls the car exposes and may define ranges, steps, defaults and UI metadata.
2. **User-saved setup:** commonly stored as `Documents/Assetto Corsa/setups/<car>/<track>/<name>.ini`. It records selected setup values and is not, by itself, the authoritative definition of every control.

The folder identity is meaningful: car and track folders use simulator identifiers, not necessarily display names. A saved setup must be associated with the matching car and, where applicable, track. A `generic` setup folder may also exist.

**First-release decision:** read-only import, identification, comparison and export of setup snapshots. Interpret a value against the matching car's setup definition where that definition is accessible. If the definition is missing or the value cannot be mapped confidently, show it as unresolved rather than inventing a unit, range or meaning. No write-back into the Assetto Corsa installation is included in the first release. Any future write-back requires a separate design, backup, explicit user confirmation and validation workflow.

References:
- https://configuracion.patagoniasimracing.cl/en/setups/ac_original
- https://holymod.com/en/assetto-corsa/guias/assetto-corsa-setups-guide/

These are secondary references; parser implementation must be tested against representative user files.

## 4. Offline telemetry formats

### 4.1 Native logging

Original AC does not provide the same built-in general-purpose telemetry file export as ACC. Community logging applications add capture/export workflows. ACTI and Telemetrick are identified by current format documentation as examples; their channel availability and output schema depend on the logger and configuration, not merely on the simulator.

Reference: https://wildtelemetry.app/en/formats/assetto-corsa

That reference explicitly says it has no public sample for its stated AC format verification. It is discovery evidence only, not validation of ApexFoundry compatibility.

### 4.2 Import decision matrix

| Format | Feasibility | M1 decision |
|---|---|---|
| Generic CSV | High; text-based and inspectable, but schemas vary | **First offline-import target**, with explicit profiles and preview |
| ACTI/Telemetrick CSV | Plausible CSV profiles; actual headers, metadata and units still need samples | Add a named profile only after sample validation |
| MoTeC i2 `.ld` | Technically plausible but binary, metadata-rich and potentially multi-rate | **Defer** until a real AC-generated sample and license/dependency review |
| Native replay / undocumented binary | Additional reverse-engineering and version burden | Defer |
| CSP-specific or logger-specific private formats | Optional and implementation-dependent | Defer unless a defined requirement justifies them |

A CSV extension does not define a schema. Files can vary in encoding, delimiter, decimal separator, metadata/header rows, units, channel names, sampling intervals, missing-value conventions and timebase. The first importer must:
- identify or ask the user to select a source profile;
- inspect the file safely before import;
- show a preview of detected columns, units, timebase and proposed channel mappings;
- preserve original column names and raw values;
- require explicit confirmation for uncertain mappings;
- retain unknown columns without treating them as validated engineering channels;
- reject malformed, oversized or ambiguous files with a useful explanation;
- never silently guess units or resample data during import.

For `.ld`, channels may have their own sampling rates/timebases. A future importer must preserve those source characteristics and provenance. Alignment/resampling belongs in a separate analysis operation with a declared method and uncertainty, not in an invisible import conversion.

### 4.3 Sample requirements move to implementation gates

No private or proprietary sample is required to close this M1 *feasibility* decision. Before a format profile is declared implemented/supported, M3/M5 work must obtain small, lawful representative fixtures:
- unpacked Kunos vehicle data covering the initial parser subset;
- at least one modded-car data directory with permission to inspect;
- one matching `data/setup.ini` and saved setup `.ini` pair;
- one real AC-compatible logger CSV;
- one ACTI/Telemetrick `.ld` only if MoTeC support is reconsidered.

Fixtures remain private unless redistribution permission is clear. Public tests should use synthetic/minimal fixtures or files explicitly licensed for redistribution. Do not upload entire game installations, mod collections or full private telemetry sessions.

## 5. Live telemetry boundary

The live acquisition feasibility is tracked in the AC2014 channel matrix and M1 investigation, not re-opened here. The tested original-AC shared-memory mappings and UDP RTCarInfo stream remain complementary candidates. No third-party logger is required for the initial live capture path.

The initial collector must minimise identity data. In particular, driver-name fields in protocol metadata are not needed for the initial engineering workflow and should not be read, persisted or displayed by default.

## 6. Capability, provenance and quality contract

Every vehicle parameter, setup value and telemetry channel exposed to analysis must retain:
- stable internal identifier and display label;
- source interface/file, section/key/column and original raw representation;
- raw value and normalized value separately;
- unit and conversion provenance, or an explicit unknown-unit state;
- availability/validation state: `available_validated`, `available_unverified`, `missing`, `unsupported`, `invalid` or `unknown`;
- applicable car identity, simulator build, logger/profile and session context;
- timestamp/timebase for telemetry;
- quality flags and reason when a value is rejected or withheld from calculations.

Unknown values must not become zero. A missing parameter must not be borrowed from another car. A parser recognising a file is not the same as validating every field in it. Calculations and recommendations must declare their required inputs and refuse, exclude or lower confidence when those inputs are absent, invalid or unverified.

## 7. First-release support boundary

**Included as the planned baseline**
- Read-only discovery and parsing of accessible, unpacked AC car `data/` files for a controlled, documented subset of INI and text LUT structures.
- Capability report showing which files/parameters were recognised, missing, unknown or unsupported.
- Read-only parsing of car setup definitions and user-saved setup snapshots as separate, linked schemas.
- Generic CSV import framework with explicit profiles, mapping preview, raw preservation and unit/timebase validation.
- Original AC live shared-memory and UDP acquisition as separately specified in the simulator interface design.

**Detected but not decoded in the first release**
- Packed `data.acd` when no unpacked `data/` directory is available.

**Deferred / not promised**
- Universal support for every Kunos or modded car.
- ACD decryption/extraction/repacking.
- MoTeC `.ld` import until real AC samples and parser validation exist.
- Arbitrary undocumented replay/binary formats.
- CSP-only data and logger-specific formats without representative fixtures.
- Automatic setup write-back into the simulator installation.

This boundary preserves a useful first release without depending on paid tools, cloud services, Content Manager, CSP or unreviewed archive tooling.

## 8. M1 workstream outcome and follow-up

**M1 feasibility outcome: COMPLETE.** The feasible baseline, unsupported/deferred formats, sample-dependent claims, privacy rules and implementation gates are now defined. The lack of real CSV/LD and representative vehicle-file fixtures is explicitly carried forward as an implementation acceptance dependency; it does not block the feasibility decision because no compatibility claim is being made.

Follow-up implementation work remains gated by M1 architecture approval:
- **M3:** vehicle INI/LUT inventory, parser fixtures, setup-definition and saved-setup parsing, capability report.
- **M5:** generic CSV importer, validated source profiles and import preview.
- **Future decision:** reconsider MoTeC `.ld` only when a lawful real AC-generated sample is available and dependency/provenance review is complete.
- **Separate legal gate:** any ACD decoding or reuse of third-party extraction code.

## References

- Assetto Corsa Japan Labs — vehicle data folder and principal physics files: https://labs.assettocorsa.jp/documents/tutorial/car_data_build
- Assetto Corsa Japan Labs — glossary (ACD, LUT and related file terminology): https://labs.assettocorsa.jp/documents/guide/glossary
- `acd.py` — public ACD tooling; GPL-2.0 project, reviewed as a risk reference only: https://github.com/philippkosarev/acd.py
- Original AC setup-location overview: https://configuracion.patagoniasimracing.cl/en/setups/ac_original
- Assetto Corsa setup guide: https://holymod.com/en/assetto-corsa/guias/assetto-corsa-setups-guide/
- Wild Telemetry — original AC logger formats and sample limitations: https://wildtelemetry.app/en/formats/assetto-corsa
- Kunos original-AC UDP remote telemetry protocol reproduction: https://docs.assetto.cn/en/networking/udp-remote-telemetry.html
