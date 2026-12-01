# ApexFoundry M1 diagnostic: AC2014 tyre-channel behaviour
# Read-only sampling of per-wheel pressure, wear and core-temperature fields.
# Reports first/last/min/max/mean, net change and rounded distinct-value counts.
# No telemetry payloads or personal identifiers are written to disk.
# Requires Windows PowerShell 5.1. Run during an AC2014 Practice session.

[CmdletBinding()]
param(
    [ValidateRange(30, 300)]
    [int]$CaptureSeconds = 120,
    [ValidateRange(20, 500)]
    [int]$IntervalMilliseconds = 100
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcTyreProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace ApexFoundry {
    public static class AcTyreProbe {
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

function New-ChannelStats {
    return @{
        First = [double]::NaN
        Last = [double]::NaN
        Min = [double]::PositiveInfinity
        Max = [double]::NegativeInfinity
        Sum = 0.0
        Count = 0
        Distinct = @{}
    }
}

function Add-ChannelValue([hashtable]$Stats, [double]$Value) {
    if ([double]::IsNaN($Value) -or [double]::IsInfinity($Value)) { return }
    if ($Stats.Count -eq 0) { $Stats.First = $Value }
    $Stats.Last = $Value
    if ($Value -lt $Stats.Min) { $Stats.Min = $Value }
    if ($Value -gt $Stats.Max) { $Stats.Max = $Value }
    $Stats.Sum += $Value
    $Stats.Count++
    $key = $Value.ToString("F3", [Globalization.CultureInfo]::InvariantCulture)
    $Stats.Distinct[$key] = $true
}

function Show-Channel([string]$Name, [hashtable]$Stats) {
    if ($Stats.Count -eq 0) {
        Write-Host ("{0}: no valid samples" -f $Name)
        return
    }
    $mean = $Stats.Sum / $Stats.Count
    $delta = $Stats.Last - $Stats.First
    Write-Host ("{0}: first {1:N3}; last {2:N3}; min {3:N3}; max {4:N3}; mean {5:N3}; net change {6:+0.000;-0.000;0.000}; distinct(0.001) {7}" -f $Name, $Stats.First, $Stats.Last, $Stats.Min, $Stats.Max, $mean, $delta, $Stats.Distinct.Count)
}

$mapping = [IntPtr]::Zero
$view = [IntPtr]::Zero
$labels = @("Wheel 1", "Wheel 2", "Wheel 3", "Wheel 4")
$channelOffsets = [ordered]@{
    Pressure = 88
    Wear = 120
    CoreTemperature = 152
}
$stats = @{}
foreach ($channel in $channelOffsets.Keys) {
    $stats[$channel] = @()
    for ($wheel = 0; $wheel -lt 4; $wheel++) { $stats[$channel] += ,(New-ChannelStats) }
}

$samples = 0
$nonFinite = 0
$distinctPacketIds = @{}
$previousPacketId = $null
$nonIncreasingPacketTransitions = 0
$watch = [Diagnostics.Stopwatch]::StartNew()

try {
    $mapping = [ApexFoundry.AcTyreProbe]::OpenFileMapping(0x0004, $false, "Local\acpmf_physics")
    if ($mapping -eq [IntPtr]::Zero) { throw "Cannot open read-only Local\acpmf_physics." }
    $view = [ApexFoundry.AcTyreProbe]::MapViewOfFile($mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]168))
    if ($view -eq [IntPtr]::Zero) { throw "Cannot map the first 168 bytes of physics shared memory read-only." }

    Write-Host "ApexFoundry AC2014 tyre-channel behaviour probe"
    Write-Host ("Capture: {0}s; target sample interval: {1}ms" -f $CaptureSeconds, $IntervalMilliseconds)
    Write-Host "Read-only shared-memory access. No files are created."
    Write-Host "Suggested sequence: begin stationary in the pits briefly, drive normally for most of the capture, then return to the pits if practical."
    Write-Host "Avoid deliberate tyre abuse. No setup or assist changes are required."
    Write-Host "Wheel indices are kept neutral; no physical-corner assignment is assumed."
    Write-Host ""

    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $data = [ApexFoundry.AcTyreProbe]::CopyBytes($view, 168)
        $packetId = [BitConverter]::ToInt32($data, 0)
        $samples++
        $distinctPacketIds[[string]$packetId] = $true
        if ($null -ne $previousPacketId) {
            if (([long]$packetId - [long]$previousPacketId) -le 0) { $nonIncreasingPacketTransitions++ }
        }
        $previousPacketId = $packetId

        foreach ($channel in $channelOffsets.Keys) {
            for ($wheel = 0; $wheel -lt 4; $wheel++) {
                $value = [double][BitConverter]::ToSingle($data, ($channelOffsets[$channel] + (4 * $wheel)))
                if ([double]::IsNaN($value) -or [double]::IsInfinity($value)) {
                    $nonFinite++
                } else {
                    Add-ChannelValue $stats[$channel][$wheel] $value
                }
            }
        }
        Start-Sleep -Milliseconds $IntervalMilliseconds
    }
    $watch.Stop()

    Write-Host ""
    Write-Host "[CAPTURE]"
    Write-Host ("Samples: {0}; elapsed: {1:N1} ms" -f $samples, $watch.Elapsed.TotalMilliseconds)
    Write-Host ("Distinct physics packet IDs: {0}; non-increasing transitions: {1}" -f $distinctPacketIds.Count, $nonIncreasingPacketTransitions)
    Write-Host ("Non-finite channel values skipped: {0}" -f $nonFinite)

    foreach ($channel in @("Pressure", "CoreTemperature", "Wear")) {
        Write-Host ""
        switch ($channel) {
            "Pressure" { Write-Host "[WHEEL PRESSURE — raw values; unit not assumed]" }
            "CoreTemperature" { Write-Host "[TYRE CORE TEMPERATURE — raw values; unit not assumed]" }
            "Wear" { Write-Host "[TYRE WEAR — raw values; scale/direction not assumed]" }
        }
        for ($wheel = 0; $wheel -lt 4; $wheel++) {
            Show-Channel $labels[$wheel] $stats[$channel][$wheel]
        }
    }

    Write-Host ""
    Write-Host "Interpretation limits: this capture shows channel behaviour only; it does not independently establish units, scales, wheel ordering, validity rules or cross-car/build compatibility."
    Write-Host "Pressure and temperature can change with track conditions, load, driving style and setup. Wear may change too slowly to resolve in a short capture."
    Write-Host "No simulator memory was modified and no telemetry was saved."
}
catch {
    Write-Error $_
    Write-Host "Probe stopped. No simulator memory was modified."
    exit 1
}
finally {
    $watch.Stop()
    if ($view -ne [IntPtr]::Zero) { [void][ApexFoundry.AcTyreProbe]::UnmapViewOfFile($view) }
    if ($mapping -ne [IntPtr]::Zero) { [void][ApexFoundry.AcTyreProbe]::CloseHandle($mapping) }
}
