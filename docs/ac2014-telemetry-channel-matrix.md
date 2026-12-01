# AC2014 Live Telemetry Channel-Coverage Matrix

**Status:** M1 investigation artifact — preliminary, based on the developer's AC2014 test installation and the references below.

**Test baseline:** original Assetto Corsa (2014), reported Steam Build ID 14923034 and AC version 1.16.4, Windows 10. Content Manager and CSP are present in the reported environment but are not assumed dependencies. Results cover one installation and do not establish compatibility across all cars, tracks, builds, or operating systems.

## Evidence labels

- **Validated:** directly read during a controlled test with plausible response. Marked **cross-checked** where compared with the overlapping channel from the other interface.
- **Observed; interpretation open:** values were received, but units, semantics, range, boundary behaviour, or usefulness remain uncertain.
- **Documented only:** present in historical protocol or structure references, but not yet exercised by an ApexFoundry probe.
- **Not established:** current evidence does not establish whether the interface exposes the channel reliably or how to interpret it.

A documented field is not automatically a supported ApexFoundry feature. Production use requires field-level validation, units, validity rules, provenance, and compatibility handling.

## Channel coverage

| Channel / information group | UDP remote telemetry | Windows shared memory | Current assessment |
|---|---|---|---|
| Connection and packet progression | Handshake response and continuous 328-byte RTCarInfo stream received; 29,936 valid packets in the 240-second capture | Physics and graphics packet IDs read; both advanced in all 150 observations of the 15-second sampler | **Both validated for basic availability/progression.** UDP loss, reordering and reconnect behaviour remain unmeasured. |
| Vehicle speed | km/h parsed; cross-checked against shared memory | speedKmh read and repeatedly sampled | **Both validated and cross-checked.** Latest combined capture (600 pairs): mean absolute difference 0.114 km/h. |
| Throttle / accelerator | Parsed 0–1; cross-checked | gas read and repeatedly sampled | **Both validated and cross-checked.** Latest combined capture (600 pairs): mean absolute difference 0.002; maximum 0.280. |
| Brake input | Parsed 0–1; cross-checked | brake read and repeatedly sampled | **Both validated and cross-checked.** Latest combined capture (600 pairs): mean absolute difference 0.001; maximum 0.031. |
| Clutch input | Parsed, but remained fixed at 1.000 in the latest capture | Present in some shared-memory physics references; not read by our current probe | UDP **observed; interpretation open**. Shared-memory coverage documented only. |
| Gear | Raw gear parsed; cross-checked | Encoded gear read and repeatedly sampled | **Both validated and cross-checked.** Latest combined capture: 3 mismatches in 600 pairs. Mapping: 0 reverse, 1 neutral, 2 first; asynchronous sampling can produce transition mismatches. |
| Engine RPM | Parsed and cross-checked | rpms read and repeatedly sampled | **Both validated and cross-checked.** Latest combined capture (600 pairs): mean absolute difference 25.837 RPM; max 800.945 RPM. |
| Steering | UDP steer field parsed; values ranged from -203.715 to 130.860 in the latest combined capture | steerAngle returned varying values in the shared-memory probe; offset 24 | Both **observed; field relationship, units/scale and sign open**. The different observed ranges mean the fields must not be treated as interchangeable. Focused sign/dynamics validation is now prepared. |
| Fuel quantity | Not listed in the historical RTCarInfo field layout | fuel read and changed plausibly during snapshots and repeated sampling | Shared memory **validated for basic read and dynamic response**. UDP fuel availability is not established by the documented RTCarInfo layout. |
| ABS / traction-control state | ABS enabled/action and TC enabled/action flags documented | abs and tc fields documented in physics structure; exact semantics require care | **Documented only** on both. Do not equate similarly named fields without checking semantics. |
| Pit state / limiter | In-pit and engine-limiter flags documented | Pit limiter and pit-lane state documented across physics/graphics structures | **Documented only** on both. |
| Acceleration / G forces | Vertical, horizontal and frontal acceleration documented | Three accG channels varied; velocity-vector magnitude independently supports m/s for the world velocity fields | Shared memory **observed; axes, sign conventions, scale and alignment open**. A focused body-frame acceleration cross-check is prepared. UDP remains documented only. |
| Velocity / vehicle orientation | Car coordinates and slope documented; velocity vector not established in the UDP summary used here | Three world-velocity components plus heading, pitch and roll varied; velocity magnitude ×3.6 agrees closely with speedKmh on one capture | Velocity-vector **unit/magnitude hypothesis strongly supported** on tested capture; axes, signs, orientation convention and local/world transforms remain open. UDP remains documented only for listed fields. |
| Wheel speed / rotation | Wheel angular speed for four wheels documented | Four-wheel angular speed returned varying values | Shared memory **observed; units and wheel ordering open**. UDP documented only. |
| Tyre slip / grip behaviour | Slip angle, contact-patch slip angle, slip ratio, tyre slip, ndSlip, load, Dy and Mz documented | Four-wheel slip and load returned varying values | Shared memory **observed; interpretation, units and wheel ordering open**. UDP remains documented only for these channels. |
| Tyre condition / temperature | Tyre dirt, camber, radius, loaded radius and suspension height documented; core temperature/pressure/wear not established in the protocol summary | Wear, dirt, core temperature, pressure and camber returned values; dirt remained zero | Shared memory **observed; units, scales, validity and temperature/wear semantics open**. UDP remains documented only for its listed tyre fields. |
| Suspension | Suspension height documented in UDP | Four suspension-travel channels returned varying values | Shared-memory travel **observed; units and reference position open**. UDP height is documented only and is not interchangeable. |
| Aero / DRS | No direct aero load or DRS channel established in the RTCarInfo field list used here | DRS field documented; aero load not established | Shared memory DRS documented only. Aero load availability remains unestablished. |
| Damage | Not established in the UDP field list used here | Car damage array documented | Shared memory documented only. |
| Lap timing and lap count | Current, last, best lap time and lap count documented; current lap-time field parsed but produced very small boundary values (minimum 2 ms) | Graphics page documents current/last/best times, integer time values and completed laps | UDP full-lap timer reset behaviour **preliminarily observed** (two heuristic resets in latest capture), but field boundary semantics need investigation. Shared-memory lap transitions not yet validated. |
| Track position / lap progression | Normalized track position parsed; two likely wraps observed in 240-second Spa capture | Normalized car position and car coordinates documented; not yet sampled by our probe | UDP **preliminary PASS for full-lap progression**. Shared memory documented only for these fields. |
| Sector index / sector timing | Not established in the RTCarInfo summary used here; spot/lap events documented separately | Current sector index, last sector time and sector count documented; sector index read in snapshots | Shared memory sector field **read successfully**, but sector transitions and timing not validated. |
| Session status / session type / race position | Handshake includes basic car/track identity; RTCarInfo includes in-pit state and lap count. Full session lifecycle not established | Graphics page documents simulator status, session type, position, time left, pit state and completed laps | Shared memory has broader documented session-state coverage. Status/session values were read in snapshots but lifecycle transitions are not validated. |
| Static car / track metadata | Handshake response provides car and track identity (also contains driver identity; ApexFoundry should avoid collecting personal identity unless strictly necessary) | Static page documents AC/SM versions, car model, track, session/car counts, sector count and car capability values | Both have documented identity metadata; shared-memory AC/SM version, car model and track were read successfully. Avoid player-name fields. |
| Car capability values | Not established in the RTCarInfo packet | Static page documents max torque, max power, max RPM, max fuel, suspension travel and tyre radius | Shared memory documented only; verify availability and units on representative cars. |
| Lap / spot events | Separate SUBSCRIBE_SPOT event subscription documented | Graphics page exposes lap/sector state fields, but event semantics not established | UDP event route documented only; not yet tested. |
| Track coordinates / map reconstruction | Car coordinates, normalized track position and slope documented | Car coordinates and normalized position documented | Both documented only. Coordinate frame, scale, handedness, origin and track-map alignment require validation. |

