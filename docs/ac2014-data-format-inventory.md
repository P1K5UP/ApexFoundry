# AC2014 Vehicle, Setup and Offline Telemetry Format Inventory

**Status:** Preliminary desk research; not yet an implementation specification  
**Scope:** Original Assetto Corsa (2014), not Assetto Corsa Competizione  
**Related task:** [Issue #5](https://github.com/P1K5UP/ApexFoundry/issues/5)

## 1. Findings at a glance

| Data family | Observed format/location | Initial feasibility | Proposed first-release treatment |
|---|---|---|---|
| Unpacked vehicle physics | Plain-text INI files and lookup tables under a car's `data/` directory | High for files actually present and readable; per-car schema/capabilities vary | Read-only, capability-based parser |
| Packed vehicle physics | `data.acd` under the car folder | Exists in AC ecosystem; contents may be encrypted/packed and version/mod dependent | Treat as opaque initially; no decoder or extraction until legal and technical review |
| User setup | `Documents/Assetto Corsa/setups/<car>/<track>/*.ini`; generic setups may also exist | High for accessible INI files, but keys/options vary by car | Read-only setup parser with unknown-key preservation |
| Live telemetry | AC2014 shared memory and UDP remote telemetry | Directly demonstrated on the user's installation in M1 | Local companion acquisition path; already investigated separately |
| Offline telemetry | ACTI MoTeC i2-compatible `.ld`; third-party tools also report CSV export | Plausible, but actual samples and schemas are not yet independently validated in this project | Start with well-described CSV imports; evaluate ACTI `.ld` after obtaining lawful sample files |
| Third-party logger exports | CSV and potentially other vendor-specific formats | Highly dependent on exporter, channel naming, units, sampling rates and metadata | Import adapters only when a documented/testable sample exists |

This is a feasibility inventory, not a promise that every modded car exposes every parameter. Parser output must describe what was actually found, not fill missing fields with guesses.

## 2. Vehicle physics data

A community technical reference for original Assetto Corsa describes the unpacked `data/` folder as the location for vehicle behaviour/configuration and identifies common files including:

- `car.ini`: vehicle dimensions, mass/fuel and steering-related configuration.
- `engine.ini` and `power.lut`: engine configuration and power/torque lookup data.
- `drivetrain.ini`: drivetrain, gear and differential configuration.
- `tyres.ini`: tyre configuration and related curves.
- `suspensions.ini`: suspension geometry and spring/damper configuration.
- `brakes.ini`: brake configuration.
- `aero.ini`: aerodynamic configuration.
- Additional INI/LUT files may exist depending on vehicle and mod.

Reference: [Assetto Corsa Japan LABS — vehicle data folder](https://labs.assettocorsa.jp/documents/tutorial/car_data_build). It also notes that a packed `data.acd` may take precedence over an unpacked `data/` folder in standard AC, so file presence alone does not establish which data the simulator is actually using.

### Parser rules

1. Read only files the user has access to and explicitly selects or authorizes.
2. Do not assume every file exists, every section/key exists, or every value uses the same units across cars/mods.
3. Preserve source filename, section/key, raw value, parsed value, parser version and confidence/provenance.
4. Unknown keys and sections must be retained as unknown metadata or reported, not silently discarded.
5. Keep original values immutable in the analysis model; derived/normalized values are separate.
6. Do not write modified physics files into the game installation as part of the initial product.

## 3. Packed `data.acd`

The ecosystem contains community tools that claim to decode Kunos `data.acd` archives, and community software describes Kunos car data as encrypted. This establishes that technical decoders exist; it does **not** establish permission for ApexFoundry to decrypt, extract, redistribute or rely on those contents.

**Initial boundary:** detect and identify `data.acd`, report its presence and metadata that can be obtained without circumvention, but do not implement decryption/extraction in the first parser scope. Revisit only after legal review of applicable law, game EULA, rights-holder permissions and the project's license obligations. Never commit game or mod archives, extracted proprietary files, or decryption keys to the public repository.

Reference for ecosystem existence only: [Live Telemetry community project](https://github.com/albertowd/live-telemetry) describes a custom `data.acd` decoder and fallback to unpacked `data/`. This is not treated as legal authority or a recommendation to copy its decoder.

## 4. User setup files

Community setup tooling documents original AC setups as INI files stored under the user's Documents tree, organized by car and track, with generic setup folders also used by AC tooling. Example path:

```text
Documents/Assetto Corsa/setups/<car>/<track>/<setup-name>.ini
```

References:
- [GO Setups — setup location and car-specific folders](https://support.gosetups.gg/hc/en-gb/articles/34402943528338-Setups-Not-Appearing-in-Assetto-Corsa)
- [Rgosh/ac-setups — importer and field mapping example](https://github.com/Rgosh/ac-setups)

The second reference is particularly useful as a warning: it describes translating AC setup keys into a separate normalized schema and cautions that values can be represented as game-specific steps rather than physical engineering units. Therefore:

- Preserve raw setup key/value pairs.
- Resolve labels, units, ranges, steps and direction from the actual car's setup definitions where legally and technically available.
- Distinguish an in-game click/step value from a physical quantity (for example, do not interpret an arbitrary anti-roll-bar step as N/m).
- Treat unsupported or unknown setup keys as opaque, not as zero.
- Compare setups only when car identity, setup schema and units are compatible.

## 5. Offline telemetry

Original AC2014 has live telemetry interfaces, which ApexFoundry has already tested. Offline log files are a separate question: community references identify ACTI as a third-party logger producing MoTeC i2-compatible `.ld` files. A telemetry-format catalogue also reports that Telemetrick can export MoTeC and CSV, but those exports depend on third-party software and its available channels; this is not native AC2014 file output.

References:
- [ACTI on OverTake — original AC telemetry logger](https://www.overtake.gg/downloads/acti-assetto-corsa-telemetry-interface.3948/)
- [Wild Telemetry — original Assetto Corsa format notes](https://wildtelemetry.app/en/formats/assetto-corsa)
- [TrackTelemetryConverter — ACTI .ld and generic CSV input support](https://github.com/BoYanZh/TrackTelemetryConverter)

The format catalogue explicitly notes that its AC `.ld` support had not been verified there with a public sample. ApexFoundry must independently validate any reader against lawful sample files and compare parsed channels with known metadata before declaring support.

### Proposed offline-import sequence

1. **Generic CSV with an explicit mapping/profile:** lowest-friction initial target, provided timestamps, channel names, units, delimiter, decimal convention and metadata can be identified or supplied.
2. **ACTI MoTeC `.ld`:** investigate as a valuable AC-specific import path, but require representative sample files, documented channel mapping and parser validation before committing to support.
3. **Other exporters:** add only through separate adapters with provenance and versioned format profiles. Do not assume every CSV or MoTeC file has the same schema.

No third-party exporter, Content Manager or CSP component becomes a mandatory ApexFoundry dependency by virtue of supporting its output format.

## 6. Canonical parser result model

Every parser/import adapter should produce a capability-aware result with:

- Source identity: simulator, car ID, track ID, source file/logger and exporter version when known.
- Source provenance: file path or import name, source channel/key, raw value and source timestamp.
- Normalized value: numeric/string representation, normalized unit (only when verified), and conversion record.
- Capability state: `available`, `missing`, `unsupported`, `unknown`, or `invalid`.
- Confidence/evidence: `verified`, `reference-derived`, `inferred`, or `unverified`.
- Warnings: malformed values, missing metadata, unsupported version, unit ambiguity, duplicate channels, gaps and suspicious outliers.

The exact type definitions belong in the M1 data-model specification. This document establishes the required distinctions, not the final schema.

## 7. Open questions and next desk work

- Confirm exact setup search precedence, including generic setups and per-track setup directories, against the installed AC2014 version.
- Build a non-proprietary inventory of setup keys and metadata from a user-authorized sample without committing the sample.
- Establish whether a lawful ACTI `.ld` sample can be obtained for parser feasibility testing.
- Compare CSV exporter schemas and identify a minimal import contract.
- Verify which unpacked physics files and keys are actually present across a small, permissioned sample set of Kunos and mod cars; do not infer universal availability from one vehicle.
- Complete legal review of any operation that would inspect or extract packed/encrypted game data.

## 8. Current recommendation

Proceed with an initial read-only parser architecture for accessible setup INI files and unpacked vehicle physics INI/LUT files, using capability detection and raw-value preservation. Treat packed `data.acd` as opaque pending legal review. For offline telemetry, design a generic CSV adapter first and keep ACTI `.ld` as a separately validated candidate.

Do not start implementation until the sample-based inventory, legal boundary and M1 architecture decision are approved.
