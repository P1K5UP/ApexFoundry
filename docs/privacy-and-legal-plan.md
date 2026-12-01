# ApexFoundry Privacy, Security and Intellectual Property

This document describes the privacy and legal constraints that apply to the application, its local companion, its data processing, and its distribution. It is a technical planning document, not legal advice or a statement of compliance.

## Data handled by the application

Depending on implemented features, ApexFoundry may process:
- vehicle configuration and setup values;
- telemetry channels and lap recordings;
- circuit position and driver-input traces;
- session, stint, car, track, and condition information;
- driver notes and structured feedback;
- locally saved projects, comparisons, and generated setup candidates.

Some of this information may be personal data when it can be linked to an identifiable user. The product should avoid collecting personal data that is not needed for its functions.

## Local-first operation

The intended default is local processing and storage. The initial product is not planned to require accounts or upload telemetry to a remote service. Any future cloud feature, shared project, or remote analysis must have a defined purpose, clear user control, documented data flows, and an appropriate legal basis.

The public source repository is not a storage location for user data. Private telemetry, personal information, credentials, proprietary game files, and mod content must not be committed.

## Browser and device storage

The application may need local browser storage for projects, settings, and imported data. Cookies are not the only form of device storage: IndexedDB, local storage, and similar technologies may be covered by applicable ePrivacy rules depending on purpose and implementation.

Storage must be assessed before implementation. Technologies strictly necessary to provide a feature requested by the user must be distinguished from optional tracking or analytics. Where consent is legally required, non-essential storage must not activate before valid consent, and users must be able to reject, customize, and later withdraw consent. Notices must accurately describe essential storage as well.

## Local companion security

The companion may read simulator data and communicate with the user interface through a local interface. Its design must:
- use the least privileges necessary;
- expose only the minimum local interface required;
- validate messages and imported data;
- avoid executing content from telemetry or vehicle files;
- document ports, protocols, permissions, and data retention;
- handle simulator shutdowns, malformed data, and interrupted sessions safely;
- avoid unnecessary network exposure.

Live capture must be tested for reliability, timing, and performance overhead.

## Third-party data and intellectual property

ApexFoundry is independent and must not imply endorsement or affiliation with Kunos Simulazioni, 505 Games, or Assetto Corsa. Third-party trademarks and intellectual property remain with their owners.

Game files, vehicle data, tracks, mods, and configuration formats may be subject to game terms, copyright, and mod author licenses. Before reading, extracting, storing, displaying, or sharing third-party content, the project must review applicable permissions and restrictions. The application must not redistribute proprietary game or mod files.

Every third-party library, font, icon, image, and other asset must have its license and attribution requirements recorded. The project software license remains undecided until these issues have been reviewed.

Draft independence notice, subject to legal review:

> ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. All third-party trademarks and intellectual property remain the property of their respective owners.

## Legal review before release

The release review must consider applicable data-protection law, ePrivacy/device-storage rules, consumer information and terms, software and asset licensing, intellectual property, accessibility obligations, and security/incident responsibilities. The applicable requirements depend on the operator, intended audience, launch markets, hosting, and actual data flows. Qualified legal advice is required before public release.

## User-facing information

Before release, prepare accurate terms of use, privacy information, storage disclosures where applicable, required operator/contact information, third-party notices, data retention and deletion information, security contact details, and clear limitations for engineering recommendations.

## Retention and deletion

Local projects and telemetry should remain under user control. The product should provide understandable ways to export and delete locally stored information. Any future remote storage must define retention, deletion, backup, and access controls before launch.
