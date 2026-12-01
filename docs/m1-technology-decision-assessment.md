# M1 — Technology Decision Assessment (Proposed)

**Status:** Recommendation for project-owner review; not yet an accepted technology ADR.  
**Date:** 2026-12-01  
**Scope:** Windows desktop companion, shared engineering core, browser analysis interface and local storage.

## 1. Executive recommendation

The best fit to investigate as the primary implementation stack is:

- **Desktop shell:** Tauri 2.
- **Local simulator companion:** Rust, packaged as a separate local process supervised by the desktop application.
- **Shared engineering core and UI:** TypeScript/JavaScript modules, kept independent of Tauri and browser APIs. The same core is used by the desktop WebView and the static browser application.
- **Desktop-to-companion IPC:** Windows named pipes, subject to a working prototype and access-control tests.
- **Browser product:** static, offline-capable web application hosted without a paid backend. It imports user-selected ApexFoundry project/session exports; live simulator capture remains in the desktop application for the first release.
- **Storage candidate:** SQLite-first for project metadata and initially batched telemetry storage. Benchmark append-only raw segments as an alternative if SQLite causes measured write, query or recovery problems.

This direction uses one native language for the desktop shell and acquisition service, one shared engineering implementation for both interfaces, and avoids making browser-to-localhost networking a first-release security requirement.

It is a proposed direction, not permission to start implementation. The prototype and user approval remain M1 gates.

## 2. Why the earlier .NET-first preference is no longer the leading option

The earlier technology-options document identified C#/.NET as the first companion benchmark candidate because of its Windows APIs and maintainability. Current Microsoft support documentation changes that assessment: the modern .NET 10 Windows support table lists Windows 10 only for LTSC/Enterprise editions, while Windows 11 is supported across listed editions. ApexFoundry's stated Windows 10 compatibility target may include ordinary Home/Pro installations, so a modern .NET runtime is not the safest baseline without a more specific target framework/runtime strategy.

Sources:
- https://learn.microsoft.com/en-us/dotnet/core/install/windows
- https://dotnet.microsoft.com/en-us/platform/support/policy

This does not mean a .NET application cannot run on ordinary Windows 10 in every configuration. It means the supported-runtime matrix must not be assumed to match the project's compatibility promise. A .NET Framework or self-contained strategy would need its own support and maintenance assessment.

## 3. Why Tauri 2 + Rust is the leading candidate

Tauri 2 uses the operating system's WebView2 on Windows and requires Rust plus Microsoft C++ Build Tools for Windows development. Its official prerequisites document WebView2 as the rendering layer and describes the required build tooling. Microsoft documents WebView2 Evergreen distribution and recommends checking/installing the runtime where missing.

Sources:
- https://v2.tauri.app/start/prerequisites/
- https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution
- https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/webview2

Fit for ApexFoundry:
- Rust can own Windows shared-memory mapping, UDP receive loops, timestamps, bounded queues, local persistence and process supervision.
- Tauri provides a native desktop shell while allowing the product UI and shared engineering core to remain TypeScript/JavaScript.
- The browser application can reuse the same engineering modules without embedding a separate copy of the calculations.
- The acquisition process can run independently from the WebView, so UI rendering or analysis cannot block capture.
- Rust is a single native-language toolchain for the shell integration and simulator companion rather than introducing C# plus a separate shell runtime.

Trade-offs:
- Rust has a steeper learning curve and stricter ownership/concurrency model than C#.
- Tauri still requires Microsoft C++ Build Tools to build on Windows, even if product code is primarily Rust.
- WebView2 must be detected and handled at installation/first launch.
- Rust crate dependencies, update cadence, security advisories and licenses require review.
- Named-pipe IPC and child-process supervision need a small prototype before they are accepted.

## 4. Windows 10 support and product policy

Microsoft ended general Windows 10 support on 14 October 2025. Ordinary Windows 10 installations no longer receive normal security updates; eligible consumer devices can enrol in Extended Security Updates through 12 October 2027. Windows 10 continues to run, but continued operation is not equivalent to a supported or secure operating system.

