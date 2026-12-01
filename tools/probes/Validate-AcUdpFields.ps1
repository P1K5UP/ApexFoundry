# ApexFoundry M1 diagnostic: original AC2014 UDP field validation
# Read-only. Parses selected RTCarInfo fields and compares overlapping channels
# with original AC shared memory. No telemetry payloads or personal identifiers
# are written to disk or printed.
# Requires Windows PowerShell 5.1. Run while AC2014 is active in Practice.

[CmdletBinding()]
param(
    [ValidateRange(5, 120)]
    [int]$CaptureSeconds = 120,
    [ValidateRange(1, 1000)]
    [int]$SharedMemorySampleEveryPackets = 12,
    [string]$ServerAddress = "127.0.0.1",
    [ValidateRange(1, 65535)]
    [int]$ServerPort = 9996
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcUdpCompare" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

namespace ApexFoundry {
    public static class AcUdpCompare {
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

function New-Stat {
    return @{ Min = [double]::PositiveInfinity; Max = [double]::NegativeInfinity; Sum = 0.0; Count = 0 }
}
function Add-Stat([hashtable]$Stat, [double]$Value) {
    if ([double]::IsNaN($Value) -or [double]::IsInfinity($Value)) { return }
    if ($Value -lt $Stat.Min) { $Stat.Min = $Value }
    if ($Value -gt $Stat.Max) { $Stat.Max = $Value }
    $Stat.Sum += $Value
    $Stat.Count++
}
function Show-Stat([string]$Name, [hashtable]$Stat, [string]$Format = "N2") {
    if ($Stat.Count -eq 0) {
        Write-Host ("{0}: no samples" -f $Name)
    } else {
        Write-Host ("{0}: min {1}, max {2}, mean {3}" -f $Name,
            $Stat.Min.ToString($Format), $Stat.Max.ToString($Format),
            ($Stat.Sum / $Stat.Count).ToString($Format))
    }
}
function Read-Float([byte[]]$Data, [int]$Offset) {
    return [double][BitConverter]::ToSingle($Data, $Offset)
}

$udp = $null
$physicsMapping = [IntPtr]::Zero
$physicsView = [IntPtr]::Zero
$subscribed = $false

try {
    $physicsMapping = [ApexFoundry.AcUdpCompare]::OpenFileMapping(0x0004, $false, "Local\acpmf_physics")
    if ($physicsMapping -eq [IntPtr]::Zero) { throw "Cannot open read-only physics shared memory." }
    $physicsView = [ApexFoundry.AcUdpCompare]::MapViewOfFile($physicsMapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]64))
    if ($physicsView -eq [IntPtr]::Zero) { throw "Cannot map read-only physics shared memory." }

    $udp = New-Object System.Net.Sockets.UdpClient
    $udp.Client.ReceiveTimeout = 100
    $udp.Connect($ServerAddress, $ServerPort)
    $remote = New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any, 0)

    Write-Host "ApexFoundry AC2014 UDP field validation and shared-memory comparison"
    Write-Host ("Target: {0}:{1}" -f $ServerAddress, $ServerPort)
    Write-Host ("Capture: {0}s; shared-memory comparison approximately every {1} UDP packets" -f $CaptureSeconds, $SharedMemorySampleEveryPackets)
    Write-Host "Read-only. No payloads are saved. Keep AC2014 active in Practice."
    Write-Host ""
    Write-Host "Sending handshake..."

    $handshake = New-Object byte[] 12
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $handshake, 0, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $handshake, 4, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]0), 0, $handshake, 8, 4)
    [void]$udp.Send($handshake, $handshake.Length)

    $handshakeReceived = $false
    $handshakeDeadline = [DateTime]::UtcNow.AddSeconds(8)
    while ([DateTime]::UtcNow -lt $handshakeDeadline -and -not $handshakeReceived) {
        try {
            $response = $udp.Receive([ref]$remote)
            if ($response.Length -gt 0) { $handshakeReceived = $true }
        } catch [System.Net.Sockets.SocketException] {
            if ($_.Exception.NativeErrorCode -ne 10060) { throw }
        }
    }
    if (-not $handshakeReceived) { throw "No UDP handshake response within 8 seconds." }
    Write-Host ("Handshake response received: {0} bytes" -f $response.Length)

    $subscribe = New-Object byte[] 12
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $subscribe, 0, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $subscribe, 4, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $subscribe, 8, 4)
    [void]$udp.Send($subscribe, $subscribe.Length)
    $subscribed = $true
    Write-Host "Subscribed. Begin the controlled driving sequence when capture starts."
    Write-Host "For full-lap validation, start near the start/finish line and complete at least one full lap during the capture."
    Write-Host ""

    $speed = New-Stat; $throttle = New-Stat; $brake = New-Stat
    $clutch = New-Stat; $rpm = New-Stat; $steer = New-Stat
    $gear = New-Stat; $lapTime = New-Stat; $trackPosition = New-Stat
    $udpCount = 0; $invalidCount = 0; $otherCount = 0
    $previousPacketTime = $null; $intervals = New-Stat
    $firstTrackPosition = $null; $lastTrackPosition = $null
    $trackPositionWraps = 0; $previousTrackPosition = $null
    $firstLapTime = $null; $lastLapTime = $null
    $lapTimerResets = 0; $previousLapTime = $null
    $compareCount = 0; $gearMismatchCount = 0
    $speedDiff = New-Stat; $throttleDiff = New-Stat; $brakeDiff = New-Stat
    $rpmDiff = New-Stat
    $captureWatch = [Diagnostics.Stopwatch]::StartNew()

    while ($captureWatch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        try {
            $packet = $udp.Receive([ref]$remote)
        } catch [System.Net.Sockets.SocketException] {
            if ($_.Exception.NativeErrorCode -eq 10060) { continue }
            throw
        }

        if ($packet.Length -ne 328 -or [char]$packet[0] -ne 'a') {
            $otherCount++
            continue
        }
        $declaredSize = [BitConverter]::ToInt32($packet, 4)
        if ($declaredSize -ne 328) {
            $invalidCount++
            continue
        }

        $now = [Diagnostics.Stopwatch]::GetTimestamp()
        if ($null -ne $previousPacketTime) {
            $deltaMs = (($now - $previousPacketTime) * 1000.0) / [Diagnostics.Stopwatch]::Frequency
            Add-Stat $intervals $deltaMs
        }
        $previousPacketTime = $now
        $udpCount++

        $uSpeed = Read-Float $packet 8
        $uThrottle = Read-Float $packet 56
        $uBrake = Read-Float $packet 60
        $uClutch = Read-Float $packet 64
        $uRpm = Read-Float $packet 68
        $uSteer = Read-Float $packet 72
        $uGear = [double][BitConverter]::ToInt32($packet, 76)
        $uLapTime = [double][BitConverter]::ToUInt32($packet, 40)
        $uTrackPosition = Read-Float $packet 308

        Add-Stat $speed $uSpeed
        Add-Stat $throttle $uThrottle
        Add-Stat $brake $uBrake
        Add-Stat $clutch $uClutch
        Add-Stat $rpm $uRpm
        Add-Stat $steer $uSteer
        Add-Stat $gear $uGear
        Add-Stat $lapTime $uLapTime
        Add-Stat $trackPosition $uTrackPosition

        if ($null -eq $firstTrackPosition) { $firstTrackPosition = $uTrackPosition }
        $lastTrackPosition = $uTrackPosition
        if ($null -ne $previousTrackPosition -and $previousTrackPosition -gt 0.8 -and $uTrackPosition -lt 0.2) {
            $trackPositionWraps++
        }
        $previousTrackPosition = $uTrackPosition

        if ($null -eq $firstLapTime) { $firstLapTime = $uLapTime }
        $lastLapTime = $uLapTime
        if ($null -ne $previousLapTime -and $previousLapTime -gt 5000 -and $uLapTime -lt ($previousLapTime - 1000)) {
            $lapTimerResets++
        }
        $previousLapTime = $uLapTime

        if (($udpCount % $SharedMemorySampleEveryPackets) -eq 0) {
            $p = [ApexFoundry.AcUdpCompare]::CopyBytes($physicsView, 64)
            $mThrottle = [double][BitConverter]::ToSingle($p, 4)
            $mBrake = [double][BitConverter]::ToSingle($p, 8)
            $mGear = [double][BitConverter]::ToInt32($p, 16)
            $mRpm = [double][BitConverter]::ToInt32($p, 20)
            $mSpeed = [double][BitConverter]::ToSingle($p, 28)

            Add-Stat $speedDiff ([Math]::Abs($uSpeed - $mSpeed))
            Add-Stat $throttleDiff ([Math]::Abs($uThrottle - $mThrottle))
            Add-Stat $brakeDiff ([Math]::Abs($uBrake - $mBrake))
            Add-Stat $rpmDiff ([Math]::Abs($uRpm - $mRpm))
            if ([int]$uGear -ne [int]$mGear) { $gearMismatchCount++ }
            $compareCount++
        }
    }
    $captureWatch.Stop()

    Write-Host ""
    Write-Host "[UDP FIELD SUMMARY]"
    Write-Host ("Valid RTCarInfo packets: {0}" -f $udpCount)
    Write-Host ("Invalid RTCarInfo-sized packets: {0}" -f $invalidCount)
    Write-Host ("Other packets: {0}" -f $otherCount)
    Show-Stat "Speed km/h" $speed
    Show-Stat "Throttle (0-1 expected)" $throttle "N3"
    Show-Stat "Brake (0-1 expected)" $brake "N3"
    Show-Stat "Clutch (0-1 expected)" $clutch "N3"
    Show-Stat "Engine RPM" $rpm "N0"
    Show-Stat "Steer (protocol units to be verified)" $steer "N3"
    Show-Stat "Gear raw (0=R, 1=N, 2=1st)" $gear "N0"
    Show-Stat "Lap time ms" $lapTime "N0"
    Show-Stat "Normalized track position" $trackPosition "N4"
    if ($udpCount -gt 0) {
        Write-Host ("Track position first/last: {0:N4} / {1:N4}" -f $firstTrackPosition, $lastTrackPosition)
    }
    Write-Host ("Detected normalized-position wraps (>0.8 to <0.2): {0}" -f $trackPositionWraps)
    Write-Host ("Detected lap-time resets (>1s backward after 5s): {0}" -f $lapTimerResets)
    if ($udpCount -gt 0) {
        Write-Host ("Lap time first/last (ms): {0:N0} / {1:N0}" -f $firstLapTime, $lastLapTime)
    }
    Show-Stat "UDP inter-arrival ms" $intervals "N2"

    Write-Host ""
    Write-Host "[UDP VS SHARED-MEMORY COMPARISON]"
    Write-Host ("Paired observations: {0}" -f $compareCount)
    Write-Host ("Gear raw mismatches: {0}" -f $gearMismatchCount)
    Show-Stat "Absolute speed difference km/h" $speedDiff "N3"
    Show-Stat "Absolute throttle difference" $throttleDiff "N4"
    Show-Stat "Absolute brake difference" $brakeDiff "N4"
    Show-Stat "Absolute RPM difference" $rpmDiff "N1"
    Write-Host ""
    Write-Host "Comparison reads are close in time but not atomic; small differences are expected."
    Write-Host "This is a diagnostic summary, not proof of field correctness or synchronized sampling."
    Write-Host "No telemetry payloads were written to disk."
}
catch {
    Write-Error $_
    Write-Host "Probe stopped. No simulator memory was modified."
    exit 1
}
finally {
    if ($subscribed -and $null -ne $udp) {
        try {
            $dismiss = New-Object byte[] 12
            [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $dismiss, 0, 4)
            [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $dismiss, 4, 4)
            [Array]::Copy([BitConverter]::GetBytes([int]3), 0, $dismiss, 8, 4)
            [void]$udp.Send($dismiss, $dismiss.Length)
        } catch { }
    }
    if ($null -ne $udp) { $udp.Close() }
    if ($physicsView -ne [IntPtr]::Zero) { [void][ApexFoundry.AcUdpCompare]::UnmapViewOfFile($physicsView) }
    if ($physicsMapping -ne [IntPtr]::Zero) { [void][ApexFoundry.AcUdpCompare]::CloseHandle($physicsMapping) }
}
