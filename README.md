# ApexFoundry

**Precision. Performance. Progress.**

ApexFoundry is an independent racing-simulator engineering application focused initially on the original Assetto Corsa. It is being developed to analyse vehicle behaviour, interpret telemetry, evaluate setup changes, and help drivers understand both the car and their own performance.

The long-term product combines a vehicle engineering toolkit with a local companion application capable of following a live simulator session.

## Product

ApexFoundry is intended to bring several engineering workflows together:

- **Vehicle intelligence:** read available car configuration and setup data, identify supported parameters, and describe each car's capabilities.
- **Telemetry analysis:** import and process recorded data to compare laps, sectors, corners, driver inputs, and vehicle responses.
- **Setup engineering:** evaluate setup changes using documented calculations, simplified physical models, and repeatable simulator testing.
- **Circuit analysis:** visualize racing lines, speed, braking, throttle, steering, and performance differences around a lap.
- **Driver analysis:** assess circuit familiarity and the repeatability of a driver's laps and test feedback.
- **Live race engineering:** connect a local companion to an active Assetto Corsa session and present useful live vehicle, driver, stint, and performance information.

These capabilities will be introduced in stages. The live companion, driver acclimatization model, and advanced optimization are future product areas, not features currently implemented.

## Driver and test understanding

ApexFoundry is intended to analyse both the car and the quality of the test used to evaluate it. A future driver-acclimatization model may consider line consistency, braking and throttle patterns, corner execution, lap and sector variation, and structured driver feedback.

Circuit familiarity and test repeatability are separate measurements. A familiar driver can still produce inconsistent test runs, while consistent laps do not by themselves prove that a circuit has been fully learned or that a setup is optimal.

## Live companion

The planned companion application will connect locally to a running Assetto Corsa session. It will collect useful session information and telemetry that is available through supported interfaces and can be accessed lawfully. Its eventual race-engineer view may include live vehicle state, driver inputs, tyres, fuel, conditions, sectors, lap comparisons, and detected trends.

Actual channels depend on simulator interfaces, car support, and data availability. Observations, inferred values, and recommendations will be identified separately.

## Engineering principles

- Simulator validation is essential; model predictions are not guarantees.
- Vehicle support is capability-based, not based on assumptions that every car exposes the same data.
- Measurements, parsed values, calculations, estimates, and predictions are distinguished.
- Original vehicle physics files are not modified.
- Test conditions and data quality are considered when comparing results.
- User projects and telemetry remain local and private by default.

## Privacy and independence

The initial product is intended to work without user accounts, telemetry uploads, advertising, or optional tracking. User data is stored locally by default. This public repository must not contain private telemetry, personal information, credentials, proprietary game files, or third-party mod content.

ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. Third-party trademarks and intellectual property remain the property of their respective owners.

## Visual identity

The interface uses a motorsport engineering aesthetic built around graphite, white, and orange. Dark mode uses graphite surfaces and light text; light mode uses white surfaces and graphite text. Orange is the accent in both. The operating-system appearance is the default, with an in-app override planned.

## Development status

The project is in its initial definition and requirements stage. The first target is a well-defined, validated foundation before implementation choices are made. The product roadmap is recorded in [docs/roadmap.md](docs/roadmap.md), and current progress is in [docs/project-status.md](docs/project-status.md).

## License

No software license has been selected. Repository contents should not be assumed to be reusable or redistributable until a license is explicitly added. Third-party software, assets, and data remain subject to their own terms.
