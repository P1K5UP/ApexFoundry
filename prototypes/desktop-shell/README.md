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
