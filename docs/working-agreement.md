# ApexFoundry Working Agreement

## Source of truth
The GitHub repository is the permanent source of truth for approved scope, requirements, decisions, tasks, tests, and progress. Chat is for collaboration and exploration; approved outcomes must be recorded in the repository.

## Milestone discipline
- Work one milestone at a time.
- Review status and open issues at the start of each session.
- Do not start implementation before M0 approval and M1 architecture approval.
- Do not silently add features, change scope, or bypass dependencies.
- Ask before material product/technical decisions not delegated to the assistant.

## Requirement traceability
Use stable IDs such as TEL-001 and LEG-001. Each implementation task references relevant requirements and defines acceptance criteria. Tests and documentation identify what they verify.

## Definition of Done
- [ ] Acceptance criteria met.
- [ ] Relevant tests added and passing.
- [ ] Error and edge cases considered.
- [ ] Data integrity and performance considered where relevant.
- [ ] Privacy and security impact reviewed.
- [ ] Third-party license and IP impact reviewed.
- [ ] Documentation updated.
- [ ] Changes committed to GitHub and linked to task.
- [ ] Project status and next action updated.

## Testing and evidence
Prefer repeatable tests with representative simulator data. Record inputs, conditions, expected and observed results, and limitations. Never present an estimate as a measurement or an unvalidated prediction as a proven setup improvement.

## Dependency and cost discipline
Prefer platform capabilities and small, maintained dependencies. Before adding one, document purpose, alternatives, size/performance impact, maintenance, security, and license. Avoid paid services unless explicitly approved.

## Privacy and repository hygiene
This repository is public. Never commit credentials, private telemetry, personal information, proprietary game files, or third-party mod content without clear permission and review. Use synthetic or appropriately licensed sample data.

## Session checkpoint
At each session end, update status with changes, checks and results, unfinished work and blockers, decisions pending, and the exact next task.

## Communication
Explain trade-offs plainly. Present recommendations and uncertainties. Ask before irreversible actions, public releases, material scope changes, or choices with legal, privacy, or cost consequences.
