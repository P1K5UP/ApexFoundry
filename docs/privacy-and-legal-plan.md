# Privacy, Security and Intellectual Property Requirements

**Status:** Product requirements and release controls. This document is not legal advice and does not establish legal compliance.

## Data categories

The product may process:
- vehicle configuration and setup information;
- telemetry and simulator session records;
- lap, sector, stint, and circuit references;
- driver inputs and vehicle-state channels;
- structured driver feedback and notes;
- test conditions and analysis results;
- application preferences and locally stored projects.

The exact data set depends on simulator interfaces, vehicle capabilities, and user actions.

## Data handling model

The intended default is local processing and local storage. The initial product is not planned to require an account or transmit telemetry to a remote service.

Any future remote feature must define:
- the purpose and legal basis for processing;
- the data categories and recipients;
- the transfer and storage locations;
- retention and deletion behaviour;
- security controls;
- user controls and any required consent.

Private telemetry, driver notes, personal data, credentials, and proprietary game or mod content must never be committed to the public source repository.

## Local companion security

The companion application will interface with a running simulator and transfer session data to the local analysis application. Its architecture must minimize privileges, limit network exposure, validate incoming data, and clearly identify active capture. It must not expose a remotely accessible service by default.

Imported files and simulator-provided values are untrusted input. Parsing must account for malformed, incomplete, oversized, or unexpected data. Imported content must never be executed as code.

## Browser storage and consent

Cookies are not the only form of device storage. IndexedDB, local storage, and similar technologies may be regulated depending on their purpose and implementation.

Storage mechanisms must be assessed against applicable ePrivacy requirements. Where consent is legally required, non-essential technologies must not activate before valid consent. Consent controls must provide clear choices, including rejection and withdrawal. Storage that is strictly necessary for a user-requested feature must be assessed and explained accurately.

## Intellectual property

ApexFoundry is an independent project and must not imply affiliation with Kunos Simulazioni, 505 Games, or Assetto Corsa.

The project must not redistribute proprietary game files, vehicle data, track assets, or mod content without appropriate rights. Access to packed data, reverse engineering, extraction, and use of undocumented interfaces require separate assessment against applicable law, game terms, and mod author permissions.

Every third-party library, font, icon, image, and other asset must have its license and attribution requirements recorded. A project software license must not be selected until ownership and third-party obligations have been reviewed.

Draft independence notice, subject to legal review:

> ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. All third-party trademarks and intellectual property remain the property of their respective owners.

## Required release documentation

Before public release, prepare and review applicable terms of use, privacy notice, device-storage notice, operator/contact details, third-party notices, dependency and asset license inventory, data retention and deletion procedures, security and incident procedures, and engineering limitations.

## Release controls

Public release requires documented privacy and data-flow assessment, security review, dependency and license audit, intellectual-property review, and appropriate legal advice for intended launch markets. Unresolved critical risks block release.

## Applicable legal areas

The project must assess applicable data protection law, including GDPR where relevant; ePrivacy rules for device storage; consumer and online-service requirements; software and content licensing; intellectual-property and trademark restrictions; accessibility obligations; and security or incident-reporting requirements. Applicability depends on the operator, audience, jurisdiction, hosting, and actual data flows.
