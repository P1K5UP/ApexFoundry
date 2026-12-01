# Project Charter

## Project

**Name:** ApexFoundry  
**Domain:** Racing simulation engineering and data analysis  
**Initial simulator:** Assetto Corsa (original)

## Purpose

ApexFoundry is an engineering platform for analysing simulated vehicle behaviour and developing setup changes from vehicle data, telemetry, driver feedback, and repeatable testing.

The system is intended to bring structured race-engineering methods into a driver-facing tool. It will connect observations from the simulator with engineering calculations and clearly identified levels of evidence.

## Product capabilities

### Vehicle data

The application will inspect available vehicle configuration and setup data, identify supported parameters, and build a capability profile for each car. Kunos and modded vehicles are in scope. Support is determined by the data actually exposed by each vehicle and by applicable technical and legal constraints.

Original vehicle physics files must remain unchanged.

### Telemetry and session capture

A local companion application is planned to connect to Assetto Corsa sessions. Its intended role is to acquire available live telemetry and session information, associate it with the active vehicle, circuit, setup, and stint, and retain useful records for later analysis.

The capture scope may include lap and sector timing, vehicle state, driver inputs, tyre and suspension channels, powertrain and aerodynamic indicators, environmental conditions, session events, and setup context. Actual availability varies by simulator interface, car, and channel. The companion must record channel availability and data quality rather than imply that missing values were measured.

File-based telemetry import is also within the product scope where formats and permissions allow it.

### Driver feedback

Driver observations should be recorded against a specific session, lap, sector, corner, vehicle, and setup where possible. Structured feedback may include entry, mid-corner, and exit balance; understeer and oversteer; braking and traction behaviour; stability; and confidence in the observation.

Feedback is contextual evidence. It must not be treated as a direct sensor measurement or as a substitute for telemetry.

### Engineering analysis and setup development

ApexFoundry will combine:
- parsed vehicle and setup data;
- measured telemetry;
- structured driver feedback;
- mathematical and simplified physical models;
- comparisons between controlled test runs.

The system will generate explanations and candidate setup changes. Recommendations must identify assumptions, limitations, and supporting evidence. Simulator testing remains necessary to validate predicted effects.

### Driver and test confidence

A confidence model is planned to assess how repeatable and trustworthy the evidence behind an analysis is. Inputs may include lap-to-lap consistency, repeatability of controlled setup tests, stability of vehicle response, similarity of test conditions, telemetry quality, and consistency of driver feedback.

Confidence is not a driver rating and must not be reduced to lap time alone. Driver familiarity, test repeatability, data quality, and model confidence are separate concepts and should be represented separately where useful.

### Circuit analysis

Circuit tools are intended to display recorded driving lines and overlays for speed, braking, throttle, steering, and performance deltas. Estimated ideal lines and model-derived results must be visually distinguished from recorded and validated data.

## Operating principles

- **Evidence classification:** distinguish measured, parsed, derived, estimated, and predicted information.
- **Capability awareness:** only calculate from parameters and channels that are available and understood.
- **Repeatability:** preserve test context and compare like with like.
- **Explainability:** expose units, assumptions, data quality, and limitations.
- **Non-destructive operation:** do not alter original game or vehicle physics files.
- **Local-first privacy:** keep user data on the user's device by default.
- **Cost control:** keep the product free to use and minimize recurring infrastructure costs.

## Initial boundaries

The initial simulator target is the original Assetto Corsa. Other simulators and platforms are outside the initial release scope.

Access to packed game data, undocumented interfaces, and third-party mod content requires separate technical and legal assessment. No extraction or redistribution method is assumed to be permissible.

The project does not guarantee compatibility with every mod, data format, telemetry channel, or simulator version.

## User experience

The visual identity uses graphite, white, and orange. The dark theme uses graphite surfaces and light text; the light theme uses white surfaces and graphite text. Orange is the accent in both themes. The operating-system appearance is the default, with an in-app override. Both themes must be designed for contrast, readability, and accessibility.

## Data protection

Local processing and storage are the default design goals. Remote accounts, telemetry uploads, analytics, advertising, and optional tracking are not planned for the initial version. Any future remote capability requires a defined purpose, explicit user control, security assessment, and privacy review.

## Project completion criteria

A release must provide reliable data handling, traceable engineering calculations, documented limitations, repeatable validation, appropriate privacy and security controls, and a completed review of third-party rights and applicable legal obligations. No release may imply that model predictions are guaranteed outcomes.
