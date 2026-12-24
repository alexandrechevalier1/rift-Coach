<#
Mesure la RAM et le CPU de Rift Coach, WebView comprise, une fois par seconde.
Exemple : .\measure.ps1 -Minutes 10
#>
param(
    [double]$Minutes = 10,
    [string]$ProcessName = 'coach-desktop',
    [string]$OutputFolder = (Join-Path $PSScriptRoot 'results')
)

$ErrorActionPreference = 'Stop'
$culture = [Globalization.CultureInfo]::InvariantCulture

# Plafonds de docs/spec.md (section 3).
$ramLimitMb = 250
$cpuLimitPercent = 2

$root = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)
if ($root.Count -ne 1) {
    throw "Il faut exactement un processus '$ProcessName' lancé (trouvé : $($root.Count))."
}
$rootId = $root[0].Id

# L'app et tous ses descendants (les processus WebView2 sont ses enfants).
function Get-AppProcessId {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
    $ids = [Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($rootId)
    do {
        $before = $ids.Count
        foreach ($item in $all) {
            if ($ids.Contains([int]$item.ParentProcessId)) { [void]$ids.Add([int]$item.ProcessId) }
        }
    } while ($ids.Count -gt $before)
    return $ids
}

function Get-Summary([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $p95 = $sorted[[Math]::Max(0, [Math]::Ceiling($sorted.Count * 0.95) - 1)]
    $average = ($Values | Measure-Object -Average).Average
    [pscustomobject]@{ Average = $average; P95 = $p95; Max = $sorted[-1] }
}

$samples = [Collections.Generic.List[object]]::new()
$previousCpu = @{}
$cores = [Environment]::ProcessorCount
$watch = [Diagnostics.Stopwatch]::StartNew()
$previousTime = 0.0
$ids = Get-AppProcessId
$tick = 0

Write-Host "Mesure pendant $Minutes min. Ne ferme pas l'application."
while ($watch.Elapsed.TotalMinutes -lt $Minutes) {
    # La liste des processus change peu : on ne la relit que toutes les 5 s.
    if ($tick % 5 -eq 0) {
        $ids = Get-AppProcessId
        # Mémoire propre à chaque processus : la colonne « Mémoire » du Gestionnaire des tâches.
        $counters = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess, WorkingSetPrivate |
            Where-Object { $ids.Contains([int]$_.IDProcess) }
        $privateWorkingSet = ($counters | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
    }
    $tick++

    $processes = @(Get-Process -Id @($ids) -ErrorAction SilentlyContinue)
    if ($processes.Id -notcontains $rootId) { Write-Warning "L'application s'est arrêtée."; break }

    $now = $watch.Elapsed.TotalSeconds
    $cpuSeconds = 0.0
    $currentCpu = @{}
    foreach ($process in $processes) {
        $total = $process.TotalProcessorTime.TotalSeconds
        $currentCpu[$process.Id] = $total
        # Un processus apparu depuis le dernier relevé compte en entier.
        $cpuSeconds += $total - [double]$previousCpu[$process.Id]
    }
    if ($tick -gt 1) {
        $samples.Add([pscustomobject]@{
            Seconds      = [Math]::Round($now, 1)
            Processes    = $processes.Count
            WorkingSetMb = [Math]::Round(($processes | Measure-Object WorkingSet64 -Sum).Sum / 1MB, 1)
            PrivateWsMb  = [Math]::Round($privateWorkingSet, 1)
            PrivateMb    = [Math]::Round(($processes | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB, 1)
            CpuPercent   = [Math]::Round(100 * $cpuSeconds / (($now - $previousTime) * $cores), 3)
        })
    }
    $previousCpu = $currentCpu
    $previousTime = $now
    Start-Sleep -Milliseconds ([Math]::Max(0, 1000 - ($watch.Elapsed.TotalSeconds - $now) * 1000))
}

if ($samples.Count -eq 0) { throw 'Aucune mesure : augmente la durée.' }

New-Item -ItemType Directory -Force $OutputFolder | Out-Null
$csv = Join-Path $OutputFolder ("windows-{0:yyyyMMdd-HHmmss}.csv" -f (Get-Date))
$lines = @('Seconds,Processes,WorkingSetMb,PrivateWsMb,PrivateMb,CpuPercent')
foreach ($s in $samples) {
    $lines += [string]::Format($culture, '{0},{1},{2},{3},{4},{5}', $s.Seconds, $s.Processes, $s.WorkingSetMb, $s.PrivateWsMb, $s.PrivateMb, $s.CpuPercent)
}
Set-Content -Path $csv -Value $lines -Encoding utf8

$workingSet = Get-Summary $samples.WorkingSetMb
$privateWs = Get-Summary $samples.PrivateWsMb
$private = Get-Summary $samples.PrivateMb
$cpu = Get-Summary $samples.CpuPercent
$rows = @(
    # « Totale » compte plusieurs fois la mémoire partagée entre les processus,
    # « propre » ne la compte pas du tout. La réalité est entre les deux.
    [pscustomobject]@{ Mesure = 'RAM totale (Mo)'; Moyenne = $workingSet.Average; P95 = $workingSet.P95; Max = $workingSet.Max; Plafond = $ramLimitMb; Verdict = $(if ($workingSet.Max -le $ramLimitMb) { 'OK' } else { 'DÉPASSÉ' }) }
    [pscustomobject]@{ Mesure = 'RAM propre (Mo)'; Moyenne = $privateWs.Average; P95 = $privateWs.P95; Max = $privateWs.Max; Plafond = $ramLimitMb; Verdict = $(if ($privateWs.Max -le $ramLimitMb) { 'OK' } else { 'DÉPASSÉ' }) }
    [pscustomobject]@{ Mesure = 'RAM réservée (Mo)'; Moyenne = $private.Average; P95 = $private.P95; Max = $private.Max; Plafond = ''; Verdict = '(info)' }
    [pscustomobject]@{ Mesure = 'CPU (% machine)'; Moyenne = $cpu.Average; P95 = $cpu.P95; Max = $cpu.Max; Plafond = "$cpuLimitPercent en moyenne"; Verdict = $(if ($cpu.Average -le $cpuLimitPercent) { 'OK' } else { 'DÉPASSÉ' }) }
)
$rows | Format-Table Mesure, @{ n = 'Moyenne'; e = { '{0:N2}' -f $_.Moyenne } }, @{ n = 'P95'; e = { '{0:N2}' -f $_.P95 } }, @{ n = 'Max'; e = { '{0:N2}' -f $_.Max } }, Plafond, Verdict -AutoSize | Out-String | Write-Host
Write-Host "$($samples.Count) relevés dans $csv"
