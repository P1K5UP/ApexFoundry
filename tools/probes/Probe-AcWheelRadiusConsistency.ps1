# ApexFoundry M1 diagnostic: AC2014 wheel angular-speed / effective-radius consistency
# Compares vehicle velocity magnitude with each wheel's angular speed.
# Tests the hypothesis that wheelAngularSpeed is radians/second by deriving v / abs(omega).
# The resulting radius is an effective rolling-radius estimate, not a direct tyre-radius measurement.
# Read-only shared-memory access. No files are created. Requires Windows PowerShell 5.1.

[CmdletBinding()]
param(
    [ValidateRange(5, 120)]
    [int]$CaptureSeconds = 30,
    [ValidateRange(20, 500)]
    [int]$IntervalMilliseconds = 50,
    [ValidateRange(1, 30)]
    [double]$MinimumSpeedMs = 5.0
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcWheelProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace ApexFoundry {
    public static class AcWheelProbe {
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

function Get-Median {
    param([double[]]$Values)
    if ($Values.Count -eq 0) { return [double]::NaN }
    $sorted = @($Values | Sort-Object)
    $middle = [int][Math]::Floor($sorted.Count / 2)
    if (($sorted.Count % 2) -eq 1) { return [double]$sorted[$middle] }
    return ([double]$sorted[$middle - 1] + [double]$sorted[$middle]) / 2.0
}

$mapping = [IntPtr]::Zero
$view = [IntPtr]::Zero
$radiusSamples = @(
    (New-Object 'System.Collections.Generic.List[double]'),
    (New-Object 'System.Collections.Generic.List[double]'),
    (New-Object 'System.Collections.Generic.List[double]'),
    (New-Object 'System.Collections.Generic.List[double]')
)
$wheelSpeedSamples = @(0, 0, 0, 0)
$compared = 0
$nonFinite = 0
$lowSpeed = 0
$watch = [Diagnostics.Stopwatch]::StartNew()

try {
    $mapping = [ApexFoundry.AcWheelProbe]::OpenFileMapping(0x0004, $false, "Local\acpmf_physics")
    if ($mapping -eq [IntPtr]::Zero) { throw "Cannot open read-only Local\acpmf_physics." }
    $view = [ApexFoundry.AcWheelProbe]::MapViewOfFile($mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]120))
    if ($view -eq [IntPtr]::Zero) { throw "Cannot map the first 120 bytes of physics shared memory read-only." }

    Write-Host "ApexFoundry AC2014 wheel angular-speed / effective-radius check"
    Write-Host ("Capture: {0}s; target sample interval: {1}ms; minimum vehicle speed: {2:N1}m/s" -f $CaptureSeconds, $IntervalMilliseconds, $MinimumSpeedMs)
    Write-Host "Read-only shared-memory access. No files are created."
    Write-Host "Drive steadily on a straight at a moderate speed where safe; avoid wheelspin, braking and sharp cornering during most of the capture."
    Write-Host "No setup, tyre, or assist changes are required."
    Write-Host ""

    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $data = [ApexFoundry.AcWheelProbe]::CopyBytes($view, 120)
        $vx = [double][BitConverter]::ToSingle($data, 32)
        $vy = [double][BitConverter]::ToSingle($data, 36)
        $vz = [double][BitConverter]::ToSingle($data, 40)
        $vehicleSpeedMs = [Math]::Sqrt(($vx * $vx) + ($vy * $vy) + ($vz * $vz))

        if ([double]::IsNaN($vehicleSpeedMs) -or [double]::IsInfinity($vehicleSpeedMs)) {
            $nonFinite++
        } elseif ($vehicleSpeedMs -lt $MinimumSpeedMs) {
            $lowSpeed++
        } else {
            $compared++
            for ($wheel = 0; $wheel -lt 4; $wheel++) {
                $omega = [double][BitConverter]::ToSingle($data, (104 + (4 * $wheel)))
                if ([double]::IsNaN($omega) -or [double]::IsInfinity($omega)) {
                    $nonFinite++
                    continue
                }
                $absOmega = [Math]::Abs($omega)
                if ($absOmega -ge 1.0) {
                    $radius = $vehicleSpeedMs / $absOmega
                    if (-not [double]::IsNaN($radius) -and -not [double]::IsInfinity($radius) -and $radius -gt 0 -and $radius -lt 2.0) {
                        $radiusSamples[$wheel].Add($radius)
                        $wheelSpeedSamples[$wheel]++
                    }
                }
            }
        }
        Start-Sleep -Milliseconds $IntervalMilliseconds
    }
    $watch.Stop()

    Write-Host "[WHEEL ANGULAR-SPEED SUMMARY]"
    Write-Host ("Elapsed: {0:N1} ms" -f $watch.Elapsed.TotalMilliseconds)
    Write-Host ("Samples above minimum vehicle speed: {0}" -f $compared)
    Write-Host ("Samples below minimum vehicle speed: {0}" -f $lowSpeed)
    Write-Host ("Non-finite values skipped: {0}" -f $nonFinite)
    Write-Host ""
    Write-Host "Implied effective radius per wheel (metres), assuming angular speed is rad/s:"
    for ($wheel = 0; $wheel -lt 4; $wheel++) {
        $values = @($radiusSamples[$wheel].ToArray())
        if ($values.Count -gt 0) {
            $median = Get-Median -Values $values
            $min = ($values | Measure-Object -Minimum).Minimum
            $max = ($values | Measure-Object -Maximum).Maximum
            Write-Host ("Wheel {0}: n={1}; median={2:N4}m; range={3:N4}-{4:N4}m" -f ($wheel + 1), $values.Count, $median, $min, $max)
        } else {
            Write-Host ("Wheel {0}: no usable samples" -f ($wheel + 1))
        }
    }

    Write-Host ""
    Write-Host "A stable, plausible radius across wheels supports (but does not prove) the rad/s interpretation."
    Write-Host "Differences can arise from tyre slip, wheelspin/lock, cornering, loaded radius, and non-atomic shared-memory snapshots."
    Write-Host "Wheel indices are reported without assigning axle/side until ordering is independently verified."
    Write-Host "No simulator memory was modified and no telemetry was saved."
}
catch {
    Write-Error $_
    exit 1
}
finally {
    $watch.Stop()
    if ($view -ne [IntPtr]::Zero) { [void][ApexFoundry.AcWheelProbe]::UnmapViewOfFile($view) }
    if ($mapping -ne [IntPtr]::Zero) { [void][ApexFoundry.AcWheelProbe]::CloseHandle($mapping) }
}