Sources:
- https://support.microsoft.com/en-us/windows/deployment/updates-lifecycle/windows-10-support-has-ended-on-october-14-2025
- https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro

Recommended ApexFoundry policy:
- Windows 11 is the primary supported desktop platform.
- Retain a compatibility target for Windows 10 22H2 where technically feasible, because the project explicitly intends to support existing AC2014 users.
- Do not claim that ApexFoundry makes an unsupported Windows installation secure.
- Document that users remain responsible for OS security updates/ESU and that some future dependencies may eventually drop Windows 10.
- Do not promise support for Windows 10 versions older than 22H2 without a compelling test case.

This is a product support policy recommendation; the project owner must approve it before it becomes binding.

## 5. Desktop/browser feature boundary

To avoid a fragile localhost API and browser private-network permissions in the first release:

**Desktop application**
- Live AC2014 connection and recording.
- Session/recording health.
- Live engineering workstation.
- Local project management, telemetry review, setup comparison and export.
- Simulator companion lifecycle.

**Browser application**
- Import explicitly selected ApexFoundry export packages.
- Offline telemetry and lap review.
- Setup comparisons, reports and project review.
- No direct simulator connection and no background telemetry access in the initial release.

Both interfaces use the same TypeScript engineering core and shared data contracts. The desktop may offer more workflows because it has the local companion, but it must not fork engineering calculations.

This does not prohibit a secured browser-to-local-companion connection in a later milestone. It simply removes that security and compatibility burden from the first release.

## 6. IPC recommendation

Use a Windows named pipe between the desktop shell and the separate local companion process for the first prototype.

Reasons:
- local machine-only communication;
- avoids exposing a listening TCP port;
- no browser CORS/private-network permission issue;
- supports a narrow typed request/event contract;
- allows the companion to outlive a WebView rendering stall, and potentially to be supervised/restarted by the desktop shell.

Prototype requirements:
- pipe ACL restricted to the current user/session;
- explicit protocol version and message size limits;
- no arbitrary filesystem path or shell-command operation;
- bounded request/response queues;
- connection loss and service restart handling;
- explicit session/capture status events;
- deterministic integration tests.

A loopback HTTP/WebSocket server is not selected for the initial desktop boundary. Reconsider only if later browser live-capture requirements justify its extra attack surface.

## 7. Storage recommendation

Start with SQLite as the first storage prototype rather than immediately designing a custom raw binary format.

SQLite's core is public domain, which is attractive for a free source-available application; verify any wrapper, extension and bundled dependency licenses separately.

Source:
- https://www.sqlite.org/copyright.html

Prototype schema should separate:
- project/session/vehicle/track/setup metadata;
- raw source samples with timestamp, source, packet ID and channel identity;
- normalized and derived values;
- analysis results and algorithm versions;
- import/export manifests and integrity metadata.

Use prepared statements and batched transactions; keep writes on a dedicated storage worker. Avoid one transaction per individual channel value. Benchmark sustained capture, query latency, database growth, crash recovery and simultaneous review while recording.

Only introduce append-only binary/columnar raw segments if measured SQLite performance or storage size fails agreed thresholds. A hybrid design remains a fallback, not a pre-emptive complexity.

## 8. Shared engineering core

Use TypeScript (compiled to JavaScript) for:
- canonical domain types;
- capability and data-quality rules;
- unit conversions where validated;
- lap/sector and channel alignment;
- telemetry analysis and engineering calculations;
- comparison and uncertainty reporting.

Keep the core free of:
- DOM and UI framework dependencies;
- Tauri APIs;
- filesystem and OS-specific APIs;
- network access;
- direct simulator interfaces.

The desktop and browser applications call the same modules. Heavy analysis runs in Web Workers or equivalent background execution in the UI runtime. The Rust companion remains responsible for simulator acquisition and durable raw capture, not duplicated engineering calculations.

## 9. Alternatives and reasons not selected as the lead

