# M1 — Local Companion and IPC Protocol Specification

**Status:** Prototype specification for P1; not a production or public API contract.  
**Scope:** Desktop-host to local Rust companion process on Windows 10 22H2 / Windows 11.  
**Transport:** Windows named pipe only. No TCP listener or browser-accessible endpoint.

## 1. Purpose and process boundary

The desktop application is the user-facing live Assetto Corsa race-engineer workstation. The companion is a separate, UI-independent Rust process responsible for simulator-interface access and in-memory capture coordination. Durable recording remains a later prototype stage.

The desktop host supervises the companion process. The companion must not depend on the WebView remaining responsive. A frontend render stall, navigation change or window closure must not silently corrupt or block acquisition. Process supervision and capture lifecycle are native responsibilities.

The P1 transport prototype proves process startup, same-logon IPC happy path, health/version exchange, bounded framing and orderly shutdown. The current follow-on prototype adds read-only in-memory AC2014 acquisition. Neither stage implements durable telemetry recording or SQLite storage.

## 2. Named-pipe identity and access control

- Use a single local pipe name with an explicit protocol version, for example `\\.\pipe\ApexFoundry.Companion.v1`.
- Create the pipe with an explicit Windows security descriptor. Do not rely on the default named-pipe DACL.
- The DACL must grant the minimum required access to the current **logon SID**, not broadly to Everyone, Authenticated Users or all local users.
- Obtain the logon SID from the current process token's `TokenGroups` entry marked with `SE_GROUP_LOGON_ID`; do not substitute the account SID.
- Reject remote clients using `PIPE_REJECT_REMOTE_CLIENTS`.
- Do not enable handle inheritance for the pipe or token handles.
- The companion runs with the same user privileges as the desktop application; no elevation is requested.
- The desktop host must treat pipe connection failure, access denial and protocol errors as explicit unavailable/degraded states.

A successful connection from the owning logon session is necessary but not sufficient evidence of ACL correctness. Tests must attempt access from another local user and another logon session. If those environments are unavailable, record the ACL construction and inspection evidence and leave the negative access tests open.

## 3. Framing and protocol

The prototype uses a binary, length-prefixed frame to avoid introducing a JSON parser or an unnecessary serialization dependency at this stage.

All integers are unsigned little-endian. A frame is:

| Offset | Size | Field | Rule |
|---:|---:|---|---|
| 0 | 4 | payload_length | Number of bytes after this prefix; must be between 8 and 4,096 |
| 4 | 2 | protocol_version | Must equal 1 |
| 6 | 2 | message_type | Defined request/response identifier |
| 8 | 4 | request_id | Correlates response with request; nonzero |
| 12 | variable | body | Type-specific; maximum total frame payload is 4,096 bytes |

The minimum payload length is 8 bytes (version, type and request ID); the implementation must use that exact minimum. The table's length bounds therefore mean **8 through 4,096 bytes**.

Protocol version 1 message types:

| Value | Direction | Name | Body |
|---:|---|---|---|
| 1 | Host → companion | HealthRequest | Empty |
| 2 | Companion → host | HealthResponse | service state and companion build/version identifiers |
| 3 | Host → companion | ShutdownRequest | Empty; orderly shutdown request |
| 4 | Companion → host | ShutdownResponse | Empty acknowledgement |
| 5 | Host → companion | StartCaptureRequest | Empty in P1; reserved until capture coordinator exists |
| 6 | Companion → host | StartCaptureResponse | status code and explanatory result |
| 7 | Host → companion | StopCaptureRequest | Empty in P1; reserved until capture coordinator exists |
| 8 | Companion → host | StopCaptureResponse | status code and explanatory result |
| 9 | Host → companion | SessionStatusRequest | Empty |
| 10 | Companion → host | SessionStatusResponse | simulator connection/capture state |

Protocol v1 response body encodings used by the current prototype are:

