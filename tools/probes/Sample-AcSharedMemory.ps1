# ApexFoundry M1 diagnostic sampler
# Samples selected original Assetto Corsa shared-memory fields read-only.
# Opens each mapping once, keeps read-only views for the capture, and closes
# all handles/views on exit. This is an investigation tool, not product code.
#
# Windows PowerShell 5.1 compatible.
# Run while AC2014 is active:
#   powershell -NoProfile -ExecutionPolicy Bypass -File ".\Sample-AcSharedMemory.ps1"
#
# Default capture: 15 seconds at 100 ms target intervals (10 Hz).
# Output CSV is written locally. Do not commit telemetry captures to GitHub.

[CmdletBinding()]
param(
    [ValidateRange(1, 120)]
    [int]$DurationSeconds = 15,

    [ValidateRange(20, 2000)]
    [int]$IntervalMilliseconds = 100,

    [string]$OutputPath = ""
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcSharedMemorySampler" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

namespace ApexFoundry {
    public static class AcSharedMemorySampler {
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        public static extern IntPtr OpenFileMapping(
            uint desiredAccess, bool inheritHandle, string name);

        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern IntPtr MapViewOfFile(
            IntPtr mapping, uint desiredAccess, uint offsetHigh,
            uint offsetLow, UIntPtr bytesToMap);

        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool UnmapViewOfFile(IntPtr address);

        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool CloseHandle(IntPtr handle);
    }
}
"@
}

function Open-ReadOnlyView([string]$Name, [int]$Bytes) {
    $mapping = [ApexFoundry.AcSharedMemorySampler]::OpenFileMapping(
        0x0004, $false, $Name) # FILE_MAP_READ
    if ($mapping -eq [IntPtr]::Zero) {
        $code = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
        throw "Cannot open $Name (Windows error $code)"
    }

    $view = [IntPtr]::Zero
    try {
        $view = [ApexFoundry.AcSharedMemorySampler]::MapViewOfFile(
            $mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]$Bytes))
        if ($view -eq [IntPtr]::Zero) {
            $code = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
            throw "Cannot map read-only view of $Name (Windows error $code)"
        }

        return [pscustomobject]@{
            Name = $Name
            Mapping = $mapping
            View = $view
            Bytes = $Bytes
        }
    }
    catch {
        [void][ApexFoundry.AcSharedMemorySampler]::CloseHandle($mapping)
        throw
    }
}

function Read-ViewBytes($Handle) {
    $buffer = New-Object byte[] $Handle.Bytes
    [Runtime.InteropServices.Marshal]::Copy($Handle.View, $buffer, 0, $Handle.Bytes)
    return ,$buffer
}

$handles = @()
$samples = New-Object System.Collections.Generic.List[object]

if ([string]::IsNullOrWhiteSpace($OutputPath)) {
    $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
    $OutputPath = Join-Path (Get-Location) "ApexFoundry-AC2014-sample-$stamp.csv"
}

try {
    Write-Host "ApexFoundry AC2014 read-only shared-memory sampler"
    Write-Host ("Duration: {0}s | Target interval: {1}ms" -f $DurationSeconds, $IntervalMilliseconds)
    Write-Host "Opening read-only mappings..."

    $handles += Open-ReadOnlyView "Local\acpmf_physics" 64
    $handles += Open-ReadOnlyView "Local\acpmf_graphics" 192

    Write-Host "Mappings opened. Sampling; do not close Assetto Corsa during capture."
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $nextTick = 0L
    $sampleNumber = 0

    while ($clock.Elapsed.TotalSeconds -lt $DurationSeconds) {
        $physics = Read-ViewBytes $handles[0]
        $graphics = Read-ViewBytes $handles[1]
        $sampleNumber++

        $samples.Add([pscustomobject]@{
            Sample = $sampleNumber
            TimestampUtc = [DateTime]::UtcNow.ToString("o")
            ElapsedMs = [math]::Round($clock.Elapsed.TotalMilliseconds, 3)
            PhysicsPacketId = [BitConverter]::ToInt32($physics, 0)
            Throttle = [BitConverter]::ToSingle($physics, 4)
            Brake = [BitConverter]::ToSingle($physics, 8)
            Fuel = [BitConverter]::ToSingle($physics, 12)
            GearRaw = [BitConverter]::ToInt32($physics, 16)
            RPM = [BitConverter]::ToInt32($physics, 20)
            SpeedKmh = [BitConverter]::ToSingle($physics, 28)
            GraphicsPacketId = [BitConverter]::ToInt32($graphics, 0)
            StatusRaw = [BitConverter]::ToInt32($graphics, 4)
            SessionRaw = [BitConverter]::ToInt32($graphics, 8)
            CompletedLaps = [BitConverter]::ToInt32($graphics, 132)
            CurrentSectorIndex = [BitConverter]::ToInt32($graphics, 164)
        })

        $nextTick += $IntervalMilliseconds
        $remaining = $nextTick - [int64]$clock.Elapsed.TotalMilliseconds
        if ($remaining -gt 0) {
            Start-Sleep -Milliseconds ([int]$remaining)
        }
    }

    $clock.Stop()
    $samples | Export-Csv -LiteralPath $OutputPath -NoTypeInformation -Encoding UTF8

    $physicsDistinct = @($samples | Select-Object -ExpandProperty PhysicsPacketId -Unique).Count
    $graphicsDistinct = @($samples | Select-Object -ExpandProperty GraphicsPacketId -Unique).Count
    $elapsed = [double]$samples[$samples.Count - 1].ElapsedMs

    Write-Host ""
    Write-Host "[CAPTURE SUMMARY]"
    Write-Host ("Samples: {0}" -f $samples.Count)
    Write-Host ("Elapsed: {0:N1} ms" -f $elapsed)
    Write-Host ("Observed average sample interval: {0:N1} ms" -f ($elapsed / [math]::Max(1, ($samples.Count - 1))))
    Write-Host ("Distinct physics packet IDs: {0}" -f $physicsDistinct)
    Write-Host ("Distinct graphics packet IDs: {0}" -f $graphicsDistinct)
    Write-Host ("CSV: {0}" -f (Resolve-Path -LiteralPath $OutputPath).Path)
    Write-Host ""
    Write-Host "The requested interval is a sampler target, not a claimed simulator update rate."
    Write-Host "Keep this CSV private; it may contain session-derived telemetry."
}
catch {
    Write-Error $_
    Write-Host "Sampling failed. No simulator memory was written."
    exit 1
}
finally {
    foreach ($handle in $handles) {
        if ($handle.View -ne [IntPtr]::Zero) {
            [void][ApexFoundry.AcSharedMemorySampler]::UnmapViewOfFile($handle.View)
        }
        if ($handle.Mapping -ne [IntPtr]::Zero) {
            [void][ApexFoundry.AcSharedMemorySampler]::CloseHandle($handle.Mapping)
        }
    }
}
