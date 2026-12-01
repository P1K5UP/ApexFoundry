# ApexFoundry Development Roadmap

The roadmap groups product development into engineering stages. Later capabilities depend on reliable foundations in vehicle data, telemetry, circuit representation, and validation.

| Stage | Product area | Main outcome |
|---|---|---|
| M0 | Product definition | Define product scope, requirements, data boundaries, and engineering constraints. |
| M1 | Technical architecture | Select architecture, integration methods, data models, technology, and verification approach. |
| M2 | Application foundations | Establish the interface, local project storage, import/export, and shared data structures. |
| M3 | Vehicle intelligence | Parse supported vehicle data and build capability-aware vehicle models. |
| M4 | Circuit intelligence | Build circuit representation and map-based analysis foundations. |
| M5 | Telemetry acquisition | Implement and validate offline import and the local simulator telemetry connection. |
| M6 | Telemetry analysis | Synchronize channels and provide lap, sector, corner, and driver-input analysis. |
| M7 | Engineering calculations | Implement documented vehicle and setup calculations and validate them against simulator behaviour. |
| M8 | Setup optimization | Generate and compare candidate setups using objectives, constraints, and iterative testing. |
| M9 | Driver and race engineering | Develop driver acclimatization, test repeatability, live stint monitoring, and the race-engineer interface. |
| M10 | Release preparation | Complete security, privacy, licensing, legal, performance, and release-readiness reviews. |

## Development dependencies

Vehicle capability detection informs setup analysis. Telemetry acquisition and data quality underpin lap comparison, driver analysis, and validation. Circuit representation supports spatial comparison and corner-level analysis. The live race-engineer interface depends on a stable and well-tested session data pipeline.

Driver acclimatization and test repeatability should not be implemented as arbitrary progress bars. Their metrics need defined inputs, normalization, confounder handling, calibration, and evidence that scores correspond to meaningful repeatability or learning.

The live companion must first establish a reliable and low-overhead connection to the simulator. The available data, sampling rates, timing accuracy, and permitted access methods must be verified before the live engineering display is designed around them.

## Release conditions

A public release requires functioning and tested product workflows, documented limitations, dependency and asset license checks, privacy and security review, and appropriate legal review. No release date is implied by this roadmap.
