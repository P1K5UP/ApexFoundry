# AC2014 Unified On-Track Validation Protocol

**Purpose:** finish the remaining practical AC2014 live-telemetry checks in one consolidated session, with one optional second run only if a simulator restart/reinitialization check is required. Existing standalone probe results remain valid historical evidence; this unified probe avoids repeating their separate workflows.

## Tool

[`tools/probes/Probe-AcUnifiedValidation.ps1`](../tools/probes/Probe-AcUnifiedValidation.ps1)

- Windows PowerShell 5.1; original Assetto Corsa 2014.
- No Content Manager or CSP dependency.
- Read-only shared-memory access and UDP subscription.
- No telemetry payloads or personal identifiers written to disk.
- 50 Hz target shared-memory polling, with timing and missed-slot reporting.
- Reports only observed values and statistical relationships; it does not silently assign units, axes, signs, or physical wheel positions.

## Coverage in one capture

1. **Acquisition and overlap:** shared-memory/UDP availability, packet progression, UDP receive intervals/gaps, malformed/other packets, speed/throttle/brake/RPM/gear cross-checks.
2. **Steering and vehicle dynamics:** shared-memory steer input, heading, pitch/roll, local velocity, local angular velocity and accG; correlation/regression for steering-to-yaw, heading-rate-to-yaw-rate, and velocity-derived lateral/longitudinal acceleration versus accG. The acceleration check includes the rotating-frame `omega x velocity` term under a candidate local-axis convention.
3. **Tyres and wheels:** four-wheel pressure, core temperature, wear, slip, load, angular speed, camber and suspension travel, kept as neutral W1-W4 values. No universal wear direction, unit or wheel ordering is assumed by this probe.
4. **Vehicle state:** fuel, raw gear, TC/ABS raw values, tyres-out, pit-limiter indicator, graphics status/session/lap/sector values and observed transitions.
5. **Session progression:** UDP lap-time/normalized-position resets and wraps are reported as heuristics, not authoritative event events.

## Run 1 — primary consolidated session

Use the already-tested RSS Formula RSS Supreme at Autodrom Most, unchanged setup and tyre compound. Use Practice and keep the simulator running throughout.

Suggested sequence within the 180-second capture:
- First 10–15 seconds stationary in the pits.
- Drive normally for the main portion, completing at least one full lap if practical. Include several left and right turns, ordinary braking and acceleration.
- Return to the pits for the final 10–15 seconds if practical.
- Avoid wall contacts, deliberate slides, extreme kerb strikes and deliberate tyre abuse. Do not pause, change sessions, change setup or change compound during this run.

Commands:

```powershell
Invoke-WebRequest -UseBasicParsing -Uri "https://raw.githubusercontent.com/P1K5UP/ApexFoundry/main/tools/probes/Probe-AcUnifiedValidation.ps1" -OutFile ".\Probe-AcUnifiedValidation.ps1"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcUnifiedValidation.ps1" -CaptureSeconds 180
```

Share the complete console output only.

## Run 2 — conditional restart/reinitialization check

Do not perform this automatically. Review Run 1 first. If it completes cleanly, receives valid UDP packets throughout, and all three shared-memory mappings remain readable, no second run is needed for the already-proven acquisition path.

If a fresh-process check is warranted, fully exit AC2014, relaunch it into the same car/track Practice session, then run the same probe for 60 seconds. This checks that the mappings and UDP handshake initialize cleanly after a simulator restart. It does **not** prove seamless in-process reconnection; that behaviour will remain explicitly unverified unless separately justified by an observed failure or implementation requirement.

## Interpretation and exit rules

- Steering/yaw, heading/yaw and acceleration correlations are evidence about relationships, not standalone proof of units or calibration. Weak or inconsistent results mean the channels remain raw-only.
- UDP receive gaps are host-side observations; without a reliable sequence counter they do not prove network packet loss.
- UDP/shared-memory comparisons are asynchronous and can legitimately differ around gear/input transitions.
- Pressure, temperature, wear, TC, ABS, fuel and wheel channels remain raw-only until units, scales, validity and semantics are independently supported.
- Session-state raw values and lap heuristics are not promoted to authoritative event classifications without controlled transition evidence.
- A capture that lacks a full lap or useful left/right corner variation may leave the relevant analysis inconclusive. Do not repeat the whole test for a single marginal correlation; mark that channel raw-only for the first release.

## On-track testing stop rule

After Run 1, review results against the coverage list. Run 2 only for a specific unresolved startup/reinitialization issue. Then close the practical on-track test phase. Remaining M1 work should be desk research, file-format feasibility, compatibility planning, architecture decisions, performance/security design and documentation. Do not add more driving sessions for low-priority semantic curiosity.