- `HealthResponse`: one byte service state (`1` = ready), two-byte little-endian UTF-8 version-string length, then that many UTF-8 bytes.
- `SessionStatusResponse`: fixed 79-byte body: capture-running (u8), physics-source state (u8), UDP-source state (u8), capture ID (u64 LE), physics sample count (u64 LE), missed physics schedule slots (u64 LE), valid UDP RTCarInfo packet count (u64 LE), other/malformed UDP packet count (u64 LE), latest throttle (f32 LE), brake (f32 LE), raw gear (i32 LE), RPM (i32 LE), and speed km/h (f32 LE), latest physics read timestamp (u64 LE nanoseconds from the capture's monotonic start), and latest UDP receive timestamp (u64 LE nanoseconds from the same monotonic start). Source states: 0 not started, 1 connecting, 2 active, 3 unavailable, 4 error. When stopped, the response is all zeroes.
- `StartCaptureResponse`: 9-byte body: result code (u8; 0 accepted, 1 already active) followed by capture ID (u64 LE). Start is asynchronous: source states may initially be connecting and can later become unavailable independently.
- `StopCaptureResponse`: 9-byte body: result code (u8; 0 stopped, 1 was not active) followed by the capture ID that was stopped (u64 LE).
- `ShutdownResponse`: empty body. The service stops and joins any active acquisition workers before acknowledging shutdown.

The current disposable service implements an in-memory, read-only capture coordinator. It polls the physics mapping at a 100 Hz target and subscribes to the local AC2014 UDP stream in independent workers. It reports source health and aggregate counters, but does not persist telemetry payloads. A source may be unavailable while the other is active; status must be interpreted per source. No automatic capture resume is performed.

Unknown message types, unsupported protocol versions, invalid lengths, zero request IDs, truncated frames and trailing bytes where a message body is defined as empty must be rejected. A malformed client must not terminate the companion process. Close the offending connection and continue accepting a legitimate host connection.

This prototype's capture-active flag means the in-memory acquisition session has been requested and its workers are supervised; it does not mean durable recording is occurring or that both source transports are healthy.

## 4. Resource limits and connection behaviour

- Maximum frame payload: 4,096 bytes.
- Maximum one active host connection per companion instance.
- One request is processed at a time per connection; no unbounded task spawning.
- Reads and writes must handle partial transfers and interruption correctly.
- Apply a bounded connection/read timeout or an equivalent cancellation strategy so a client that connects and stops sending cannot pin shutdown indefinitely.
- The companion must continue to accept a new host connection after a malformed or disconnected client.
- The host must use bounded connect/read/write timeouts and must not block the UI thread.
- No arbitrary command execution, filesystem paths, URLs, simulator writes or general-purpose RPC operations are permitted.

## 5. Process lifecycle

1. Desktop host resolves the companion executable from an explicit development configuration during P1. Production packaging/path resolution is a later gate.
2. Host launches the companion without shell mediation and with no inherited unrelated handles.
3. Companion creates the secured pipe and reports readiness only after pipe creation succeeds.
4. Host connects and sends HealthRequest; it validates protocol version, request ID and response body.
5. Host exposes only typed internal operations to the Tauri command layer; the frontend never chooses a pipe name, executable path or arbitrary message bytes.
6. On normal application shutdown, host sends ShutdownRequest, waits a bounded interval, then terminates and reaps the child if it does not exit.
7. If the companion exits unexpectedly, host detects process termination, marks the service disconnected and does not silently claim capture is active.
8. Restart policy must avoid rapid crash loops. P1 records exit status and allows a deliberate bounded restart; automatic capture resumption is not permitted until recovery semantics are designed and tested.

The host must never terminate an unrelated process based on a guessed name or PID.

## 6. Required P1 tests

### Positive tests
- Companion starts and creates the named pipe.
- Host connects from the same logon session.
- Health response reports protocol version and companion version/build.
- Session status truthfully reports simulator disconnected when AC2014 is not active.
- Orderly shutdown acknowledgement and process exit complete within the configured timeout.
- Host detects forced companion termination and reports disconnected state.
- A restarted companion accepts a fresh connection.

### Protocol robustness
- Zero-length, undersized, oversized, truncated and invalid-length frames.
- Unsupported protocol version and unknown message type.
- Zero and mismatched request IDs.
- Client disconnect during header/body read and during response write.
- Slow client and client that sends no body.
- Repeated connect/disconnect and malformed-client followed by valid-host connection.

### Security
- Inspect the effective pipe DACL and confirm only the current logon SID has the intended access.
- Confirm remote clients are rejected.
- Attempt connection from another local account and another logon session; both must be denied.
- Confirm the frontend has no direct pipe or process-launch capability.
- Confirm no elevated process, TCP listener or external network dependency is introduced.

### Reliability
- Start/stop/restart loops.
- Companion forced termination while host remains open.
- Host shutdown while companion is starting or connecting.
- Companion shutdown while a request is in flight.
- No orphaned companion process after normal host exit.

## 7. P1 exit criteria

P1 is complete only when:
- companion process is launched and supervised by the desktop host;
- the host and companion exchange versioned, bounded messages over the secured pipe;
- positive lifecycle and protocol robustness tests pass;
- effective DACL evidence is recorded and negative access tests are completed or explicitly left as a release-blocking evidence gap;
- no UI-thread blocking, unbounded queues or arbitrary native capabilities are introduced;
- test results and limitations are recorded in the M1 prototype plan and issue #4.

P1 does not close storage/recovery, production capture, Windows 11 compatibility, packaging, dependency/license audit or final M1 review.
