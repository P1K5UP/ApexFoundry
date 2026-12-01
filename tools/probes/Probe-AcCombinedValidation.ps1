#requires -Version 5.1
<#
.SYNOPSIS
  Combined read-only AC2014 telemetry validation capture for ApexFoundry M1.

.DESCRIPTION
  Samples original Assetto Corsa shared memory and UDP RTCarInfo together.
  Reports session/lap/pit-related state observations, UDP clutch/steering,
  UDP/shared-memory comparisons, packet timing, and per-wheel tyre channels.
  Does not write telemetry files or modify simulator memory.

.NOTES
  Run once per fresh tyre compound. Use the same car, circuit and setup.
  Requires original Assetto Corsa (2014) with its UDP remote telemetry enabled.
  Windows PowerShell 5.1. No Content Manager or CSP dependency.
  Field offsets follow the documented original-AC SPageFilePhysics and
  SPageFileGraphic layouts and the previously validated RTCarInfo packet.
  Observations are diagnostic, not proof of every field's semantics.
#>
[CmdletBinding()]
param(
    [ValidateRange(60, 600)]
    [int]$CaptureSeconds = 300,
    [ValidateRange(20, 500)]
    [int]$SampleIntervalMilliseconds = 100,
    [string]$ServerAddress = "127.0.0.1",
    [ValidateRange(1, 65535)]
    [int]$ServerPort = 9996
)

$ErrorActionPreference = "Stop"
if (-not ("ApexFoundry.AcCombinedProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace ApexFoundry {
    public static class AcCombinedProbe {
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
        public static extern IntPtr OpenFileMapping(uint access, bool inherit, string name);
        [DllImport("kernel32.dll", SetLastError=true)]
        public static extern IntPtr MapViewOfFile(IntPtr mapping, uint access, uint high, uint low, UIntPtr bytes);
        [DllImport("kernel32.dll", SetLastError=true)]
        public static extern bool UnmapViewOfFile(IntPtr address);
        [DllImport("kernel32.dll", SetLastError=true)]
        public static extern bool CloseHandle(IntPtr handle);
        public static byte[] CopyBytes(IntPtr address, int count) {
            byte[] data = new byte[count]; Marshal.Copy(address, data, 0, count); return data;
        }
    }
}
"@
}

function New-Stats {
    return @{ First=[double]::NaN; Last=[double]::NaN; Min=[double]::PositiveInfinity; Max=[double]::NegativeInfinity; Sum=0.0; Count=0; Distinct=@{} }
}
function Add-Value([hashtable]$s,[double]$v) {
    if ([double]::IsNaN($v) -or [double]::IsInfinity($v)) { return }
    if ($s.Count -eq 0) { $s.First=$v }
    $s.Last=$v; if($v -lt $s.Min){$s.Min=$v}; if($v -gt $s.Max){$s.Max=$v}
    $s.Sum += $v; $s.Count++
    $k=$v.ToString("F2",[Globalization.CultureInfo]::InvariantCulture); $s.Distinct[$k]=$true
}
function Show-Stats([string]$n,[hashtable]$s,[string]$fmt="N3") {
    if($s.Count -eq 0){Write-Host ("{0}: no samples" -f $n);return}
    Write-Host ("{0}: first {1}; last {2}; min {3}; max {4}; mean {5}; distinct(0.01) {6}" -f $n,$s.First.ToString($fmt),$s.Last.ToString($fmt),$s.Min.ToString($fmt),$s.Max.ToString($fmt),($s.Sum/$s.Count).ToString($fmt),$s.Distinct.Count)
}
function Read-Float([byte[]]$b,[int]$o) {
    if ($null -eq $b) { throw "Read-Float received a null byte array at offset $o." }
    if ($o -lt 0 -or ($o + 4) -gt $b.Length) {
        throw "Read-Float bounds failure: offset=$o, required=4 bytes, available=$($b.Length)."
    }
    return [double][BitConverter]::ToSingle($b,$o)
}
function Read-Int([byte[]]$b,[int]$o) {
    if ($null -eq $b) { throw "Read-Int received a null byte array at offset $o." }
    if ($o -lt 0 -or ($o + 4) -gt $b.Length) {
        throw "Read-Int bounds failure: offset=$o, required=4 bytes, available=$($b.Length)."
    }
    return [int][BitConverter]::ToInt32($b,$o)
}
function New-Handshake([int]$op) {
    $b=New-Object byte[] 12
    [Array]::Copy([BitConverter]::GetBytes([int]1),0,$b,0,4)
    [Array]::Copy([BitConverter]::GetBytes([int]1),0,$b,4,4)
    [Array]::Copy([BitConverter]::GetBytes([int]$op),0,$b,8,4)
    return ,$b
}

