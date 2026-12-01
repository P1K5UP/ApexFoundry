# Privacy, Security, Legal and IP Plan

**Status:** Planning checklist; not legal advice and not a declaration of compliance. Appropriate professional review is required before public release.

## Privacy-by-design goals
- Process and store projects, setups, and telemetry locally by default.
- Avoid accounts and remote data collection initially unless a documented need is approved.
- No initial analytics, advertising, optional tracking, or telemetry uploads.
- Make future sharing, export, or remote processing explicit.
- Collect the minimum data needed for a stated purpose.
- Document data categories, purposes, storage, retention, deletion, and recipients.

## Browser storage and consent
Cookies are not the only form of browser storage. IndexedDB, local storage, and similar technologies may be subject to applicable ePrivacy rules depending on purpose and implementation.

Before adding storage or tracking, identify what is stored and why; distinguish storage strictly necessary for a requested feature from optional storage; obtain valid consent where legally required before activating non-essential technologies; and, where consent is required, provide clear accept, reject, and customize choices, no preselected optional categories, and accessible withdrawal. Explain essential local storage accurately too. Do not add a cookie banner mechanically without assessing actual technologies and applicable law.

## Security
- Keep credentials, tokens, private telemetry, and personal data out of source control.
- Validate imported files and handle malformed or oversized input safely.
- Never execute imported content as code.
- Apply least privilege to any local companion process.
- Bind local services only as broadly as necessary; document interfaces and threat model.
- Review dependency maintenance, advisories, and licenses.
- Define error handling, secure update practices, and vulnerability reporting before release.
- Establish backup, deletion, and incident-response expectations.

## Legal and compliance workstream
Assess applicability and obligations for GDPR and national data-protection law; ePrivacy rules for cookies/device storage; consumer information and terms; software distribution and third-party licenses; IP, trademarks, reverse engineering, and game/mod terms; accessibility where applicable; and security/incident obligations. Project operator, audience, hosting, and data flows affect applicability. Obtain qualified legal advice for intended launch markets.

## Intellectual property and third-party content
- ApexFoundry is independent and must not imply official affiliation with Kunos Simulazioni, 505 Games, or Assetto Corsa.
- Do not redistribute proprietary game files, car data, tracks, or mod content.
- Review game terms and mod author permissions before parsing, extracting, storing, displaying, or sharing third-party content.
- Review dependencies, fonts, icons, images, and other assets for license compatibility and attribution.
- Do not select a project software license until ownership and third-party constraints are reviewed.

Draft independence notice, subject to legal review:

> ApexFoundry is an independent project. It is not affiliated with, endorsed by, sponsored by, or officially connected to Kunos Simulazioni, 505 Games, or the developers of Assetto Corsa. All third-party trademarks and intellectual property remain the property of their respective owners.

## Documents to prepare before release
Terms of use; privacy notice; cookie/device-storage notice if applicable; required operator/contact information; third-party notices and dependency/license inventory; IP and independence disclaimer; data retention/deletion and security/incident procedures; and user-facing limitations and engineering disclaimer.

## Release gate
Before public release, complete documented privacy/data-flow review, security review, dependency/license audit, IP/terms review, and appropriate legal review. Record unresolved risks and do not release with critical issues.

## Open questions
Who operates the public service, if any? Which countries are targeted? Will the product remain fully static/local? What exact storage and local network interfaces will be used? What do applicable Assetto Corsa terms permit? What contact channel will handle privacy and security reports?
