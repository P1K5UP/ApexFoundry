# ApexFoundry M1 diagnostic probe
# Reads a small, documented subset of original Assetto Corsa shared memory.
# Read-only: opens mappings with FILE_MAP_READ and never writes to them.
# Run while AC2014 is in an active driving session.

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcSharedMemoryReader" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

namespace ApexFoundry {
    public static class AcSharedMemoryReader {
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

function Read-AcMapping([string]$Name, [int]$Bytes = 256) {
    $mapping = [ApexFoundry.AcSharedMemoryReader]::OpenFileMapping(
        0x0004, $false, $Name) # FILE_MAP_READ
    if ($mapping -eq [IntPtr]::Zero) {
        $code = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
        throw "Cannot open $Name (Windows error $code)"
    }

    $view = [IntPtr]::Zero
    try {
        $view = [ApexFoundry.AcSharedMemoryReader]::MapViewOfFile(
            $mapping, 0x0004, 0, 0, [UIntPtr]::new([uint64]$Bytes))
        if ($view -eq [IntPtr]::Zero) {
            $code = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
            throw "Cannot map read-only view of $Name (Windows error $code)"
        }
        $buffer = New-Object byte[] $Bytes
        [Runtime.InteropServices.Marshal]::Copy($view, $buffer, 0, $Bytes)
        return ,$buffer
    }
    finally {
        if ($view -ne [IntPtr]::Zero) {
            [void][ApexFoundry.AcSharedMemoryReader]::UnmapViewOfFile($view)
        }
        [void][ApexFoundry.AcSharedMemoryReader]::CloseHandle($mapping)
    }
}

function Read-WideString([byte[]]$Buffer, [int]$Offset, [int]$CharCount) {
    $value = [Text.Encoding]::Unicode.GetString($Buffer, $Offset, $CharCount * 2)
    return $value.Trim([char]0).Trim()
}

Write-Host "ApexFoundry AC2014 shared-memory read-only snapshot"
Write-Host "Only selected header/telemetry fields are read; no data is written."
Write-Host ""

try {
    $physics = Read-AcMapping "Local\acpmf_physics" 64
    $graphics = Read-AcMapping "Local\acpmf_graphics" 192
    $static = Read-AcMapping "Local\acpmf_static" 256

    Write-Host "[PHYSICS]"
    Write-Host ("packetId: {0}" -f [BitConverter]::ToInt32($physics, 0))
    Write-Host ("throttle: {0}" -f [BitConverter]::ToSingle($physics, 4))
    Write-Host ("brake: {0}" -f [BitConverter]::ToSingle($physics, 8))
    Write-Host ("fuel: {0}" -f [BitConverter]::ToSingle($physics, 12))
    Write-Host ("gearRaw: {0}" -f [BitConverter]::ToInt32($physics, 16))
    Write-Host ("rpm: {0}" -f [BitConverter]::ToInt32($physics, 20))
    Write-Host ("speedKmh: {0}" -f [BitConverter]::ToSingle($physics, 28))
    Write-Host ""

    Write-Host "[GRAPHICS]"
    Write-Host ("packetId: {0}" -f [BitConverter]::ToInt32($graphics, 0))
    Write-Host ("statusRaw: {0}" -f [BitConverter]::ToInt32($graphics, 4))
    Write-Host ("sessionRaw: {0}" -f [BitConverter]::ToInt32($graphics, 8))
    Write-Host ("currentTime: {0}" -f (Read-WideString $graphics 12 15))
    Write-Host ("completedLaps: {0}" -f [BitConverter]::ToInt32($graphics, 132))
    Write-Host ("currentSectorIndex: {0}" -f [BitConverter]::ToInt32($graphics, 164))
    Write-Host ""

    Write-Host "[STATIC]"
    Write-Host ("sharedMemoryVersion: {0}" -f (Read-WideString $static 0 15))
    Write-Host ("assettoCorsaVersion: {0}" -f (Read-WideString $static 30 15))
    Write-Host ("numberOfSessions: {0}" -f [BitConverter]::ToInt32($static, 60))
    Write-Host ("numCars: {0}" -f [BitConverter]::ToInt32($static, 64))
    Write-Host ("carModel: {0}" -f (Read-WideString $static 68 33))
    Write-Host ("track: {0}" -f (Read-WideString $static 134 33))
    Write-Host ""
    Write-Host "Snapshot complete. Values are preliminary and require cross-checking against live simulator states."
}
catch {
    Write-Error $_
    Write-Host "No shared-memory contents were modified."
    exit 1
}