$physMap=[IntPtr]::Zero; $physView=[IntPtr]::Zero
$graphMap=[IntPtr]::Zero; $graphView=[IntPtr]::Zero
$staticMap=[IntPtr]::Zero; $staticView=[IntPtr]::Zero
$udp=$null; $subscribed=$false
try {
    Write-Host "ApexFoundry AC2014 combined read-only validation"
    Write-Host ("Capture: {0}s; shared-memory sample target: {1}ms" -f $CaptureSeconds,$SampleIntervalMilliseconds)
    Write-Host ("UDP endpoint: {0}:{1}" -f $ServerAddress,$ServerPort)
    Write-Host "No files are created. No simulator memory is modified."
    Write-Host ""

    $physMap=[ApexFoundry.AcCombinedProbe]::OpenFileMapping(0x0004,$false,"Local\acpmf_physics")
    if($physMap -eq [IntPtr]::Zero){throw "Cannot open read-only Local\acpmf_physics."}
    $physView=[ApexFoundry.AcCombinedProbe]::MapViewOfFile($physMap,0x0004,0,0,[UIntPtr]::new([uint64]256))
    if($physView -eq [IntPtr]::Zero){throw "Cannot map physics shared memory read-only."}

    $graphMap=[ApexFoundry.AcCombinedProbe]::OpenFileMapping(0x0004,$false,"Local\acpmf_graphics")
    if($graphMap -eq [IntPtr]::Zero){throw "Cannot open read-only Local\acpmf_graphics."}
    $graphView=[ApexFoundry.AcCombinedProbe]::MapViewOfFile($graphMap,0x0004,0,0,[UIntPtr]::new([uint64]168))
    if($graphView -eq [IntPtr]::Zero){throw "Cannot map graphics shared memory read-only."}

    $staticMap=[ApexFoundry.AcCombinedProbe]::OpenFileMapping(0x0004,$false,"Local\acpmf_static")
    if($staticMap -eq [IntPtr]::Zero){throw "Cannot open read-only Local\acpmf_static."}
    $staticView=[ApexFoundry.AcCombinedProbe]::MapViewOfFile($staticMap,0x0004,0,0,[UIntPtr]::new([uint64]200))
    if($staticView -eq [IntPtr]::Zero){throw "Cannot map static shared memory read-only."}
    $staticData=[ApexFoundry.AcCombinedProbe]::CopyBytes($staticView,200)
    $carModel=[Text.Encoding]::Unicode.GetString($staticData,68,66).Trim([char]0)
    $trackName=[Text.Encoding]::Unicode.GetString($staticData,134,66).Trim([char]0)
    Write-Host ("Detected car model: {0}; track: {1}" -f $carModel,$trackName)

    $udp=New-Object System.Net.Sockets.UdpClient
    $udp.Client.ReceiveTimeout=25
    $udp.Connect($ServerAddress,$ServerPort)
    $handshake=New-Handshake 0
    $deadline=[DateTime]::UtcNow.AddSeconds(8); $gotHandshake=$false
    while([DateTime]::UtcNow -lt $deadline -and -not $gotHandshake) {
        [void]$udp.Send($handshake,$handshake.Length)
        try {
            $remote=New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any,0)
            $response=$udp.Receive([ref]$remote)
            if($response.Length -gt 0){$gotHandshake=$true}
        } catch [System.Net.Sockets.SocketException] {
            if($_.Exception.SocketErrorCode -ne [System.Net.Sockets.SocketError]::TimedOut){throw}
            Start-Sleep -Milliseconds 250
        }
    }
    if(-not $gotHandshake){throw "No UDP handshake response within 8 seconds. Check AC remote telemetry availability."}
    Write-Host ("UDP handshake received ({0} bytes)." -f $response.Length)
    $subscribe=New-Handshake 1; [void]$udp.Send($subscribe,$subscribe.Length); $subscribed=$true

    $names=@("Pressure W1","Pressure W2","Pressure W3","Pressure W4","Wear W1","Wear W2","Wear W3","Wear W4","CoreTemp W1","CoreTemp W2","CoreTemp W3","CoreTemp W4")
    $stats=@{}; foreach($n in $names){$stats[$n]=New-Stats}
    $udpStats=@{}; foreach($n in @("UDP speed kmh","UDP throttle","UDP brake","UDP clutch","UDP steering raw","UDP RPM","UDP gear raw","UDP lap time ms","UDP normalized position")){$udpStats[$n]=New-Stats}
    $diffStats=@{}; foreach($n in @("Speed difference kmh","Throttle difference","Brake difference","RPM difference Int32","RPM difference float reinterpretation","Shared RPM Int32","Shared RPM float reinterpretation","Shared snapshot minus UDP receive-processing ms")){$diffStats[$n]=New-Stats}

    $sampleCount=0; $physicsIds=@{}; $nonIncreasing=0; $previousPhysicsId=$null
    $sampleIntervals=New-Stats; $iterationDurations=New-Stats; $lastSampleTick=$null
    $missedScheduleSlots=0; $maxUdpDrainBatch=0
    $udpCount=0; $otherPackets=0; $invalidPackets=0; $intervals=New-Stats; $previousUdpTick=$null
    $compareCount=0; $gearMismatches=0
    $lapWraps=0; $lapResets=0; $previousPosition=$null; $previousLapTime=$null
    $stateTransitions=@{}; $previousState=$null; $pitLimiterActive=0
    $capture=[Diagnostics.Stopwatch]::StartNew()
    $scheduleFrequency=[Diagnostics.Stopwatch]::Frequency
    $intervalTicks=[long][Math]::Max(1,[Math]::Round(($SampleIntervalMilliseconds/1000.0)*$scheduleFrequency))
    $nextDeadlineTick=[Diagnostics.Stopwatch]::GetTimestamp()
    Write-Host "Capture is live. Start from the pits, drive normally, complete laps, and return to the pits if practical."
    Write-Host "Avoid deliberate tyre abuse. The capture ends automatically."
    Write-Host ""

    while($capture.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $sampleStartTick=[Diagnostics.Stopwatch]::GetTimestamp()
        if($null -ne $lastSampleTick){Add-Value $sampleIntervals ((($sampleStartTick-$lastSampleTick)*1000.0)/$scheduleFrequency)}
        $lastSampleTick=$sampleStartTick
        $udpDrainBatch=0
        $p=[ApexFoundry.AcCombinedProbe]::CopyBytes($physView,256)
        $g=[ApexFoundry.AcCombinedProbe]::CopyBytes($graphView,168)
        $physicsPacketId=Read-Int $p 0; $sampleCount++; $physicsIds[[string]$physicsPacketId]=$true
        if($null -ne $previousPhysicsId -and ([long]$physicsPacketId - [long]$previousPhysicsId) -le 0){$nonIncreasing++}
        $previousPhysicsId=$physicsPacketId

        $pitLimiter=Read-Int $p 248
        if($pitLimiter -ne 0){$pitLimiterActive++}
        $status=Read-Int $g 4; $session=Read-Int $g 8
        $completed=Read-Int $g 132; $sector=Read-Int $g 164
        $state=("{0}/{1}/L{2}/S{3}" -f $status,$session,$completed,$sector)
        if($null -ne $previousState -and $state -ne $previousState) {
            if(-not $stateTransitions.ContainsKey($state)){$stateTransitions[$state]=0}
            $stateTransitions[$state]++
        }
        $previousState=$state

        $wheelOffsets=@{Pressure=88;Wear=120;CoreTemp=152}
        foreach($kind in $wheelOffsets.Keys){
            for($i=0;$i -lt 4;$i++){
                $v=Read-Float $p ($wheelOffsets[$kind]+(4*$i))
                $label=switch($kind){"Pressure"{"Pressure W$($i+1)"};"Wear"{"Wear W$($i+1)"};default{"CoreTemp W$($i+1)"}}
                Add-Value $stats[$label] $v
            }
        }

        # Drain only packets already queued. Poll(0) is non-blocking; a blocking
        # Receive loop here can starve the outer shared-memory sampling loop.
        $comparisonPacket=$null
        while($udp.Client.Poll(0,[System.Net.Sockets.SelectMode]::SelectRead)) {
            try {
                $remote=New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any,0)
                $packet=$udp.Receive([ref]$remote)
            } catch [System.Net.Sockets.SocketException] {
                if($_.Exception.SocketErrorCode -eq [System.Net.Sockets.SocketError]::WouldBlock -or
                   $_.Exception.SocketErrorCode -eq [System.Net.Sockets.SocketError]::TimedOut) { break }
                throw
            }
            if($packet.Length -ne 328 -or [char]$packet[0] -ne 'a'){$otherPackets++;continue}
            if($packet.Length -lt 8){$invalidPackets++;continue}
            if((Read-Int $packet 4) -ne 328){$invalidPackets++;continue}
            $tick=[Diagnostics.Stopwatch]::GetTimestamp()
            if($null -ne $previousUdpTick){Add-Value $intervals ((($tick-$previousUdpTick)*1000.0)/[Diagnostics.Stopwatch]::Frequency)}
            $previousUdpTick=$tick; $udpCount++; $udpDrainBatch++
            $us=Read-Float $packet 8; $ut=Read-Float $packet 56; $ub=Read-Float $packet 60
            $uc=Read-Float $packet 64; $ur=Read-Float $packet 68; $ust=Read-Float $packet 72
            $ug=[double](Read-Int $packet 76)
            $ult=[double][BitConverter]::ToUInt32($packet,40); $upos=Read-Float $packet 308
            Add-Value $udpStats["UDP speed kmh"] $us; Add-Value $udpStats["UDP throttle"] $ut
            Add-Value $udpStats["UDP brake"] $ub; Add-Value $udpStats["UDP clutch"] $uc
            Add-Value $udpStats["UDP steering raw"] $ust; Add-Value $udpStats["UDP RPM"] $ur
            Add-Value $udpStats["UDP gear raw"] $ug; Add-Value $udpStats["UDP lap time ms"] $ult
            Add-Value $udpStats["UDP normalized position"] $upos
            if($null -ne $previousPosition -and $previousPosition -gt 0.8 -and $upos -lt 0.2){$lapWraps++}
            $previousPosition=$upos
            if($null -ne $previousLapTime -and $previousLapTime -gt 5000 -and $ult -lt ($previousLapTime-1000)){$lapResets++}
            $previousLapTime=$ult
            # Compare the newest packet drained in this sampling interval with
            # this shared-memory snapshot; retain all packets for UDP statistics.
            $comparisonPacket=[pscustomobject]@{Speed=$us;Throttle=$ut;Brake=$ub;RPM=$ur;Gear=$ug;ReceiveTick=$tick}
        }

        if($udpDrainBatch -gt $maxUdpDrainBatch){$maxUdpDrainBatch=$udpDrainBatch}
        if($null -ne $comparisonPacket) {
            # Refresh shared memory after draining UDP so the paired snapshot is taken immediately after the newest packet was dequeued. This is host processing-to-snapshot time, not network arrival time.
            $pCompare=[ApexFoundry.AcCombinedProbe]::CopyBytes($physView,256)
            $sharedSnapshotTick=[Diagnostics.Stopwatch]::GetTimestamp()
            $ms=Read-Float $pCompare 28; $mt=Read-Float $pCompare 4; $mb=Read-Float $pCompare 8
            $mrInt=[double](Read-Int $pCompare 20); $mrFloat=Read-Float $pCompare 20; $mg=[double](Read-Int $pCompare 16)
            Add-Value $diffStats["Shared RPM Int32"] $mrInt
            Add-Value $diffStats["Shared RPM float reinterpretation"] $mrFloat
            Add-Value $diffStats["Shared snapshot minus UDP receive-processing ms"] ((($sharedSnapshotTick-$comparisonPacket.ReceiveTick)*1000.0)/[Diagnostics.Stopwatch]::Frequency)
            Add-Value $diffStats["Speed difference kmh"] ([Math]::Abs($comparisonPacket.Speed-$ms))
            Add-Value $diffStats["Throttle difference"] ([Math]::Abs($comparisonPacket.Throttle-$mt))
            Add-Value $diffStats["Brake difference"] ([Math]::Abs($comparisonPacket.Brake-$mb))
            Add-Value $diffStats["RPM difference Int32"] ([Math]::Abs($comparisonPacket.RPM-$mrInt))
            Add-Value $diffStats["RPM difference float reinterpretation"] ([Math]::Abs($comparisonPacket.RPM-$mrFloat))
            if($comparisonPacket.Gear -ne $mg){$gearMismatches++}; $compareCount++
        }
        # Fixed-rate scheduler: the requested interval is start-to-start, not an
        # additional sleep after processing. Count and skip missed deadlines
        # rather than running catch-up bursts that distort the capture.
        $iterationEndTick=[Diagnostics.Stopwatch]::GetTimestamp()
        Add-Value $iterationDurations ((($iterationEndTick-$sampleStartTick)*1000.0)/$scheduleFrequency)
        $nextDeadlineTick += $intervalTicks
        $nowTick=[Diagnostics.Stopwatch]::GetTimestamp()
        if($nowTick -lt $nextDeadlineTick) {
            $remainingMs=(($nextDeadlineTick-$nowTick)*1000.0)/$scheduleFrequency
            if($remainingMs -ge 1.0){[System.Threading.Thread]::Sleep([int][Math]::Floor($remainingMs))}
        } else {
            $lateTicks=$nowTick-$nextDeadlineTick
            $skipped=[long][Math]::Floor($lateTicks/[double]$intervalTicks)+1
            $missedScheduleSlots += $skipped
            $nextDeadlineTick += ($skipped*$intervalTicks)
        }
    }
    $capture.Stop()

    Write-Host ""
    Write-Host "================ CAPTURE SUMMARY ================" -ForegroundColor Cyan
    Write-Host ("Elapsed: {0:N1}s; shared-memory samples: {1}; distinct physics packet IDs: {2}; non-increasing transitions: {3}" -f $capture.Elapsed.TotalSeconds,$sampleCount,$physicsIds.Count,$nonIncreasing)
    Write-Host ("Requested sample interval: {0}ms; missed schedule slots: {1}; maximum UDP packets drained in one cycle: {2}" -f $SampleIntervalMilliseconds,$missedScheduleSlots,$maxUdpDrainBatch)
    Show-Stats "Actual shared-memory sample interval ms" $sampleIntervals "N2"
    Show-Stats "Probe iteration processing time ms" $iterationDurations "N2"
    Write-Host ("UDP RTCarInfo packets: {0}; other packets: {1}; malformed RTCarInfo packets: {2}" -f $udpCount,$otherPackets,$invalidPackets)
    Write-Host ("Pit-limiter-active shared-memory samples: {0} (indicator only; not a definitive pit-state detector)" -f $pitLimiterActive)
    Write-Host ("Observed normalized-position wraps: {0}; observed lap-time resets: {1} (heuristic counts)" -f $lapWraps,$lapResets)
    Write-Host ""
    Write-Host "[GRAPHICS STATE TRANSITIONS: status/session/lap/sector raw values]"
    if($stateTransitions.Count -eq 0){Write-Host "No state transitions observed."}
    else{foreach($k in ($stateTransitions.Keys | Sort-Object)){Write-Host ("{0} -> observed {1} time(s)" -f $k,$stateTransitions[$k])}}
    Write-Host ""
    Write-Host "[UDP CHANNELS]"
    foreach($n in @("UDP speed kmh","UDP throttle","UDP brake","UDP clutch","UDP steering raw","UDP RPM","UDP gear raw","UDP lap time ms","UDP normalized position")){Show-Stats $n $udpStats[$n]}
    Write-Host ""
    Write-Host "[UDP INTER-ARRIVAL]"
    Show-Stats "UDP interval ms" $intervals "N2"
    Write-Host ""
    Write-Host "[UDP VS SHARED-MEMORY ABSOLUTE DIFFERENCES]"
    Write-Host ("Paired packet observations: {0}; gear mismatches: {1}" -f $compareCount,$gearMismatches)
    foreach($n in @("Speed difference kmh","Throttle difference","Brake difference","Shared RPM Int32","Shared RPM float reinterpretation","RPM difference Int32","RPM difference float reinterpretation","Shared snapshot minus UDP receive-processing ms")){Show-Stats $n $diffStats[$n]}
    Write-Host ""
    Write-Host "[TYRE CHANNELS - raw units/scales not assumed]"
    foreach($n in @("Pressure W1","Pressure W2","Pressure W3","Pressure W4","CoreTemp W1","CoreTemp W2","CoreTemp W3","CoreTemp W4","Wear W1","Wear W2","Wear W3","Wear W4")){Show-Stats $n $stats[$n]}
    Write-Host ""
    Write-Host "Wheel indices are reported neutrally as W1-W4. Field units/scales and some state semantics remain subject to validation."
    Write-Host "UDP/shared-memory pairs are close in time but not atomic. Wrap/reset and pit-limiter counts are indicators, not authoritative event classifications."
    Write-Host "No telemetry payloads were saved; no simulator memory was modified."
}
catch {
    Write-Host ""
    Write-Host "DIAGNOSTIC ERROR DETAILS" -ForegroundColor Red
    Write-Host ("Message: " + $_.Exception.Message)
    if ($_.Exception.InnerException) { Write-Host ("Inner exception: " + $_.Exception.InnerException.Message) }
    Write-Host ("Script line: " + $_.InvocationInfo.ScriptLineNumber)
    Write-Host ("Command: " + $_.InvocationInfo.Line)
    Write-Host ("Position: " + $_.InvocationInfo.PositionMessage)
    Write-Host ("Stack: " + $_.ScriptStackTrace)
    Write-Host "Diagnostic stopped. No simulator memory was modified."
    exit 1
}
finally {
    if($subscribed -and $null -ne $udp){try{$dismiss=New-Handshake 3;[void]$udp.Send($dismiss,$dismiss.Length)}catch{}}
    if($null -ne $udp){$udp.Close();$udp.Dispose()}
    if($physView -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::UnmapViewOfFile($physView)}
    if($physMap -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::CloseHandle($physMap)}
    if($graphView -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::UnmapViewOfFile($graphView)}
    if($graphMap -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::CloseHandle($graphMap)}
    if($staticView -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::UnmapViewOfFile($staticView)}
    if($staticMap -ne [IntPtr]::Zero){[void][ApexFoundry.AcCombinedProbe]::CloseHandle($staticMap)}
}
