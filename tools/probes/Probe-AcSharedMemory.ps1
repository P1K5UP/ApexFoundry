# ApexFoundry M1 diagnostic probe
# Checks whether the original Assetto Corsa shared-memory objects can be opened.
# This probe is read-only: it does not read or modify telemetry contents.
# Run while Assetto Corsa (2014) is actively in a driving session.

$ErrorActionPreference = "Stop"

if (-not ("ApexFoundry.AcSharedMemoryProbe" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

namespace ApexFoundry {
    public static class AcSharedMemoryProbe {
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        public static extern IntPtr OpenFileMapping(
            uint dwDesiredAccess,
            bool bInheritHandle,
            string lpName
        );

        [DllImport("kernel32.dll", SetLastError = true)]
        public static extern bool CloseHandle(IntPtr hObject);
    }
}
"@
}

$maps = @(
    "Local\acpmf_physics",
    "Local\acpmf_graphics",
    "Local\acpmf_static"
)

Write-Host "ApexFoundry AC2014 shared-memory availability probe"
Write-Host "Read-only check; no telemetry values are read or changed."
Write-Host ""

$failed = $false

foreach ($name in $maps) {
    # FILE_MAP_READ = 0x0004. We only request read access.
    $handle = [ApexFoundry.AcSharedMemoryProbe]::OpenFileMapping(
        0x0004,
        $false,
        $name
    )

    if ($handle -ne [IntPtr]::Zero) {
        [void][ApexFoundry.AcSharedMemoryProbe]::CloseHandle($handle)
        Write-Host "[AVAILABLE] $name"
    }
    else {
        $errorCode = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
        $failed = $true
        Write-Host "[NOT AVAILABLE] $name (Windows error $errorCode)"
    }
}

Write-Host ""
if ($failed) {
    Write-Host "At least one mapping could not be opened. This is not yet proof that the interface is unsupported."
    Write-Host "Confirm AC is in an active driving session, then share the output for diagnosis."
}
else {
    Write-Host "All three mappings are accessible. This confirms object availability only, not structure correctness or data quality."
}
