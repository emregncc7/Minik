param([ValidateRange(1,86400)][int]$Seconds = 64, [int]$TargetPid = 0)
$ErrorActionPreference = 'Stop'
if (!$TargetPid) { $TargetPid = (Get-Process Minik -ErrorAction Stop | Select-Object -First 1).Id }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class MinikStats {
    [StructLayout(LayoutKind.Sequential)]
    public struct Counters {
        public ulong Reads, Writes, Other, ReadBytes, WrittenBytes, OtherBytes;
    }
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool GetProcessIoCounters(IntPtr process, out Counters counts);
    [DllImport("user32.dll")]
    public static extern uint GetGuiResources(IntPtr process, uint kind);
    [DllImport("kernel32.dll")]
    public static extern uint GetActiveProcessorCount(ushort group);
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool K32GetProcessMemoryInfo(IntPtr process, [Out] ulong[] info, uint bytes);
}
'@
$proc = Get-Process -Id $TargetPid
function Read-MinikSample {
    $proc.Refresh()
    if ($proc.HasExited) { throw 'Process exited' }
    $counts = New-Object MinikStats+Counters
    if (![MinikStats]::GetProcessIoCounters($proc.Handle,[ref]$counts)) { throw 'IO counters failed' }
    # PROCESS_MEMORY_COUNTERS_EX2, x64. PrivateWorkingSetSize at offset 80.
    $memory = [uint64[]]::new(12)
    if (![MinikStats]::K32GetProcessMemoryInfo($proc.Handle,$memory,96)) { throw 'Memory counters failed' }
    [pscustomobject]@{
        CPUms = $proc.TotalProcessorTime.TotalMilliseconds
        WorkingKiB = $proc.WorkingSet64 / 1KB
        PrivateKiB = $proc.PrivateMemorySize64 / 1KB
        PrivateWorkingKiB = $memory[10] / 1KB
        Reads = $counts.Reads
        ReadBytes = $counts.ReadBytes
        OtherOps = $counts.Other
        Writes = $counts.Writes
        WrittenBytes = $counts.WrittenBytes
        GDI = [MinikStats]::GetGuiResources($proc.Handle,0)
        USER = [MinikStats]::GetGuiResources($proc.Handle,1)
    }
}
$first = Read-MinikSample
$timer = [Diagnostics.Stopwatch]::StartNew()
$rows = for ($i = 0; $i -lt $Seconds; $i++) {
    Start-Sleep -Milliseconds 1000
    Read-MinikSample
}
$elapsed = $timer.Elapsed.TotalSeconds
$last = @($rows)[-1]
$cores = [MinikStats]::GetActiveProcessorCount(65535)
$cpu = $last.CPUms - $first.CPUms
[pscustomobject]@{
    PID = $TargetPid
    Length = (Get-Item -LiteralPath $proc.Path).Length
    Seconds = [math]::Round($elapsed,3)
    LogicalCPUs = $cores
    CPUms = $cpu
    SystemPercent = [math]::Round($cpu / ($elapsed * 10 * $cores),6)
    CorePercent = [math]::Round($cpu / ($elapsed * 10),5)
    MeanWorkingKiB = [math]::Round(($rows | Measure-Object WorkingKiB -Average).Average)
    MaxWorkingKiB = ($rows | Measure-Object WorkingKiB -Maximum).Maximum
    MeanPrivateKiB = [math]::Round(($rows | Measure-Object PrivateKiB -Average).Average)
    WriteOps = $last.Writes - $first.Writes
    MeanPrivateWorkingKiB = ($rows | Measure-Object PrivateWorkingKiB -Average).Average
    ReadOps = $last.Reads - $first.Reads
    ReadBytes = $last.ReadBytes - $first.ReadBytes
    OtherOps = $last.OtherOps - $first.OtherOps
    WriteBytes = $last.WrittenBytes - $first.WrittenBytes
    Before = $first
    After = $last
} | ConvertTo-Json
