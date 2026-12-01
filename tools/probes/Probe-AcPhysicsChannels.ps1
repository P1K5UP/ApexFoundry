# ApexFoundry M1 diagnostic: additional AC2014 physics shared-memory channels
# Read-only. Samples selected SPageFilePhysics fields and prints aggregate ranges.
# No telemetry payloads or personal identifiers are written to disk.
# Requires Windows PowerShell 5.1. Run while AC2014 is active in Practice.

[CmdletBinding()]
param(
    [ValidateRange(5, 60)]
    [int]$CaptureSeconds = 20,
    [ValidateRange(20, 500)]
    [int]$IntervalMilliseconds = 50
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcPhysicsProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

namespace ApexFoundry {
    public static class AcPhysicsProbe {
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

function New-Range {
    return @{ Min = [double]::PositiveInfinity; Max = [double]::NegativeInfinity; Sum = 0.0; Count = 0 }
}
function Add-Range([hashtable]$Range, [double]$Value) {
    if ([double]::IsNaN($Value) -or [double]::IsInfinity($Value)) { return }
    if ($Value -lt $Range.Min) { $Range.Min = $Value }
    if ($Value -gt $Range.Max) { $Range.Max = $Value }
    $Range.Sum += $Value
    $Range.Count++
}
function Show-Range([string]$Name, [hashtable]$Range, [string]$Format = "N3") {
    if ($Range.Count -eq 0) {
        Write-Host ("{0}: no samples" -f $Name)
    } else {
        Write-Host ("{0}: min {1}, max {2}, mean {3}" -f $Name,
            $Range.Min.ToString($Format), $Range.Max.ToString($Format),
            ($Range.Sum / $Range.Count).ToString($Format))
    }
}
function Read-Float([byte[]]$Data, [int]$Offset) {
    return [double][BitConverter]::ToSingle($Data, $Offset)
}
function Read-Int([byte[]]$Data, [int]$Offset) {
    return [double][BitConverter]::ToInt32($Data, $Offset)
}
function New-WheelRanges {
    $items = @()
    for ($i = 0; $i -lt 4; $i++) { $items += ,(New-Range) }
    return ,$items
}
function Add-WheelValues([hashtable[]]$Ranges, [byte[]]$Data, [int]$Offset) {
    for ($i = 0; $i -lt 4; $i++) {
        Add-Range $Ranges[$i] (Read-Float $Data ($Offset + (4 * $i)))
    }
}
function Show-WheelRanges([string]$Name, [hashtable[]]$Ranges, [string]$Format = "N3") {
    $labels = @("FL", "FR", "RL", "RR")
    for ($i = 0; $i -lt 4; $i++) {
        Show-Range ("{0} {1}" -f $Name, $labels[$i]) $Ranges[$i] $Format
    }
}

$mapping = [IntPtr]::Zero
$view = [IntPtr]::Zero

try {
    $mapping = [ApexFoundry.AcPhysicsProbe]::OpenFileMapping(0x0004, $false, "Local\acpmf_physics")
    if ($mapping -eq [IntPtr]::Zero) { throw "Cannot open read-only Local\acpmf_physics." }
    $view = [ApexFoundry.AcPhysicsProbe]::MapViewOfFile($mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]256))
    if ($view -eq [IntPtr]::Zero) { throw "Cannot map the first 256 bytes of physics shared memory read-only." }

    $scalarOffsets = [ordered]@{
        SteerAngle = 24
        VelocityX = 32; VelocityY = 36; VelocityZ = 40
        AccGX = 44; AccGY = 48; AccGZ = 52
        DRS = 200; TC = 204
        Heading = 208; Pitch = 212; Roll = 216; CGHeight = 220
        Damage0 = 224; Damage1 = 228; Damage2 = 232; Damage3 = 236; Damage4 = 240
        NumberOfTyresOut = 244; PitLimiterOn = 248; ABS = 252
    }
    $stats = @{}
    foreach ($name in $scalarOffsets.Keys) { $stats[$name] = New-Range }

    $wheelOffsets = [ordered]@{
        WheelSlip = 56
        WheelLoad = 72
        WheelsPressure = 88
        WheelAngularSpeed = 104
        TyreWear = 120
        TyreDirtyLevel = 136
        TyreCoreTemperature = 152
        CamberRAD = 168
        SuspensionTravel = 184
    }
    $wheelStats = @{}
    foreach ($name in $wheelOffsets.Keys) { $wheelStats[$name] = New-WheelRanges }

    $samples = 0
    $distinctPacketIds = @{}
    $previousPacketId = $null
    $nonIncreasingPacketTransitions = 0
    $watch = [Diagnostics.Stopwatch]::StartNew()

    Write-Host "ApexFoundry AC2014 additional physics-channel probe"
    Write-Host ("Capture: {0}s; target sample interval: {1}ms" -f $CaptureSeconds, $IntervalMilliseconds)
    Write-Host "Read-only shared-memory access. No files are created."
    Write-Host "Suggested sequence: remain stationary briefly, then drive; steer through corners and brake/accelerate when safe."
    Write-Host ""

    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $data = [ApexFoundry.AcPhysicsProbe]::CopyBytes($view, 256)
        $packetId = [BitConverter]::ToInt32($data, 0)
        $samples++
        $distinctPacketIds[[string]$packetId] = $true

        if ($null -ne $previousPacketId) {
            $delta = ([long]$packetId - [long]$previousPacketId)
            if ($delta -le 0) { $nonIncreasingPacketTransitions++ }
        }
        $previousPacketId = $packetId

        foreach ($name in $scalarOffsets.Keys) {
            if ($name -eq "NumberOfTyresOut" -or $name -eq "PitLimiterOn") {
                Add-Range $stats[$name] (Read-Int $data $scalarOffsets[$name])
            } else {
                Add-Range $stats[$name] (Read-Float $data $scalarOffsets[$name])
            }
        }
        foreach ($name in $wheelOffsets.Keys) {
            Add-WheelValues $wheelStats[$name] $data $wheelOffsets[$name]
        }

        Start-Sleep -Milliseconds $IntervalMilliseconds
    }
    $watch.Stop()

    Write-Host ""
    Write-Host "[CAPTURE]"
    Write-Host ("Samples: {0}" -f $samples)
    Write-Host ("Elapsed: {0:N1} ms" -f $watch.Elapsed.TotalMilliseconds)
    Write-Host ("Distinct physics packet IDs: {0}" -f $distinctPacketIds.Count)
    Write-Host ("Non-increasing packet-ID transitions: {0}" -f $nonIncreasingPacketTransitions)

    Write-Host ""
    Write-Host "[STEERING, MOTION AND ORIENTATION]"
    foreach ($name in @("SteerAngle", "VelocityX", "VelocityY", "VelocityZ", "AccGX", "AccGY", "AccGZ", "Heading", "Pitch", "Roll", "CGHeight")) {
        Show-Range $name $stats[$name]
    }

    Write-Host ""
    Write-Host "[WHEEL AND TYRE CHANNELS]"
    foreach ($name in @("WheelSlip", "WheelLoad", "WheelsPressure", "WheelAngularSpeed", "TyreWear", "TyreDirtyLevel", "TyreCoreTemperature", "CamberRAD", "SuspensionTravel")) {
        Show-WheelRanges $name $wheelStats[$name]
    }

    Write-Host ""
    Write-Host "[ASSISTS, DAMAGE AND FLAGS]"
    foreach ($name in @("DRS", "TC", "ABS", "NumberOfTyresOut", "PitLimiterOn", "Damage0", "Damage1", "Damage2", "Damage3", "Damage4")) {
        Show-Range $name $stats[$name]
    }

    Write-Host ""
    Write-Host "Field offsets follow the documented original-AC SPageFilePhysics layout (pack=4)."
    Write-Host "This probe reports observed values; it does not prove units, semantics, or validity for every car."
    Write-Host "No simulator memory was modified and no telemetry was saved."
}
catch {
    Write-Error $_
    Write-Host "Probe stopped. No simulator memory was modified."
    exit 1
}
finally {
    if ($view -ne [IntPtr]::Zero) { [void][ApexFoundry.AcPhysicsProbe]::UnmapViewOfFile($view) }
    if ($mapping -ne [IntPtr]::Zero) { [void][ApexFoundry.AcPhysicsProbe]::CloseHandle($mapping) }
}
