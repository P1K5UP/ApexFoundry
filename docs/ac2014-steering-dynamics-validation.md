# AC2014 Steering and Vehicle-Dynamics Convention Validation

**Purpose:** establish whether selected original Assetto Corsa shared-memory fields can be converted into reliable steering, motion and acceleration channels. Until this validation passes, these fields remain raw telemetry and must not drive engineering calculations.

## Evidence-led hypotheses

The tested installation is AC 1.16.4 / shared-memory version 1.7. An independent AC1 reader publishes a pack-4 layout for the 1.16.x physics page, including `localAngularVel` and `localVelocity`, and describes:
- car-local axes as X=left, Y=up, Z=forward;
- world velocity as metres per second;
- `accG` as body-local acceleration in g;
- `steerAngle` as a normalized input;
- heading as radians, while explicitly treating heading zero/sign and pitch/roll signs defensively.

Reference implementation (community project, not Kunos documentation and not an ApexFoundry validation): https://github.com/raduedu/Project-MV/blob/main/mv/ac/bridge/shm_layout.py and https://github.com/raduedu/Project-MV/blob/main/mv/ac/bridge/telemetry.py

These details are **test hypotheses only**. ApexFoundry will independently validate them on its recorded AC2014 build. In particular, do not copy the reference project's axis transforms or steering sign into product code without local evidence.

## Diagnostic

Added [`tools/probes/Probe-AcDynamicsConvention.ps1`](https://github.com/P1K5UP/ApexFoundry/blob/main/tools/probes/Probe-AcDynamicsConvention.ps1).

The read-only PowerShell 5.1 probe samples the physics mapping at a monotonic 50 Hz target. It reports:
- raw steering, speed, heading, pitch, roll, acceleration, local velocity and local angular velocity ranges;
- correlation and regression slope for heading derivative versus local yaw angular velocity;
- steering input versus local yaw angular velocity during moving/turning samples;
- lateral and longitudinal acceleration cross-checks, including the rotating-body-frame correction `a_body = d(v_body)/dt + omega x v_body`.

It creates no files, does not read player identity, does not write to simulator memory, and does not require UDP, Content Manager or CSP. The probe's layout offsets are based on the independent AC1 1.16.x reference and require confirmation against the user's live build.

## One controlled capture

Use the already-tested RSS Formula RSS Supreme at Autodrom Most, unchanged setup, Practice session. No need to change car, track, compound or setup.

Run the probe from the pits, then drive normally for the capture:
- include several left and right turns;
- include ordinary acceleration and braking;
- avoid wall contacts, deliberate slides, kerbs at extreme angles and other impact events;
- do not pause or change session during the capture.

Command:

```powershell
Invoke-WebRequest -UseBasicParsing -Uri "https://raw.githubusercontent.com/P1K5UP/ApexFoundry/main/tools/probes/Probe-AcDynamicsConvention.ps1" -OutFile ".\Probe-AcDynamicsConvention.ps1"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ".\Probe-AcDynamicsConvention.ps1" -CaptureSeconds 60
```

Share the complete console output only. No telemetry files are requested.

## Acceptance and interpretation

- Packet IDs must progress; sample cadence and missed deadlines must be reported.
- Correlation sign establishes whether two measured channels move in the same or opposite direction over the capture; it does not by itself establish the physical meaning of either channel.
- Regression slope helps test scale. A plausible correlation with an implausible slope is not a pass.
- A successful acceleration comparison supports the proposed axes/units only for the tested car/build and operating conditions.
- Steering-to-yaw correlation is a dynamic sign check, not a steering-ratio or road-wheel-angle calibration.
- Heading derivative versus angular velocity checks rate/sign consistency, not absolute heading zero.
- If a check is weak, noisy or inconsistent, keep that channel raw-only. Do not force a unit or sign convention to make it fit.

## Scope after this test

This capture targets steering and dynamics only. It does not settle UDP steering-field semantics, pitch/roll signs on a controlled incline, tyre pressure/temperature units, tyre-wear behaviour, session lifecycle, or UDP reconnect/reliability. Those remain separate M1 evidence items.
