# ApexFoundry Desktop Shell Prototype

A minimal Tauri 2 desktop shell for the ApexFoundry engineering workspace.

## Scope

- Windows desktop shell prototype
- Vanilla TypeScript and Vite frontend
- Rust/Tauri host
- System, dark and light theme presentation
- No simulator connection, telemetry processing, user-data storage, or engineering calculations yet

## Development

Prerequisites: Rust MSVC toolchain, Node.js/npm, Microsoft C++ Build Tools, Windows SDK, and WebView2 Runtime. The Rust build script generates a small Windows ICO mark locally when needed; the generated binary is ignored by Git.

```powershell
npm install
npm run tauri dev
```

Frontend production build:

```powershell
npm run build
```

Rust host check:

```powershell
cargo check
```

The desktop shell is a prototype. Its content and navigation are placeholders, not completed product features. Bundle packaging is intentionally disabled while the shell and application identity are being reviewed.


## P1 companion lifecycle integration (prototype)

The Tauri host exposes narrow commands for companion start, health/status and shutdown, plus capture start/status/stop. It launches the separate `companion-service.exe` directly (no shell), checks the protocol-v1 health response, tracks the child process, detects unexpected exit when status is refreshed, and requests graceful shutdown. Shutdown waits up to three seconds before terminating and reaping a process that does not exit. The host also requests companion shutdown when the desktop application exits.

The development executable is resolved from `../../rust-core/target/release/companion-service.exe` (or the debug target); set `APEXFOUNDRY_COMPANION_EXE` to override the path. This is a development-only resolution strategy: packaged resource installation and update lifecycle are not implemented. The frontend polls health every three seconds and only receives typed status data; it cannot access the pipe or launch arbitrary processes.

### Build and test

From `prototypes/rust-core`:

```powershell
cargo build --release --locked --bin companion-service
```

From `prototypes/desktop-shell`:

```powershell
npm.cmd run build
npm.cmd run tauri dev
```

Use the **Start companion**, **Check health**, and **Stop companion** controls in the prototype window. Confirm the companion reaches READY with version 0.1.0, status refresh remains responsive, Stop returns it to STOPPED, and starting again works. Finally close the desktop application while the companion is running; the service should exit as part of host shutdown. Reopen the app and confirm it starts cleanly again.

This integration is still a disposable M1 prototype. It now activates read-only in-memory AC2014 acquisition through the companion. It does not persist telemetry or provide durable recording. Process startup is bounded by an eight-second readiness timeout; graceful shutdown is bounded to three seconds before forced termination. Cross-logon ACL denial, remote-client rejection, slow-client resilience, app-crash orphan cleanup, packaged installation, Windows 11 and production-grade asynchronous I/O remain separate verification items.


### Live acquisition UI verification

Pull the latest `m1/rust-core-prototype` branch. Build the companion from `prototypes/rust-core` with `cargo build --release --locked --bin companion-service`, then run the desktop host from `prototypes/desktop-shell` with `npm.cmd run build` and `npm.cmd run tauri dev`. Start Assetto Corsa 2014 and enter an active session. In the desktop window, start the companion, then start capture. The Live acquisition panel should show physics shared-memory and UDP source states independently, increasing sample/packet counters, and the latest raw speed/RPM/throttle/brake/gear values. Stop capture and confirm the counters stop advancing; start again and confirm a new capture ID. Stop the companion only after stopping capture. Closing the desktop should still request companion shutdown.

The UI is an engineering integration prototype, not final workstation design. Values are latest raw samples, not a time-series view. No telemetry payloads are persisted. Do not interpret raw gear or tyre channels beyond their documented validation status.