| Alternative | Reason not preferred as the lead |
|---|---|
| .NET desktop host + C# companion | Strong Windows integration, but modern .NET 10's published Windows support matrix does not align cleanly with ordinary Windows 10 Home/Pro compatibility. Could be reconsidered with a documented runtime strategy. |
| C++ companion + web desktop shell | Excellent low-level control, but increases memory-safety and maintenance burden; not justified by current measured rates. |
| Electron + Node.js | Larger bundled browser/runtime footprint and likely unnecessary for a focused Windows-first desktop product. |
| Python companion | Good for diagnostic tools, but runtime packaging and long-running capture-service deployment make it a weaker first-release default. |
| Tauri + C# sidecar | Two native toolchains without a demonstrated benefit over using Rust for the local Windows service. |
| Native Rust core compiled to WebAssembly | Technically viable but adds build/debug complexity before there is evidence that the shared TypeScript core is too slow. Keep as a future performance option. |

## 10. M1 prototype and acceptance gates

Before accepting ADR-0002, create a small, disposable technical prototype (not product implementation) that demonstrates:

1. Tauri 2 shell starts and renders the shared UI on Windows 10 22H2 and Windows 11.
2. Missing WebView2 is detected and handled with a clear install path.
3. Rust companion opens original AC shared-memory mappings read-only and receives UDP using the already validated interfaces.
4. Desktop-to-companion named-pipe communication works with user-scoped access controls.
5. The companion continues recording while the UI is intentionally stalled or restarted.
6. A synthetic replay at and above observed data rates is captured without silent loss; queue pressure is visible.
7. SQLite batch writes and representative lap/channel queries meet measured resource and integrity requirements.
8. The same deterministic engineering-core fixtures produce equivalent results in desktop and browser builds.
9. Clean packaging, shutdown, restart and interrupted-session recovery are tested.
10. All direct and transitive dependencies pass license and security review.

Use captured test summaries and synthetic/replayed data. No further on-track driving is required for this prototype.

## 11. Proposed decision

**Proposed:** Tauri 2 + Rust companion + shared TypeScript engineering core + SQLite-first local storage + Windows named-pipe IPC; desktop-only live capture for the first release; static browser app for offline import and analysis.

**Not yet accepted:** implementation stack, Windows support policy and storage/IPC contracts.

The project owner should review this recommendation. Once accepted, record it as ADR-0002 and update the M1 backlog. If the prototype fails an acceptance gate, revise the specific component rather than reopening the entire product architecture.


## 12. Security and dependency findings from follow-up research

### Tauri frontend boundary

Tauri's capabilities/permissions model can reduce frontend access to native commands and local interfaces. It is not a substitute for secure Rust command implementations: the Tauri documentation explicitly notes that insecure Rust code, overly broad scopes and incorrect command checks remain outside what the capability model can protect. Therefore:
- default-deny all native capabilities and grant only the commands needed by the primary desktop window;
- do not expose shell, arbitrary filesystem, process-launch or unrestricted network plugins to the frontend;
- define a restrictive Content Security Policy and local asset policy;
- validate every command argument and enforce authorization in Rust itself;
- treat imported project files and all simulator data as untrusted input.

Source: https://v2.tauri.app/security/capabilities/ and https://v2.tauri.app/security/

### Named-pipe ACL requirement

Windows named pipes support explicit security descriptors. Microsoft documents that the default named-pipe DACL may grant read access to Everyone and anonymous users. The prototype must therefore **not rely on the default DACL**. It must create the pipe with an explicit security descriptor restricted to the current user's logon SID (and only the minimum required rights), then test access from a different user and a different logon session.

Sources:
- https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights
- https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createnamedpipea

This is a mandatory security acceptance test, not an optional hardening improvement.

### Rust Windows API and UDP feasibility

Microsoft's Rust for Windows project provides Rust bindings for Windows APIs; its repository currently identifies MIT OR Apache-2.0 licensing. Rust's standard library includes UDP sockets and nonblocking operation. This supports technical feasibility of the proposed native service without requiring a third-party networking runtime, although the exact crate versions and their full transitive dependency trees must still be audited before use.

Sources:
- https://learn.microsoft.com/en-us/windows/dev-environment/rust/rust-for-windows
- https://github.com/microsoft/windows-rs
- https://doc.rust-lang.org/std/net/struct.UdpSocket.html