## What the evidence says today

1. **UDP is a viable live-stream candidate.** The handshake and continuous packet stream work on the test installation. Speed, throttle, brake, RPM and gear agree closely with nearby shared-memory reads.
2. **Shared memory contributes channels not established in UDP RTCarInfo.** Fuel is the clearest example already read successfully. Its graphics and static pages also expose session, sector, lap and car-capability metadata.
3. **The two interfaces are likely complementary.** Current evidence does not justify choosing UDP alone or shared memory alone. A combined adapter may be warranted, but only after remaining channel coverage and reliability are tested.
4. **Documentation is not validation.** Most wheel, tyre, suspension, damage, orientation, session and car-capability fields remain untested.
5. **Do not use anomalous values without guards.** Clutch is fixed at 1.000 in the latest capture; steering scale is unknown; lap-time samples include values near zero. These require validity and boundary rules before entering the canonical telemetry model.

## Current confidence by interface

| Interface | Confirmed on this installation | Important unresolved areas |
|---|---|---|
| UDP remote telemetry | Handshake, continuous 328-byte packet stream, packet progression, selected driver inputs, speed/RPM/gear cross-check, preliminary full-lap position/timer progression | Loss/reordering, reconnect, long-duration stability, semantics/units beyond the cross-checked subset, tyre/wheel fields, lap event semantics, anomalous clutch/steering/lap-time values |
| Shared memory | Three mappings accessible; selected physics/graphics/static fields readable; repeated physics/graphics packet progression; selected dynamic values respond plausibly | Full structure/version validation, remaining physics/graphics/static channels, synchronization, session/lap/sector transitions, stale reads and recovery behaviour |

