# ApexFoundry

**Precision. Performance. Progress.**

ApexFoundry is a free-to-use, source-available racing-simulator engineering platform intended to make professional-grade racing engineering tools accessible for noncommercial use. Its initial simulator target is the original Assetto Corsa.

The platform is designed around one shared engineering core, with a dedicated desktop application and a browser interface serving different but connected workflows.

## Product

ApexFoundry is intended to bring several engineering workflows together:

- **Vehicle intelligence:** read available car configuration and setup data, identify supported parameters, and describe each car's capabilities.
- **Telemetry analysis:** import and process recorded data to compare laps, sectors, corners, driver inputs, and vehicle responses.
- **Setup engineering:** evaluate setup changes using documented calculations, simplified physical models, and repeatable simulator testing.
- **Circuit analysis:** visualize racing lines, speed, braking, throttle, steering, and performance differences around a lap.
- **Driver analysis:** assess circuit familiarity and the repeatability of a driver's laps and test feedback.
- **Live race engineering:** provide a dedicated desktop experience connected locally to an active Assetto Corsa session, showing useful live vehicle, driver, stint, and performance information.

These capabilities will be introduced in stages. The live race-engineer application, driver acclimatization model, and advanced optimization are future product areas, not features currently implemented.

## One platform, multiple interfaces

ApexFoundry will be built around an interface-independent engineering core. The intended product interfaces are:

- **Desktop application:** a dedicated engineering workstation, with the live race-engineer experience as a central use case.
- **Browser interface:** suitable for telemetry review, setup analysis, comparisons, reports, and project management.
- **Shared core:** common vehicle models, telemetry processing, calculations, optimization logic, and data structures, avoiding duplicated engineering logic.
- **Local data layer:** supported simulator integration and private-by-default local storage.

This is the product direction. Technical boundaries, packaging, communication protocols, feature allocation, and release order remain subject to architecture work. It is not a commitment to maintain two separate implementations of the same engineering functionality.

## Driver and test understanding

ApexFoundry is intended to analyse both the car and the quality of the test used to evaluate it. A future driver-acclimatization model may consider line consistency, braking and throttle patterns, corner execution, lap and sector variation, and structured driver feedback.

Circuit familiarity and test repeatability are separate measurements. A familiar driver can still produce inconsistent test runs, while consistent laps do not by themselves prove that a circuit has been fully learned or that a setup is optimal.

## Engineering principles

- Simulator validation is essential; model predictions are not guarantees.
- Vehicle support is capability-based, not based on assumptions that every car exposes the same data.
- Measurements, parsed values, calculations, estimates, and predictions are distinguished.
- Original vehicle physics files are not modified.
- Test conditions and data quality are considered when comparing results.
- User projects and telemetry remain local and private by default.
- Core functionality should not depend on mandatory paid services.

## Licensing and independence

ApexFoundry's original project code is licensed under the **PolyForm Noncommercial License 1.0.0**. It is source-available, not formally open-source under the OSI definition, because the license restricts commercial purposes. The project is free to access and use for purposes permitted by the license; commercial use requires separate prior permission from the relevant rights holder. See [LICENSE](LICENSE) for the complete terms and required copyright notice.

The license applies only to material owned by the ApexFoundry rights holder and offered under it. Third-party software, assets, data, and contributions may have separate terms; their notices and license conditions must be preserved. The project must not imply that third-party material is covered by the ApexFoundry license.

ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. Third-party trademarks and intellectual property remain the property of their respective owners.

The public repository must not contain private telemetry, personal information, credentials, proprietary game files, or third-party mod content.

## Visual identity

The interface uses a motorsport engineering aesthetic built around graphite, white, and orange. Dark mode uses graphite surfaces and light text; light mode uses white surfaces and graphite text. Orange is the accent in both. The operating-system appearance is the default, with an in-app override planned.

## Development status

The project is in its initial definition and requirements stage. The first target is a well-defined, validated foundation before implementation choices are made. The product roadmap is recorded in [docs/roadmap.md](docs/roadmap.md), and current progress is in [docs/project-status.md](docs/project-status.md).

## License

The project-owned software is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE). Read the complete license and its required notice before using, modifying, or distributing the project. Third-party components remain subject to their own licenses.
