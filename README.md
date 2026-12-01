# ApexFoundry

**Precision. Performance. Progress.**

ApexFoundry is an independent, local-first racing-simulator engineering project. Its initial focus is the original **Assetto Corsa**, with the long-term goal of helping drivers understand vehicle behaviour, analyse telemetry, and develop better-validated car setups.

> **Project status:** Planning and requirements (Milestone M0). No implementation has been approved or started.

## Principles

- **Engineering over guesswork:** combine vehicle data, telemetry, mathematical models, simplified physics, and in-simulator validation.
- **Local-first privacy:** user projects, telemetry, and setup data remain on the user's device by default.
- **Capability-based support:** support the parameters and channels a car actually exposes; do not assume every car or mod has identical data.
- **Transparent confidence:** distinguish measured data, parsed configuration, estimates, and model predictions.
- **Free and lightweight:** prioritize free hosting, minimal dependencies, and a near-zero operating cost.
- **Careful development:** proceed through reviewed milestones; do not skip requirements, testing, or legal and security foundations.

## Initial scope

1. Inspect and model Assetto Corsa vehicle configuration data without modifying original physics files.
2. Import and analyse telemetry and setup information.
3. Build engineering calculations and compare candidate setup changes.
4. Validate recommendations in the simulator; predictions are not guarantees of lap-time improvement.
5. Develop circuit and driving analysis, including racing-line and speed/braking/throttle visualizations, as later milestones.

Support for individual data files and telemetry channels will depend on availability, format, and legal/technical feasibility. Access to packed game data and third-party mod content requires additional review.

## Privacy and data handling

The intended default is on-device processing and storage. No account, telemetry upload, analytics, advertising, or optional tracking is planned for the initial version. Any future sharing or remote processing must be explicit, documented, and reviewed before implementation.

Do not upload private telemetry, personal information, credentials, proprietary game files, or mod content to this public repository.

## Technology direction

The project is evaluating a static web-first interface and local companion process for simulator telemetry. Specific languages, libraries, hosting details, and architecture are **not yet final decisions**. They will be selected after documented requirements and benchmarks.

## Project governance

The repository is the source of truth for approved requirements, decisions, milestones, tests, and progress. Work proceeds milestone by milestone. A feature is not considered complete until its acceptance criteria, relevant tests, documentation, and privacy/security/licensing checks have been addressed.

See:
- [Project charter](docs/project-charter.md)
- [Requirements](docs/requirements.md)
- [Roadmap](docs/roadmap.md)
- [Project status](docs/project-status.md)
- [Decision log](docs/decision-log.md)
- [Privacy and legal plan](docs/privacy-and-legal-plan.md)
- [Working agreement](docs/working-agreement.md)

## Independence and intellectual property

ApexFoundry is an independent project and is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. All third-party trademarks and intellectual property remain the property of their respective owners.

Third-party software, assets, vehicle data, and mod content must be used only in accordance with their applicable licenses and permissions. No proprietary game or mod files will be redistributed by this project.

## License

**No project software license has been selected yet.** Until a license decision is documented and approved, do not assume that repository contents may be reused, modified, or redistributed.
