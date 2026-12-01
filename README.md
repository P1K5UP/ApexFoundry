# ApexFoundry

**Precision. Performance. Progress.**

ApexFoundry is an independent engineering and data-analysis platform for racing simulation. Its initial target is the original Assetto Corsa. The project combines vehicle configuration data, live and recorded telemetry, driver feedback, engineering models, and repeatable simulator testing to support vehicle analysis and setup development.

## Product scope

ApexFoundry is intended to provide:

- Vehicle configuration inspection and capability detection for Kunos and modded cars.
- Telemetry acquisition, session recording, and lap/stint analysis.
- Driver feedback capture linked to the relevant car, setup, circuit, and test conditions.
- Engineering calculations and setup comparison.
- Confidence indicators based on the consistency and reproducibility of observations and tests.
- Circuit analysis, including racing-line, speed, braking, throttle, and performance overlays.
- Setup recommendations that can be evaluated and validated in the simulator.

The product must distinguish recorded measurements from parsed configuration, calculated values, estimates, and model predictions. Recommendations are engineering aids; they are not guarantees of lap-time improvement.

## Target platform

The initial simulator is Assetto Corsa (original). Vehicle support is capability-based: available parameters and telemetry channels vary by car, mod, and session. The application must report unavailable or unsupported data rather than infer that every vehicle exposes the same information.

A desktop companion process is planned for simulator integration and live session capture. A web-first interface is under consideration. Final technologies and interfaces remain subject to architecture review and testing.

## Driver and test confidence

ApexFoundry is planned to assess the reliability of its analysis using repeatability across comparable laps and tests, consistency of vehicle response, test conditions, and structured driver feedback. This is distinct from driver pace or skill. Confidence must reflect evidence quality and disclose the factors that influence it.

## Data handling

The design target is local-first operation. Telemetry, setups, projects, and driver notes remain on the user's device by default. Remote transfer, sharing, or synchronization is not part of the initial scope and requires explicit design, user choice, and privacy review.

Do not commit personal data, private telemetry, credentials, proprietary game files, or third-party mod content to this public repository.

## Development status

The project is in **M0 — Project Charter and Requirements**. Product requirements and architecture are being defined. Application implementation has not started.

See the [project charter](docs/project-charter.md), [requirements](docs/requirements.md), [roadmap](docs/roadmap.md), [project status](docs/project-status.md), [decision log](docs/decision-log.md), [privacy and legal plan](docs/privacy-and-legal-plan.md), and [development controls](docs/working-agreement.md).

## Independence and intellectual property

ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. Third-party trademarks and intellectual property remain the property of their respective owners.

Game data, mod content, software dependencies, and other third-party materials may only be accessed, used, or distributed in accordance with applicable terms, permissions, and licenses. ApexFoundry does not intend to redistribute proprietary game or mod files.

## License

No software license has been selected for ApexFoundry. Reuse and redistribution rights must not be assumed until a license is formally chosen and published.
