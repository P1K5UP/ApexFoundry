#requires -Version 5.1
<#
.SYNOPSIS
  Read-only AC2014 steering and vehicle-dynamics convention probe for ApexFoundry M1.

.DESCRIPTION
  Samples the original AC physics shared-memory page at a monotonic 50 Hz target.
  Compares:
    - steering input (steerAngle) with local yaw angular velocity;
    - heading derivative with local yaw angular velocity;
    - body-frame velocity derivatives (with rotational correction) against accG.
  The comparisons test documented-layout hypotheses; they do not assume the
  units, axes or signs are correct. No files are created and simulator memory
  is never modified.

.NOTES
  Windows PowerShell 5.1. Original Assetto Corsa 2014 only; no CSP/CM dependency.
  Requires the AC 1.16.x physics layout including localAngularVel/localVelocity.
#>
[CmdletBinding()]
param(
    [ValidateRange(30, 180)]
    [int]$CaptureSeconds = 60,
    [ValidateRange(10, 100)]
    [int]$IntervalMilliseconds = 20
)

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcDynamicsProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace ApexFoundry {
    public static class AcDynamicsProbe {
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
        public static extern IntPtr OpenFileMapping(uint access, bool inherit, string name);
        [DllImport("kernel32.dll", SetLastError=true)]
        public static extern IntPtr MapViewOfFile(IntPtr mapping, uint access, uint high, uint low, UIntPtr bytes);
        [DllImport("kernel32.dll", SetLastError=true)]
        public static extern bool UnmapViewOfFile(IntPtr address);
        [DllImport("kernel32.dll", SetLastError=true)]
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

function Read-Float([byte[]]$Data, [int]$Offset) {
    if ($null -eq $Data -or $Offset -lt 0 -or ($Offset + 4) -gt $Data.Length) {
        throw "Read-Float bounds failure at offset $Offset (available bytes: $($Data.Length))."
    }
    return [double][BitConverter]::ToSingle($Data, $Offset)
}
function Read-Int([byte[]]$Data, [int]$Offset) {
    if ($null -eq $Data -or $Offset -lt 0 -or ($Offset + 4) -gt $Data.Length) {
        throw "Read-Int bounds failure at offset $Offset (available bytes: $($Data.Length))."
    }
    return [int][BitConverter]::ToInt32($Data, $Offset)
}
function New-Range {
    return @{ Min=[double]::PositiveInfinity; Max=[double]::NegativeInfinity; Sum=0.0; Count=0 }
}
function Add-Range([hashtable]$Stats, [double]$Value) {
    if ([double]::IsNaN($Value) -or [double]::IsInfinity($Value)) { return }
    if ($Value -lt $Stats.Min) { $Stats.Min=$Value }
    if ($Value -gt $Stats.Max) { $Stats.Max=$Value }
    $Stats.Sum += $Value
    $Stats.Count++
}
function Show-Range([string]$Name, [hashtable]$Stats, [string]$Format="N3") {
    if ($Stats.Count -eq 0) {
        Write-Host ("{0}: no samples" -f $Name)
    } else {
        Write-Host ("{0}: min {1}; max {2}; mean {3}; n={4}" -f $Name,
            $Stats.Min.ToString($Format),$Stats.Max.ToString($Format),
            ($Stats.Sum/$Stats.Count).ToString($Format),$Stats.Count)
    }
}
function New-PairStats {
    return @{ N=0; SX=0.0; SY=0.0; SXX=0.0; SYY=0.0; SXY=0.0 }
}
function Add-Pair([hashtable]$Stats, [double]$X, [double]$Y) {
    if ([double]::IsNaN($X) -or [double]::IsNaN($Y) -or
        [double]::IsInfinity($X) -or [double]::IsInfinity($Y)) { return }
    $Stats.N++
    $Stats.SX += $X; $Stats.SY += $Y
    $Stats.SXX += $X*$X; $Stats.SYY += $Y*$Y; $Stats.SXY += $X*$Y
}
function Show-Pair([string]$Name, [hashtable]$Stats) {
    if ($Stats.N -lt 10) {
        Write-Host ("{0}: insufficient paired samples (n={1})" -f $Name,$Stats.N)
        return
    }
    $n=[double]$Stats.N
    $cov=$Stats.SXY-($Stats.SX*$Stats.SY/$n)
    $vx=$Stats.SXX-($Stats.SX*$Stats.SX/$n)
    $vy=$Stats.SYY-($Stats.SY*$Stats.SY/$n)
    if ($vx -le 0 -or $vy -le 0) {
        Write-Host ("{0}: no usable variation (n={1})" -f $Name,$Stats.N)
        return
    }
    $corr=$cov/[Math]::Sqrt($vx*$vy)
    $slope=$cov/$vx
    $intercept=($Stats.SY/$n)-($slope*$Stats.SX/$n)
    Write-Host ("{0}: n={1}; Pearson r={2:N3}; slope Y/X={3:N3}; intercept={4:N3}" -f $Name,$Stats.N,$corr,$slope,$intercept)
}

$mapping=[IntPtr]::Zero
$view=[IntPtr]::Zero
try {
    Write-Host "ApexFoundry AC2014 steering and dynamics convention probe"
    Write-Host ("Capture: {0}s; target interval: {1}ms" -f $CaptureSeconds,$IntervalMilliseconds)
    Write-Host "Read-only shared-memory access. No files are created."
    Write-Host "Use a session with several left and right turns, plus safe acceleration and braking."
    Write-Host ""

    $mapping=[ApexFoundry.AcDynamicsProbe]::OpenFileMapping(0x0004,$false,"Local\acpmf_physics")
    if($mapping -eq [IntPtr]::Zero){throw "Cannot open read-only Local\acpmf_physics."}
    $view=[ApexFoundry.AcDynamicsProbe]::MapViewOfFile($mapping,0x0004,0,0,[UIntPtr]::new([uint64]600))
    if($view -eq [IntPtr]::Zero){throw "Cannot map the required physics shared-memory view read-only."}

    $ranges=@{}
    foreach($name in @("SteerAngle","SpeedKmh","Heading","Pitch","Roll","AccGX","AccGY","AccGZ","LocalVelocityX","LocalVelocityY","LocalVelocityZ","LocalAngularVelocityX","LocalAngularVelocityY","LocalAngularVelocityZ")) {
        $ranges[$name]=New-Range
    }
    $steerYaw=New-PairStats
    $headingYawRate=New-PairStats
    $lateralAcceleration=New-PairStats
    $longitudinalAcceleration=New-PairStats
    $sampleIntervals=New-Range
    $sampleCount=0; $uniqueIds=@{}; $nonIncreasing=0; $missedSlots=0
    $lastTick=$null; $previous=$null
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $frequency=[Diagnostics.Stopwatch]::Frequency
    $intervalTicks=[long][Math]::Max(1,[Math]::Round(($IntervalMilliseconds/1000.0)*$frequency))
    $nextDeadline=[Diagnostics.Stopwatch]::GetTimestamp()
    $g=9.80665

    while($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        $tick=[Diagnostics.Stopwatch]::GetTimestamp()
        if($null -ne $lastTick){Add-Range $sampleIntervals ((($tick-$lastTick)*1000.0)/$frequency)}
        $lastTick=$tick
        $data=[ApexFoundry.AcDynamicsProbe]::CopyBytes($view,600)
        $packetId=Read-Int $data 0
        $sampleCount++; $uniqueIds[[string]$packetId]=$true

        $steer=Read-Float $data 24
        $speed=Read-Float $data 28
        $accX=Read-Float $data 44; $accY=Read-Float $data 48; $accZ=Read-Float $data 52
        $heading=Read-Float $data 208; $pitch=Read-Float $data 212; $roll=Read-Float $data 216
        $omegaX=Read-Float $data 296; $omegaY=Read-Float $data 300; $omegaZ=Read-Float $data 304
        $velX=Read-Float $data 568; $velY=Read-Float $data 572; $velZ=Read-Float $data 576

        if($null -ne $previous) {
            $dt=($tick-$previous.Tick)/[double]$frequency
            if($dt -gt 0 -and $dt -lt 0.5) {
                $headingDelta=$heading-$previous.Heading
                if($headingDelta -gt [Math]::PI){$headingDelta-=2.0*[Math]::PI}
                elseif($headingDelta -lt -[Math]::PI){$headingDelta+=2.0*[Math]::PI}
                $headingRate=$headingDelta/$dt

                # In a rotating body frame: a_body = d(v_body)/dt + omega x v_body.
                # Local AC axis hypothesis: X=left, Y=up, Z=forward.
                $dvX=($velX-$previous.VelX)/$dt
                $dvY=($velY-$previous.VelY)/$dt
                $dvZ=($velZ-$previous.VelZ)/$dt
                $predAccX=$dvX+($omegaY*$velZ)-($omegaZ*$velY)
                $predAccZ=$dvZ+($omegaX*$velY)-($omegaY*$velX)

                if($speed -ge 15.0) {
                    Add-Pair $headingYawRate $headingRate $omegaY
                    Add-Pair $lateralAcceleration $predAccX ($accX*$g)
                    Add-Pair $longitudinalAcceleration $predAccZ ($accZ*$g)
                }
                if($speed -ge 20.0 -and [Math]::Abs($steer) -ge 0.02 -and [Math]::Abs($omegaY) -ge 0.02) {
                    Add-Pair $steerYaw $steer $omegaY
                }
            }
        }

        Add-Range $ranges["SteerAngle"] $steer
        Add-Range $ranges["SpeedKmh"] $speed
        Add-Range $ranges["Heading"] $heading
        Add-Range $ranges["Pitch"] $pitch
        Add-Range $ranges["Roll"] $roll
        Add-Range $ranges["AccGX"] $accX
        Add-Range $ranges["AccGY"] $accY
        Add-Range $ranges["AccGZ"] $accZ
        Add-Range $ranges["LocalVelocityX"] $velX
        Add-Range $ranges["LocalVelocityY"] $velY
        Add-Range $ranges["LocalVelocityZ"] $velZ
        Add-Range $ranges["LocalAngularVelocityX"] $omegaX
        Add-Range $ranges["LocalAngularVelocityY"] $omegaY
        Add-Range $ranges["LocalAngularVelocityZ"] $omegaZ

        if($null -ne $previous -and $packetId -le $previous.PacketId){$nonIncreasing++}
        $previous=[pscustomobject]@{
            Tick=$tick; PacketId=$packetId; Heading=$heading
            VelX=$velX; VelY=$velY; VelZ=$velZ
        }

        $nextDeadline += $intervalTicks
        $now=[Diagnostics.Stopwatch]::GetTimestamp()
        if($now -lt $nextDeadline) {
            $remainingMs=(($nextDeadline-$now)*1000.0)/$frequency
            if($remainingMs -ge 1.0){[System.Threading.Thread]::Sleep([int][Math]::Floor($remainingMs))}
        } else {
            $late=$now-$nextDeadline
            $skipped=[long][Math]::Floor($late/[double]$intervalTicks)+1
            $missedSlots += $skipped
            $nextDeadline += ($skipped*$intervalTicks)
        }
    }
    $watch.Stop()

    Write-Host ""
    Write-Host "[CAPTURE]"
    Write-Host ("Elapsed: {0:N1}s; samples: {1}; distinct physics packet IDs: {2}; non-increasing transitions: {3}" -f $watch.Elapsed.TotalSeconds,$sampleCount,$uniqueIds.Count,$nonIncreasing)
    Write-Host ("Target interval: {0}ms; missed schedule slots: {1}" -f $IntervalMilliseconds,$missedSlots)
    Show-Range "Actual sample interval ms" $sampleIntervals "N2"

    Write-Host ""
    Write-Host "[RAW CHANNEL RANGES - NO UNIT OR SIGN ASSUMPTIONS]"
    foreach($name in @("SteerAngle","SpeedKmh","Heading","Pitch","Roll","AccGX","AccGY","AccGZ","LocalVelocityX","LocalVelocityY","LocalVelocityZ","LocalAngularVelocityX","LocalAngularVelocityY","LocalAngularVelocityZ")) {
        Show-Range $name $ranges[$name]
    }

    Write-Host ""
    Write-Host "[CONVENTION CHECKS - HYPOTHESES, NOT PRE-APPROVED CALIBRATION]"
    Show-Pair "Heading derivative (rad/s hypothesis) vs local angular velocity Y" $headingYawRate
    Show-Pair "SteerAngle vs local angular velocity Y (moving/turning samples)" $steerYaw
    Show-Pair "Body lateral acceleration: velocity-derived vs accG X * 9.80665" $lateralAcceleration
    Show-Pair "Body longitudinal acceleration: velocity-derived vs accG Z * 9.80665" $longitudinalAcceleration

    Write-Host ""
    Write-Host "Interpretation guide:"
    Write-Host "- Correlation sign tests direction; slope tests relative scale. Neither alone proves field semantics."
    Write-Host "- Acceleration comparisons include omega x velocity for a rotating body frame; sharp impacts and rough surfaces can distort them."
    Write-Host "- Heading/local-angular-velocity comparison is filtered to speed >= 15 km/h; steering comparison also requires turning input."
    Write-Host "- A low correlation or implausible slope means retain the affected channels as raw-only."
    Write-Host "No telemetry payloads were saved. No simulator memory was modified."
}
catch {
    Write-Host ""
    Write-Host "DIAGNOSTIC ERROR DETAILS" -ForegroundColor Red
    Write-Host ("Message: " + $_.Exception.Message)
    Write-Host ("Script line: " + $_.InvocationInfo.ScriptLineNumber)
    Write-Host ("Command: " + $_.InvocationInfo.Line)
    Write-Host ("Position: " + $_.InvocationInfo.PositionMessage)
    Write-Host "Probe stopped. No simulator memory was modified."
    exit 1
}
finally {
    if($view -ne [IntPtr]::Zero){[void][ApexFoundry.AcDynamicsProbe]::UnmapViewOfFile($view)}
    if($mapping -ne [IntPtr]::Zero){[void][ApexFoundry.AcDynamicsProbe]::CloseHandle($mapping)}
}
