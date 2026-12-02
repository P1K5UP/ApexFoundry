# M1 — Dependency, License and Runtime Inventory

**Status:** Initial inventory; legal/license review and transitive-package verification are not complete.  
**Reviewed:** 2026-12-02  
**Constraint:** No mandatory paid software, service, subscription, hosting or runtime dependency.

## 1. Inventory scope

This register covers dependencies visible in the M1 technology prototypes. It is not a complete software bill of materials (SBOM), legal opinion or release approval. A dependency is not approved merely because it builds successfully.

## 2. Rust shared-core prototype

| Dependency | Declared version | Scope / use | License status |
|---|---:|---|---|
| `rusqlite` | `=0.32.1`, feature `bundled` | Native-only SQLite binding; excluded from `wasm32` target | Must verify crate license, bundled `libsqlite3-sys`, SQLite amalgamation provenance/notices and all transitive build/runtime licenses before release |

- Lockfile: `prototypes/rust-core/Cargo.lock` is committed and pins the resolved Rust dependency graph.
- The lockfile records package versions/checksums but does not itself constitute a license review.
- The Rust core's own package metadata declares `PolyForm-Noncommercial-1.0.0`; that does not relicense third-party packages.
- The prototype currently has no other direct Rust dependencies in its core manifest.

## 3. Tauri desktop prototype

Direct Rust dependencies declared in `prototypes/desktop-shell/src-tauri/Cargo.toml`:

| Dependency | Declared version | Use | License status |
|---|---:|---|---|
| `tauri` | `2` | Desktop host/runtime | Exact resolved version and license review pending |
| `tauri-build` | `2` | Build integration | Exact resolved version and license review pending |
| `serde` | `1` | Serialization | Exact resolved version and license review pending |
| `apexfoundry-core-prototype` | local path | Shared core prototype | Project-owned prototype; not production-approved |

The repository branch does not currently contain a committed `prototypes/desktop-shell/src-tauri/Cargo.lock`. A local untracked lockfile has previously been observed in the developer workspace; verify it and commit the reviewed lockfile rather than assuming it is part of the repository.

## 4. Desktop frontend prototype

Direct packages declared in `prototypes/desktop-shell/package.json`:

| Package | Declared version | Use | License status |
|---|---:|---|---|
| `@tauri-apps/api` | `^2` | Tauri frontend API | Exact resolved version and license review pending |
| `@tauri-apps/cli` | `^2` | Development/build CLI | Exact resolved version and license review pending |
| `typescript` | `~6.0.3` | Type checking/build | Exact resolved version and license review pending |
| `vite` | `^8.0.16` | Development/build tooling | Exact resolved version and license review pending |

No committed `package-lock.json` was found at the prototype path during this review. A lockfile is required for reproducible installs and should be generated, reviewed and committed before implementation work relies on this scaffold.

## 5. Runtime and platform dependencies

- Windows 10/11 and WebView2 are platform/runtime dependencies, not paid ApexFoundry services. WebView2 presence, installation and missing-runtime behaviour have not yet been verified through a packaged clean-install test.
- The current Tauri configuration has `bundle.active = false`; the prototype is not a packaged installer.
- Rust/Cargo, Node/npm and Windows build tooling are development dependencies. Record minimum versions and CI setup in M2 build documentation.
- No cloud database, hosted backend, analytics, telemetry SaaS, mandatory account service or paid runtime service is selected.
- GitHub free-tier capabilities may be used where available, but a paid tier must not become a runtime or development requirement without explicit owner approval.

## 6. Excluded or deferred third-party code

- The examined `acd.py` vehicle archive utility is GPL-2.0 and is **not** approved for copying or inclusion as a dependency under the current project plan. Packed `data.acd` decoding remains outside first-release scope pending independent legal/provenance review.
- No Kunos or mod-author vehicle data, telemetry payloads or proprietary assets are included in this inventory or should be committed without redistribution permission.

## 7. Required completion steps

- [ ] Generate a complete Rust package/license report from the committed Cargo.lock and Cargo metadata, including target-specific, build and bundled dependencies.
- [ ] Verify all license expressions and required notices against authoritative package manifests/license files; identify incompatible or ambiguous terms for legal review.
- [ ] Generate and commit the Tauri host Cargo.lock.
- [ ] Generate and commit the frontend package-lock using the selected npm version; verify install/build from the lockfile.
- [ ] Generate a complete frontend transitive dependency/license report.
- [ ] Review security advisories and define dependency update policy.
- [ ] Record WebView2 runtime/version assumptions and packaging/install implications.
- [ ] Confirm no dependency introduces mandatory monetary cost, telemetry collection, account requirement or external data transfer.
- [ ] Obtain legal review before public release; this register is not legal advice.

## 8. Reproducible inventory commands (Windows PowerShell)

Run in `prototypes/rust-core`:

```powershell
$meta = cargo metadata --locked --format-version 1 | Out-String | ConvertFrom-Json
$meta.packages | Select-Object name, version, license, source | Sort-Object name | Export-Csv .\rust-dependencies.csv -NoTypeInformation -Encoding UTF8
```

Run in `prototypes/desktop-shell` after reviewing the dependency update/lockfile change:

```powershell
npm.cmd install --package-lock-only --ignore-scripts
npm.cmd ls --all --json | Set-Content -Encoding UTF8 .\npm-dependency-tree.json
```

The generated reports should be reviewed before committing; do not treat package metadata's license string as conclusive without checking the actual license text and notices. Keep generated reports free of local absolute paths, credentials and private information.

## 9. M1 disposition

The architecture direction is compatible with a zero-mandatory-cost strategy, but the complete dependency/license inventory is still an M1 closure gate. This document records known direct dependencies and repository lockfile gaps only. Do not mark the gate complete until the checkboxes above are resolved or explicitly carried forward by the project owner with release-blocking acceptance criteria.
