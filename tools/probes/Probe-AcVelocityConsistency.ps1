# ApexFoundry M1 diagnostic: AC2014 velocity-vector cross-validation
# Read-only comparison of SPageFilePhysics speedKmh with the magnitude of velocity[3].
# Assumes velocity components are metres/second for the km/h conversion hypothesis.
# This is a hypothesis test, not product code. No files are created.
# Requires Windows PowerShell 5.1. Run while AC2014 is active in Practice.

[CmdletBinding()]
param(
    [ValidateRange(5, 120)]
    [int]$CaptureSeconds = 30,
    [ValidateRange(20, 500)]
    [int]$IntervalMilliseconds = 50
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcVelocityProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace ApexFoundry {
    public static class AcVelocityProbe {
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        public static extern IntPtr OpenFileMapping(uint access, bool inherit, string name);
        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern IntPtr MapViewOfFile(IntPtr mapping, uint access, uint high, uint low, UIntPtr bytes);
        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool UnmapViewOfFile(IntPtr address);
        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool CloseHandle(IntPtr handle);
        public static byte[] CopyBytes(IntPtr address, int count) {
            byte[] data = new byte[count];
            Marshal.Copy(address, data, 0, count);
            return data;
        }
    }
}
"@
}

$mapping = [IntPtr]::Zero
$view = [IntPtr]::Zero
$count = 0
$movingCount = 0
$sumDiff = 0.0
$maxDiff = 0.0
$sumSpeed = 0.0
$sumVectorSpeed = 0.0
$minSpeed = [double]::PositiveInfinity
$maxSpeed = [double]::NegativeInfinity
$minVectorSpeed = [double]::PositiveInfinity
$maxVectorSpeed = [double]::NegativeInfinity
$nonFinite = 0
$watch = [Diagnostics.Stopwatch]::StartNew()

try {
    $mapping = [ApexFoundry.AcVelocityProbe]::OpenFileMapping(0x0004, $false, "Local\acpmf_physics")
    if ($mapping -eq [IntPtr]::Zero) { throw "Cannot open read-only Local\acpmf_physics." }
    $view = [ApexFoundry.AcVelocityProbe]::MapViewOfFile($mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]44))
    if ($view -eq [IntPtr]::Zero) { throw "Cannot map the first 44 bytes of physics shared memory read-only." }

    Write-Host "ApexFoundry AC2014 velocity-vector cross-validation"
    Write-Host ("Capture: {0}s; target sample interval: {1}ms" -f $CaptureSeconds, $IntervalMilliseconds)
    Write-Host "Read-only shared-memory access. No files are created."
    Write-Host "Sequence: stationary briefly, accelerate, maintain speed, then brake/slow safely."
    Write-Host "Keep the car on track; the probe does not require setup or assist changes."
    Write-Host ""

    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $data = [ApexFoundry.AcVelocityProbe]::CopyBytes($view, 44)
        $speedKmh = [double][BitConverter]::ToSingle($data, 28)
        $vx = [double][BitConverter]::ToSingle($data, 32)
        $vy = [double][BitConverter]::ToSingle($data, 36)
        $vz = [double][BitConverter]::ToSingle($data, 40)
        $vectorMs = [Math]::Sqrt(($vx * $vx) + ($vy * $vy) + ($vz * $vz))
        $vectorKmh = $vectorMs * 3.6

        if ([double]::IsNaN($speedKmh) -or [double]::IsInfinity($speedKmh) -or
            [double]::IsNaN($vectorKmh) -or [double]::IsInfinity($vectorKmh)) {
            $nonFinite++
        } else {
            $diff = [Math]::Abs($speedKmh - $vectorKmh)
            $count++
            $sumDiff += $diff
            $sumSpeed += $speedKmh
            $sumVectorSpeed += $vectorKmh
            if ($diff -gt $maxDiff) { $maxDiff = $diff }
            if ($speedKmh -lt $minSpeed) { $minSpeed = $speedKmh }
            if ($speedKmh -gt $maxSpeed) { $maxSpeed = $speedKmh }
            if ($vectorKmh -lt $minVectorSpeed) { $minVectorSpeed = $vectorKmh }
            if ($vectorKmh -gt $maxVectorSpeed) { $maxVectorSpeed = $vectorKmh }
            if ($speedKmh -ge 5) { $movingCount++ }
        }
        Start-Sleep -Milliseconds $IntervalMilliseconds
    }
    $watch.Stop()

    Write-Host "[VELOCITY CROSS-CHECK]"
    Write-Host ("Samples compared: {0}" -f $count)
    Write-Host ("Elapsed: {0:N1} ms" -f $watch.Elapsed.TotalMilliseconds)
    Write-Host ("Non-finite samples skipped: {0}" -f $nonFinite)
    if ($count -gt 0) {
        Write-Host ("Shared-memory speed km/h: min {0:N3}, max {1:N3}, mean {2:N3}" -f $minSpeed, $maxSpeed, ($sumSpeed / $count))
        Write-Host ("Velocity-vector magnitude converted to km/h: min {0:N3}, max {1:N3}, mean {2:N3}" -f $minVectorSpeed, $maxVectorSpeed, ($sumVectorSpeed / $count))
        Write-Host ("Absolute difference km/h: mean {0:N4}, max {1:N4}" -f ($sumDiff / $count), $maxDiff)
        Write-Host ("Samples at or above 5 km/h: {0}" -f $movingCount)
    }

    Write-Host ""
    Write-Host "Hypothesis tested: velocityX/Y/Z are metres per second; speedKmh is kilometres per hour."
    Write-Host "A low difference supports the unit/conversion hypothesis on this capture only."
    Write-Host "Reads are snapshots, not a simulator-atomic transaction. This does not validate coordinate axes or every vehicle."
    Write-Host "No simulator memory was modified and no telemetry was saved."
}
catch {
    Write-Error $_
    exit 1
}
finally {
    $watch.Stop()
    if ($view -ne [IntPtr]::Zero) { [void][ApexFoundry.AcVelocityProbe]::UnmapViewOfFile($view) }
    if ($mapping -ne [IntPtr]::Zero) { [void][ApexFoundry.AcVelocityProbe]::CloseHandle($mapping) }
}