### Storage license

SQLite's core code is dedicated to the public domain. Any Rust/JS binding, optional extension, bundled library or migration tool is a separate dependency and must receive its own license and maintenance review.

Source: https://www.sqlite.org/copyright.html

## 13. Prototype security acceptance additions

Add these tests to the M1 prototype gate:
- verify the named pipe is inaccessible to Everyone/anonymous and to a different local user;
- verify the pipe is inaccessible from a different Windows logon session unless explicitly authorized;
- verify malformed, oversized and truncated IPC messages are rejected without crashing the companion;
- verify no Tauri frontend capability grants arbitrary filesystem, shell, process or network access;
- verify restrictive CSP blocks unexpected remote scripts, frames, objects and connections;
- verify a compromised/untrusted imported project cannot invoke native commands or escape its selected import/export scope;
- inventory exact Rust crates, frontend packages, licenses, versions and known advisories before approving the prototype dependency set.


## 14. Rust-first refinement — project-owner preference recorded

The project owner approved proceeding with the disposable prototype and expressed a strong preference for implementing as much of ApexFoundry as practical in Rust because live race/session monitoring makes efficiency and predictable performance important. The architecture recommendation is therefore refined from a TypeScript-first engineering core to a **Rust-first shared engineering core**.

### Revised proposed division

- **Rust native core:** canonical domain logic, telemetry normalization and validation, channel/time alignment, lap and sector processing, vehicle/setup parsing, engineering calculations, optimization, data-quality/provenance rules and storage operations.
- **Rust acquisition service:** original AC shared-memory and UDP adapters, independent receive/poll loops, timestamping, bounded queues, recording, lifecycle recovery and health reporting.
- **Rust desktop host:** Tauri backend, process supervision, local permissions, IPC and native integration.
- **Rust/WebAssembly shared core:** compile the same UI-independent Rust core to WebAssembly for browser-based offline analysis where the required APIs and performance are suitable.
- **TypeScript UI:** desktop/browser presentation, charts, controls, navigation and accessibility. It must not duplicate authoritative engineering calculations.
- **SQLite:** accessed through the Rust storage layer; UI code does not write directly to the database.

### Why this is the preferred direction

Rust allows native compiled code, explicit memory ownership and control over concurrency. It is a strong fit for continuous acquisition, bounded queues and data processing. The same Rust domain logic may also be compiled to WebAssembly, reducing the risk that browser and desktop calculations drift apart.

This is not a claim that Rust is automatically faster than every alternative in every workload. Optimized C++ can be comparable, and modern JavaScript engines can be very fast for suitable workloads. The project will measure actual ApexFoundry workloads rather than choose based on language reputation.

### WebAssembly constraints

The browser build must be treated as a distinct runtime target, not assumed to behave identically to native Rust. It has different filesystem, threading, memory and browser API constraints. The prototype must verify:
- identical deterministic fixture outputs between native Rust and Rust/WASM;
- realistic large-session analysis latency and peak memory in both targets;
- browser execution off the main UI thread for heavy work;
- graceful behaviour where browser threading/shared-memory features are unavailable;
- explicit import/export through user-selected files in the static browser application.

The native desktop build remains authoritative for live capture and local recording. The browser build is initially an offline analysis target.

### Revised prototype comparison

The prototype must compare the Rust core compiled natively and to WebAssembly against a small TypeScript baseline on representative deterministic workloads. The TypeScript baseline is a benchmark reference only, not a commitment to maintain two production calculation engines. Record throughput, latency percentiles, peak memory, startup/initialization cost and UI responsiveness. If WebAssembly is unsuitable for a specific browser workload, the product may retain the same Rust logic in desktop and provide a documented browser fallback or defer that workflow; do not silently reimplement different engineering maths in TypeScript.

### Decision status

The project owner has approved testing the Rust-first direction in the disposable M1 prototype. This does **not** yet approve the final implementation stack or authorize full product implementation. Tauri 2, native Rust core/service, Rust/WASM browser core, TypeScript UI, SQLite and named-pipe IPC remain proposed until the prototype passes its acceptance gates.