## Next validation work

Proceed in this order:

1. **Targeted field-validation probe:** extend read-only diagnostics to sample a small, high-value subset of currently untested shared-memory channels (for example fuel, steering, G forces, wheel slip/load, tyre pressure/temperature/wear, suspension travel, damage and DRS/TC where present). Do not dump player identity fields.
2. **UDP field semantics:** investigate clutch, steering scale and lap-time boundary behaviour. Compare with shared memory where a genuinely equivalent field exists; otherwise use controlled states and known units.
3. **Session and lap lifecycle:** validate start, pause, replay, pit entry/exit, sector changes, completed-lap transitions, finish and simulator shutdown. Use shared-memory graphics and UDP spot events where available.
4. **Sustained capture:** measure packet gaps, sequence/counter behaviour, timestamp jitter, disconnect/reconnect recovery and resource overhead during a longer representative session. Receiver packet rate is not the simulator's guaranteed internal update rate.
5. **Architecture decision:** select UDP, shared memory, or a combined acquisition strategy only after these results and channel coverage have been reviewed.

All probes remain investigation tools, not product implementation. They must be read-only, avoid collecting unnecessary personal identity, and keep private telemetry out of the public repository.

## References

- [Original AC UDP remote telemetry protocol reproduction, attributed to Kunos (2014)](https://docs.assetto.cn/en/networking/udp-remote-telemetry.html) — RTCarInfo and spot-event protocol fields; historical protocol, not a guarantee of current field validity.
- [Original AC shared-memory reference (updated 25 April 2016)](https://www.assettocorsamods.net/threads/doc-shared-memory-reference.58/) — physics, graphics and static structure definitions and field names.
- [Assetto Corsa Japan Labs shared-memory reference](https://labs.assettocorsa.jp/documents/reference/shared_memory) — alternate field/structure summary.
- [CSP ecosystem sim_info.py](https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py) — concrete _pack_=4 shared-memory reader reference; CSP ecosystem source, not a substitute for testing the base simulator.
- [MacManley/assetto-corsa-udp](https://github.com/MacManley/assetto-corsa-udp) — contemporary independent UDP implementation reference; corroborative only.

Third-party references are research inputs. Do not copy implementation code or assets without reviewing provenance and license.


## Additional shared-memory physics probe — observed channels

A 20-second read-only capture returned 297 samples and 297 distinct physics packet IDs, with no non-increasing transitions. The following additional shared-memory channels were observed with varying values on the test installation:

- Steering angle; three velocity components; three acceleration/G channels; heading, pitch, roll and centre-of-gravity height.
- Four-wheel slip, load, pressure, angular speed, camber and suspension travel.
- Four-wheel tyre wear and core temperature.

Tyre-dirt values remained zero. DRS, tyres-out, pit limiter and damage values remained zero; TC and ABS each remained at 0.120.

**Evidence classification:** these fields are now **observed on the test installation**, not fully validated for production interpretation. Aggregate ranges and variation do not establish units, scaling, axes, wheel ordering, validity rules, or correctness across cars/builds. In particular, do not treat TC/ABS 0.120 as Boolean states. Constant values in this capture do not validate their event/state behaviour. Steering-angle units, velocity/G axes, wheel/tyre units, wear and temperature semantics, and suspension travel interpretation remain open.

This result strengthens the case for retaining shared memory as a complementary acquisition source. It does not by itself establish that every listed channel is ready for use in ApexFoundry's canonical telemetry model.



## Velocity-vector consistency — validated magnitude/unit relationship on test capture

A 30-second read-only shared-memory capture compared `speedKmh` with `sqrt(velocityX² + velocityY² + velocityZ²) × 3.6`.

- Samples compared: 479; non-finite samples skipped: 0.
- Shared-memory speed: 0.001–173.490 km/h; mean 78.867 km/h.
- Converted velocity-vector magnitude: 0.000–173.490 km/h; mean 78.866 km/h.
- Absolute difference: 0.0010 km/h mean; 0.0956 km/h maximum.
- Samples at or above 5 km/h: 369.

**Evidence classification:** the close agreement strongly supports the metres-per-second unit hypothesis and ×3.6 conversion for the velocity-vector magnitude on this test capture. Classify the velocity magnitude/unit relationship as validated on the tested installation; retain the individual axes, coordinate-frame interpretation, sign conventions, and cross-car/build compatibility as unresolved.

This is not an atomic read of simulator memory and does not prove that the relationship holds for every vehicle or build. The result strengthens confidence in the shared-memory motion channels without establishing a production-wide guarantee.

**Next validation:** compare wheel angular speed with vehicle speed and effective tyre radius. Interpret deviations in light of wheel slip, spin/lock, loaded radius, and non-atomic sampling.



## Wheel angular speed and effective-radius consistency — preliminary PASS

A 30-second read-only capture compared the velocity-vector magnitude with each wheel's angular speed. The driver reported two turns on an oval and a light wall contact during the capture, so the conditions were not exclusively straight-line.

Assuming wheel angular speed is radians/second, the implied effective rolling-radius estimates were:

| Wheel index | Samples | Median implied radius | Observed range |
|---|---:|---:|---:|
| 1 | 478 | 0.3355 m | 0.3219–0.3367 m |
| 2 | 478 | 0.3346 m | 0.3317–0.3356 m |
| 3 | 478 | 0.3472 m | 0.3443–0.3508 m |
| 4 | 478 | 0.3472 m | 0.3453–0.3507 m |

No samples fell below the 5.0 m/s speed threshold and no non-finite values were skipped. The four series are reasonably stable and produce plausible effective-radius estimates. The paired values are notable, but wheel-index ordering has not been independently verified; do not assign indices to front/rear or left/right.

**Evidence classification:** preliminary PASS for the radians-per-second interpretation on this capture. Retain the raw angular-speed channel as observed and record the unit interpretation as supported by a kinematic consistency check on the tested installation. Effective radius remains an estimate, not a calibrated tyre dimension.

**Limitations:** cornering changes individual wheel path speeds relative to chassis speed; slip, wheelspin/lock, loaded radius, tyre state, the reported wall contact, and non-atomic snapshots can affect the result. This does not establish universal values or cross-car/build compatibility.

**Next:** controlled validation of tyre pressure, temperature and wear semantics; then investigate UDP clutch/steering/lap-time anomalies and session/lap lifecycle. The acquisition architecture remains unselected.



## Tyre-channel behaviour probe — pending

Added `tools/probes/Probe-AcTyreChannelBehaviour.ps1` to investigate the per-wheel shared-memory pressure, core-temperature and wear channels. The 120-second read-only probe reports first/last/min/max/mean/net change and distinct-value counts for each channel and wheel, plus packet-ID progression. It writes no files.

The test is intended to establish observed behaviour and response during a short pit-to-driving-to-pit sequence. It does not assume units, wear scale/direction or physical wheel ordering. Short captures may not resolve wear progression. Results are pending; no tyre-channel semantic classification is upgraded until the developer's output is reviewed.


## Tyre-channel behaviour — capture reviewed

The 120-second read-only probe returned 1,092 samples and 1,092 distinct increasing physics packet IDs; zero non-increasing transitions and zero non-finite values.

| Channel | Observed first-to-last change (Wheel 1..4) | Preliminary result |
|---|---|---|
| Pressure | +3.051, +6.045, +3.201, +4.236 | All four channels dynamic; units unverified |
| Core temperature | +38.132, +75.559, +40.013, +52.952 | Strong dynamic response; units/thermal semantics unverified |
| Wear | -0.281, -1.257, -0.568, -0.688 | All four decrease from near 100; likely remaining-condition convention, not yet proven |

**Status:** PASS for read access and dynamic response in this tested AC2014 capture. Do not yet label pressure units, temperature units, wear scale/direction, or physical wheel ordering. No setup recommendation should depend on these fields until their semantics are validated.

**Next:** controlled fresh-tyre baseline and longer stint to validate wear direction/scale; record car, compound, track, session and initial tyre state.


## Fresh-tyre five-minute capture — reviewed

The 300-second read-only capture returned 2,731 samples, all with distinct increasing physics packet IDs; no non-increasing transitions or non-finite values.

All four wheels began at pressure 31.882, core temperature approximately 12.02, and wear 100.000. At the end:

| Channel | Wheel 1 | Wheel 2 | Wheel 3 | Wheel 4 |
|---|---:|---:|---:|---:|
| Pressure | 35.883 | 40.126 | 37.811 | 39.719 |
| Core temperature | 62.042 | 115.078 | 86.132 | 109.987 |
| Wear | 98.646 | 97.679 | 98.916 | 98.692 |

**Wear finding:** strong evidence for a remaining-condition indicator, with 100.000 as the fresh baseline and values decreasing during driving. Provisionally classify it as a 0-100-style remaining-condition value, not physical tread depth. Exact normalization, nonlinearity, reset/repair behaviour and cross-car/compound compatibility remain unverified. Do not extrapolate tyre life linearly.

Pressure and temperature are clearly dynamic per wheel, but units remain unverified. Raw temperature values must not yet be labelled Celsius.

**Next:** investigate physical wheel index mapping and verify the wear convention on another car/compound when practical. No immediate repeat on the same car is needed.


## Wheel-array ordering and Indianapolis cross-check

An original-AC telemetry reader explicitly documents the wheel-array order as FL, FR, RL, RR; the original-AC CSP helper confirms the corresponding four-element fields. Working mapping: index 1 FL, 2 FR, 3 RL, 4 RR.

Sources: https://github.com/nobonobo/ac-telemetry and https://github.com/ac-custom-shaders-patch/acc-extension-apps/blob/master/apps/python/AccExtHelper/sim_info.py

The Indianapolis oval is suitable for a cross-check of inside/outside loading during sustained left turns. It cannot independently establish front-versus-rear ordering. Banking, speed, aero balance and setup affect the load pattern.

Suggested cross-check: `Probe-AcPhysicsChannels.ps1 -CaptureSeconds 60` during steady laps; review wheel-load and suspension-travel patterns alongside lateral acceleration and steering. No setup changes. Read-only. Physical cross-check is pending.


## Indianapolis oval wheel-array cross-check — supportive, not conclusive

A 60-second read-only capture on the Indianapolis oval returned 894 samples with 894 distinct increasing physics packet IDs. Mean wheel loads were FL 2,541, FR 4,184, RL 4,697 and RR 5,763 (raw units). Combined right-side mean load was approximately 37% higher than left-side mean, consistent in direction with the right-side outside tyres during left-hand turns. Mean suspension travel was also slightly higher on the right.

The developer reported a small wall tap and occasional lifting. The capture included zero wheel-load minima, rear wheel-slip maxima near 9.1, and an AccGX maximum of 17.145. These transients qualify the aggregate comparison.

**Evidence classification:** supportive directional cross-check for left/right grouping, but not a clean physical validation or calibrated load comparison. Retain the FL, FR, RL, RR mapping as high-confidence reference-derived. Exact-car physical confirmation remains open; no setup recommendation may be derived from this capture.


## Combined acquisition cross-check — RSS Formula RSS Supreme / Autodrom Most

A 120-second read-only capture on rss_formula_rss_supreme at rt_autodrom_most produced 910 distinct increasing shared-memory physics packet IDs and 15,107 valid UDP RTCarInfo packets. No malformed packets or non-increasing physics IDs were observed. Graphics sector/lap transitions were detected.

| Cross-source comparison | Mean absolute difference | Maximum | Current assessment |
|---|---:|---:|---|
| Speed | 0.362 km/h | 2.443 km/h | Preliminary agreement |
| Throttle | 0.005 | 0.280 | Preliminary agreement |
| Brake | 0.002 | 0.077 | Preliminary agreement |
| RPM | 7,007.501 RPM | 9,470.708 RPM | Unresolved |
| Gear | 13 mismatches / 910 pairs | — | Mostly agrees; mismatches need timing/context |

The RPM discrepancy also occurred in the prior VRC Formula NA 2018 / Indianapolis combined captures. The current code interprets shared-memory RPM as Int32 at offset 20 and UDP RPM as float at offset 68. Do not accept the combined RPM comparison until raw Int32 and float interpretations and sample time skew are reported and examined.

All four pressure and core-temperature channels changed substantially; units remain unknown. Wear began at 99.500 on each wheel and ended at 99.735, 99.684, 99.820 and 99.791. This small increase means the decreasing-wear interpretation from the earlier fresh-tyre test cannot be generalized across cars/sessions. Wear scale, direction and semantics remain OPEN.

**Evidence classification:** PASS for repeated acquisition and dynamic channel reads on this second car/track; preliminary cross-source agreement for speed, throttle and brake; RPM and universal wear semantics remain OPEN. The two sources are sampled asynchronously and are not atomic.


## RPM interpretation diagnostic — RSS Formula RSS Supreme / Autodrom Most

A 60-second instrumented capture produced 450 distinct increasing shared-memory physics packet IDs and 7,398 valid UDP packets, with no malformed packets.

| RPM representation/comparison | Mean RPM or absolute difference | Result |
|---|---:|---|
| Shared-memory RPM as Int32 (offset 20) | 7,085.618 RPM mean | Plausible; supported |
| Same bytes reinterpreted as float | 0.000 RPM throughout | Rejected as the field representation |
| UDP RPM (offset 68) | 7,044.348 RPM mean | Reference stream |
| Absolute difference, Int32 vs UDP | 51.528 RPM mean; 1,100.343 max | Close mean agreement; transient outliers remain |
| Absolute difference, float vs UDP | 7,087.485 RPM mean | Incorrect interpretation |

This supports Int32 for shared-memory RPM and shows that the prior large mismatch was caused by the comparison/pairing path. The earlier timing statistic was only host receive-processing time after dequeue, not a true UDP network arrival timestamp. The probe was revised to drain UDP first and refresh the shared-memory snapshot immediately before comparison. Confirm the revised pairing with one short capture before closing the RPM validation.


## Corrected RPM pairing confirmation — completed

A 60-second read-only capture using the revised UDP-first/shared-memory-refresh sequence returned 462 distinct increasing shared-memory physics packet IDs and 7,436 valid UDP RTCarInfo packets, with no malformed packets.

| Cross-source comparison | Mean absolute difference | Maximum | Assessment |
|---|---:|---:|---|
| RPM (shared Int32 vs UDP float) | 55.462 RPM | 872.432 RPM | Preliminary agreement; representation supported |
| Speed | 0.319 km/h | 1.810 km/h | Preliminary agreement |
| Throttle | 0.004 | 0.098 | Preliminary agreement |
| Brake | 0.002 | 0.036 | Preliminary agreement |
| Gear | 5 mismatches / 462 pairs | — | Mostly agrees; asynchronous transitions possible |

Shared-memory RPM as Int32 averaged 7,272.078 RPM; UDP RPM averaged 7,254.026 RPM. Reinterpreting the same shared-memory bytes as float again produced zero throughout. The prior multi-thousand-RPM discrepancy is no longer reproduced with the corrected comparison path.

**Evidence classification:** PASS for the shared-memory RPM Int32 representation and preliminary cross-source agreement on the tested AC2014 build/car/session. The observed mean difference is not a universal accuracy guarantee; instantaneous outliers and asynchronous, non-atomic sampling remain. The capture achieved about 7.7 shared-memory samples/s despite the nominal 100 ms target, while UDP inter-arrival averaged 8.05 ms. The reported 10.602–66.602 ms timing measure is host-side processing/order, not a simulator timestamp or definitive packet-age measurement. Acquisition cadence and timestamp semantics remain open architecture considerations. No further repeat capture is required solely for RPM representation.


## Current evidence and remaining validation register

The entries above preserve the chronological history of the investigation. This section is the current summary and supersedes older provisional conclusions where explicitly stated.

### Confirmed on the tested AC2014 build

- The three local shared-memory mappings are accessible read-only.
- Physics and graphics packet IDs progress during sampling.
- The UDP handshake and continuous 328-byte RTCarInfo stream work on the tested installation.
- Speed, throttle, brake, gear and RPM are available through both interfaces and have been cross-compared. The latest corrected 60-second comparison produced 600 pairs: mean absolute differences were 0.114 km/h speed, 0.002 throttle, 0.001 brake and 25.837 RPM. Three gear mismatches occurred.
- Shared-memory RPM is read as Int32 at offset 20; interpreting those bytes as float is incorrect. Maximum observed RPM difference in the latest capture was 872.432 RPM, so instantaneous equality is not claimed.
- Pressure and core-temperature fields are dynamic per wheel. Their units/scales are not established.

### Remaining validation — no unsupported assumptions

| Area | Open question | Required outcome before product use |
|---|---|---|
| Sampling performance | Does the corrected fixed-rate probe meet its 10 Hz target without missed slots or excessive work? | **Validated on one 60-second run:** mean 100.01 ms, zero missed slots, processing mean/max 19.47/78.74 ms. Not a universal hardware guarantee. |
| UDP reliability | Loss, reordering, restart, timeout and reconnect behaviour | Counters and repeatable lifecycle tests; defined recovery behaviour |
| Session lifecycle | Meaning of status/session/lap/sector values and transitions | State-transition evidence across pits, driving, pause, session changes and shutdown |
| Steering | UDP/shared-memory scales, sign and units | Controlled mapping and canonical unit definition or explicit raw-only status |
| Vehicle dynamics | Velocity/acceleration axes, signs, orientation and coordinate frame | Controlled reference manoeuvres and documented transforms |
| Wheel arrays | Physical mapping and validity for all wheel channels | Reference-backed mapping plus corroborating physical tests; unsupported states flagged |
| Tyre pressure/temp | Units, scales and temperature semantics | Controlled reference comparison or retain as raw-only channels |
| Tyre wear | Direction, scale, reset/repair and cross-car/compound variation | Establish validity conditions; no life estimate until calibrated |
| Fuel and flags | Fuel units; gear, ABS, TC, pit and limiter encodings | Verify encoding/ranges and state semantics |
| Compatibility | Windows 10/11, baseline AC without CSP, different cars | Compatibility matrix and graceful capability detection |
| Other data paths | Vehicle/setup files and offline telemetry samples | Legal sample corpus, format feasibility and parser scope |
| Architecture | Bridge/runtime, shared core, IPC, storage and packaging | Benchmarks, ADR, canonical data model, threat review and verification plan |

**Important:** the corrected RPM result supersedes the earlier “RPM unresolved” diagnosis in the chronological sections above. The representation is accepted for the tested build; cross-car/build generalization and asynchronous instantaneous differences remain limitations. The corrected fixed-rate scheduler is validated at a 100.01 ms mean interval with zero missed slots in one 60-second run. The Indianapolis wheel-array cross-check remains supportive, not conclusive. Wear semantics remain open because captures showed different directions of change.

No setup optimization, tyre-life prediction or calibrated driver metric may use raw-only channels until their units, validity and confidence are established. Every unknown channel must remain explicitly unknown in ApexFoundry's data model.


## Fixed-rate probe scheduler validation — PASS

A 60-second run of the corrected combined probe produced 600 shared-memory samples and 600 distinct increasing physics packet IDs. The 100 ms start-to-start target yielded an observed interval of 90.63–111.36 ms (mean 100.01 ms), with zero missed scheduler slots. Iteration processing time was 9.83–78.74 ms (mean 19.47 ms); maximum UDP drain batch was 19 packets. The probe parsed 7,645 valid UDP RTCarInfo packets with no malformed/other packets. UDP inter-arrival averaged 7.83 ms.

| Measure | Result |
|---|---:|
| Shared-memory sample count | 600 / 60 s |
| Actual interval mean | 100.01 ms |
| Actual interval range | 90.63–111.36 ms |
| Missed scheduler slots | 0 |
| Iteration processing mean / max | 19.47 / 78.74 ms |
| Maximum UDP drain batch | 19 packets |
| UDP packet count | 7,645 |
| UDP inter-arrival mean | 7.83 ms |

**Assessment:** the 10 Hz fixed-rate polling scheduler passes on the tested machine/session. This is the probe's requested polling cadence, not the simulator's internal physics update rate. A single run does not guarantee worst-case performance on all systems. Keep jitter, processing duration, missed-slot and queue-drain counters available. No further capture is needed solely for this scheduler check.


## Steering and dynamics validation — next

A read-only 50 Hz diagnostic is available at [`tools/probes/Probe-AcDynamicsConvention.ps1`](https://github.com/P1K5UP/ApexFoundry/blob/main/tools/probes/Probe-AcDynamicsConvention.ps1). It tests steering versus yaw-rate direction, heading derivative versus local yaw angular velocity, and lateral/longitudinal acceleration against velocity-derived acceleration with rotating-frame correction. The method and one-capture procedure are documented in [`docs/ac2014-steering-dynamics-validation.md`](https://github.com/P1K5UP/ApexFoundry/blob/main/docs/ac2014-steering-dynamics-validation.md).

External AC1 1.16.x code references now provide candidate field offsets and axis/unit hypotheses, but those are not treated as verified ApexFoundry facts. Results from the focused probe will determine which fields can leave raw-only status.


## Unified on-track validation coverage

The single consolidated probe [`Probe-AcUnifiedValidation.ps1`](../tools/probes/Probe-AcUnifiedValidation.ps1) now covers the remaining practical live checks:

- Steering input, heading and local angular velocity relationships.
- Velocity-derived lateral/longitudinal acceleration comparisons with accG.
- Pressure, core temperature, wear, slip, load, angular speed, camber and suspension travel for all four neutral wheel indices.
- Fuel, gear, TC/ABS raw indicators, tyres-out, pit-limiter indicator and graphics session/lap/sector transitions.
- UDP packet timing/gaps, malformed packet counts and shared-memory cross-checks.

One 180-second capture is planned on the existing RSS Formula RSS Supreme / Autodrom Most setup. A second 60-second capture is conditional only if the first identifies a concrete restart/reinitialization issue. The probe does not claim that receive gaps prove network packet loss or that statistical correlation proves field calibration. All ambiguous channels remain raw-only. After this capture, no routine on-track testing is planned.


## Unified on-track validation — Run 1 (180 seconds)

Capture: RSS Formula RSS Supreme / Autodrom Most; driver reported one crash and gravel contact.

- Shared memory: 6,486 samples / 6,486 distinct increasing physics packet IDs; no non-increasing transitions.
- 50 Hz target **not met**: mean interval 27.75 ms, range 6.88–113.99 ms, 2,514 missed slots, mean iteration 11.61 ms. Earlier 10 Hz scheduler validation remains separate and passed. Treat this 50 Hz probe as an instrumentation/performance limitation to address in architecture, not a reason to repeat the drive.
- UDP: 22,129 valid RTCarInfo packets, no malformed/other packets, no host receive gap >250 ms, max observed gap 76.70 ms. This does not prove zero packet loss.
- UDP/shared memory: 6,150 pairs; mean absolute differences speed 0.107 km/h, throttle 0.002, brake 0.001, RPM 17.276; 25 gear mismatches, plausibly associated with asynchronous gear transitions.
- Session progression: graphics states covered laps 1–3 and sectors 0–2; two normalized-position wraps and two lap-time resets, heuristic only.
- Steering input vs local yaw rate: r=-0.661 (n=4,604), useful but not calibration.
- Heading rate vs local yaw rate: r=-0.984, slope -0.968 (n=6,441), strong inverse-sign relationship.
- Velocity-derived lateral acceleration vs accG X: r=0.977, slope 0.959 (n=6,441), strong relationship under the candidate local-frame calculation.
- Velocity-derived longitudinal acceleration vs accG Z: r=0.632; raw-only.
- 'TyresOut' reached 4, consistent with reported gravel contact but not timestamped. Wheel-slip W2 reached 1,085,077, an implausible outlier that must be rejected/flagged by validity filtering. Crash and gravel may explain some transient extremes but cannot be identified from these aggregate statistics.

**Decision:** Run 1 is sufficient to close planned on-track validation. No second run is requested. Keep longitudinal acceleration calibration and steering scale/ratio unresolved; keep tyre and wheel channels raw until validity/semantics filters exist. Improve the 50 Hz acquisition design through software architecture and profiling rather than another drive.
