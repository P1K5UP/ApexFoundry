#requires -Version 5.1
<#
.SYNOPSIS
  Read-only diagnostic for the original Assetto Corsa UDP remote-telemetry interface.

.DESCRIPTION
  Sends the documented UDP handshake to 127.0.0.1:9996, subscribes to continuous
  updates if a response is received, and reports packet counts, sizes and timing.
  Payload contents are not saved and driver-name fields are not displayed.
  This is an M1 investigation probe, not ApexFoundry product code.

.NOTES
  Protocol reference: original Assetto Corsa UDP Remote Telemetry document
  attributed to Kunos Simulazioni programmer Giovanni Romagnoli (2014).
  The probe only sends HANDSHAKE (0), SUBSCRIBE_UPDATE (1), and DISMISS (3).
#>
[CmdletBinding()]
param(
    [ValidateRange(1, 60)]
    [int]$CaptureSeconds = 10,

    [ValidateRange(1, 30)]
    [int]$HandshakeTimeoutSeconds = 8,

    [ValidateRange(1, 10)]
    [int]$HandshakeRetryMilliseconds = 500,

    [string]$ServerAddress = "127.0.0.1",

    [ValidateRange(1, 65535)]
    [int]$ServerPort = 9996
)

$ErrorActionPreference = "Stop"
$udp = $null
$subscribed = $false

function New-HandshakerPacket {
    param([int]$OperationId)
    $packet = New-Object byte[] 12
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $packet, 0, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]1), 0, $packet, 4, 4)
    [Array]::Copy([BitConverter]::GetBytes([int]$OperationId), 0, $packet, 8, 4)
    return ,$packet
}

try {
    Write-Host "ApexFoundry AC2014 read-only UDP telemetry probe" -ForegroundColor Cyan
    Write-Host ("Target: {0}:{1}" -f $ServerAddress, $ServerPort)
    Write-Host ("Capture: {0}s | Handshake timeout: {1}s" -f $CaptureSeconds, $HandshakeTimeoutSeconds)
    Write-Host "Connecting locally; no telemetry payloads will be saved."

    $udp = New-Object System.Net.Sockets.UdpClient
    $udp.Client.ReceiveTimeout = 500
    $udp.Connect($ServerAddress, $ServerPort)

    $handshakePacket = New-HandshakerPacket -OperationId 0
    $handshakeClock = [System.Diagnostics.Stopwatch]::StartNew()
    $handshakeResponse = $null
    $nextHandshake = 0

    Write-Host "Sending UDP handshake..."
    while ($handshakeClock.Elapsed.TotalSeconds -lt $HandshakeTimeoutSeconds -and $null -eq $handshakeResponse) {
        if ($handshakeClock.ElapsedMilliseconds -ge $nextHandshake) {
            [void]$udp.Send($handshakePacket, $handshakePacket.Length)
            $nextHandshake = $handshakeClock.ElapsedMilliseconds + ($HandshakeRetryMilliseconds)
        }

        try {
            $remoteEndpoint = New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any, 0)
            $handshakeResponse = $udp.Receive([ref]$remoteEndpoint)
        }
        catch [System.Net.Sockets.SocketException] {
            if ($_.Exception.SocketErrorCode -ne [System.Net.Sockets.SocketError]::TimedOut) {
                throw
            }
        }
    }

    if ($null -eq $handshakeResponse) {
        Write-Host ""
        Write-Host "[NO HANDSHAKE RESPONSE]" -ForegroundColor Yellow
        Write-Host "No UDP response arrived before timeout."
        Write-Host "This does not prove the protocol is unavailable; the service may be disabled, blocked, or using a different endpoint."
        Write-Host "No subscription was started."
        exit 2
    }

    Write-Host ("Handshake response received: {0} bytes" -f $handshakeResponse.Length) -ForegroundColor Green
    Write-Host "Subscribing to continuous updates..."
    $subscribePacket = New-HandshakerPacket -OperationId 1
    [void]$udp.Send($subscribePacket, $subscribePacket.Length)
    $subscribed = $true

    $captureClock = [System.Diagnostics.Stopwatch]::StartNew()
    $packetCount = 0
    $carInfoCount = 0
    $otherCount = 0
    $packetSizes = @{}
    $intervalTotalMs = 0.0
    $intervalCount = 0
    $minIntervalMs = [double]::PositiveInfinity
    $maxIntervalMs = 0.0
    $previousPacketMs = $null
    $firstPacketMs = $null
    $lastPacketMs = $null

    while ($captureClock.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        try {
            $remoteEndpoint = New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any, 0)
            $payload = $udp.Receive([ref]$remoteEndpoint)
            $nowMs = $captureClock.Elapsed.TotalMilliseconds

            $packetCount++
            $sizeKey = [string]$payload.Length
            if (-not $packetSizes.ContainsKey($sizeKey)) { $packetSizes[$sizeKey] = 0 }
            $packetSizes[$sizeKey]++

            if ($payload.Length -gt 0 -and $payload[0] -eq [byte][char]'a') {
                $carInfoCount++
            }
            else {
                $otherCount++
            }

            if ($null -eq $firstPacketMs) { $firstPacketMs = $nowMs }
            if ($null -ne $previousPacketMs) {
                $interval = $nowMs - $previousPacketMs
                $intervalTotalMs += $interval
                $intervalCount++
                if ($interval -lt $minIntervalMs) { $minIntervalMs = $interval }
                if ($interval -gt $maxIntervalMs) { $maxIntervalMs = $interval }
            }
            $previousPacketMs = $nowMs
            $lastPacketMs = $nowMs
        }
        catch [System.Net.Sockets.SocketException] {
            if ($_.Exception.SocketErrorCode -ne [System.Net.Sockets.SocketError]::TimedOut) {
                throw
            }
        }
    }

    Write-Host ""
    Write-Host "[UDP CAPTURE SUMMARY]" -ForegroundColor Cyan
    Write-Host ("Capture duration: {0:N1} s" -f $captureClock.Elapsed.TotalSeconds)
    Write-Host ("Total UDP packets: {0}" -f $packetCount)
    Write-Host ("RTCarInfo packets (identifier 'a'): {0}" -f $carInfoCount)
    Write-Host ("Other packets: {0}" -f $otherCount)

    if ($packetSizes.Count -gt 0) {
        $sizeSummary = ($packetSizes.Keys | Sort-Object {[int]$_} | ForEach-Object { "{0} B x {1}" -f $_, $packetSizes[$_] }) -join "; "
        Write-Host ("Packet sizes: {0}" -f $sizeSummary)
    }

    if ($intervalCount -gt 0) {
        Write-Host ("Mean interval between received packets: {0:N2} ms" -f ($intervalTotalMs / $intervalCount))
        Write-Host ("Observed interval range: {0:N2} to {1:N2} ms" -f $minIntervalMs, $maxIntervalMs)
        if ($lastPacketMs -gt $firstPacketMs) {
            Write-Host ("Observed packet rate across first-to-last packet span: {0:N1} packets/s" -f (($packetCount - 1) / (($lastPacketMs - $firstPacketMs) / 1000.0)))
        }
    }
    elseif ($packetCount -eq 1) {
        Write-Host "Only one packet arrived; packet interval/rate cannot be estimated."
    }
    else {
        Write-Host "No telemetry packets arrived after subscription."
    }

    Write-Host ""
    Write-Host "No packet payloads were written to disk."
    Write-Host "Packet rate is measured at the receiver. It does not establish the simulator internal physics rate."
}
finally {
    if ($null -ne $udp) {
        if ($subscribed) {
            try {
                $dismissPacket = New-HandshakerPacket -OperationId 3
                [void]$udp.Send($dismissPacket, $dismissPacket.Length)
            }
            catch {
                Write-Host "Warning: could not send UDP dismiss packet during cleanup." -ForegroundColor Yellow
            }
        }
        $udp.Close()
        $udp.Dispose()
    }
}
