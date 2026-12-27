<#
.SYNOPSIS
    Démarre l'environnement de développement Motion Studio (Runtime Rust + Portail Vite).

.PARAMETER Only
    Sous-ensemble de services à lancer : runtime, portail.

.PARAMETER SkipRuntimeWait
    N'attend pas que le runtime Rust écoute sur le port 4789 avant de lancer le portail.

.PARAMETER RuntimeTimeoutSec
    Délai maximum (en secondes) d'attente du démarrage du runtime. Défaut : 60.

.PARAMETER DryRun
    Vérifie les prérequis et affiche le plan sans ouvrir de terminaux.

.PARAMETER Detach
    Rend la main immédiatement sans attendre Ctrl+C.
#>
[CmdletBinding()]
param(
    [ValidateSet('runtime', 'portail')]
    [string[]]$Only,

    [switch]$SkipRuntimeWait,

    [ValidateRange(1, 300)]
    [int]$RuntimeTimeoutSec = 60,

    [switch]$DryRun,

    [switch]$Detach
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$RootDir = Split-Path -Parent $PSScriptRoot

$Services = @(
    [PSCustomObject]@{
        Key     = 'runtime'
        Name    = 'Motion Studio Runtime (Rust API)'
        Dir     = $RootDir
        Command = 'cargo run -j 2 -p ms-runtime -- --headless'
        Port    = 4789
        Url     = 'http://127.0.0.1:4789/api/health'
    }
    [PSCustomObject]@{
        Key     = 'portail'
        Name    = 'Motion Studio Portail (Vite)'
        Dir     = Join-Path $RootDir 'portail'
        Command = 'npm run dev'
        Port    = 4790
        Url     = 'http://127.0.0.1:4790'
    }
)

function Write-Info([string]$m) { Write-Host "  [INFO] $m" -ForegroundColor Gray }
function Write-Ok([string]$m)   { Write-Host "  [OK]   $m" -ForegroundColor Green }
function Write-Warn([string]$m) { Write-Host "  [WARN] $m" -ForegroundColor Yellow }
function Write-Err([string]$m)  { Write-Host "  [ERR]  $m" -ForegroundColor Red }

function Test-PortOpen {
    param([int]$Port, [string]$HostName = '127.0.0.1', [int]$TimeoutMs = 250)
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $async = $client.BeginConnect($HostName, $Port, $null, $null)
        if ($async.AsyncWaitHandle.WaitOne($TimeoutMs, $false)) {
            try { $client.EndConnect($async); return $true } catch { return $false }
        }
        return $false
    } catch { return $false } finally { $client.Dispose() }
}

function Wait-ForPort {
    param([int]$Port, [int]$TimeoutSec)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    Write-Info "Attente du runtime Rust sur 127.0.0.1:$Port (max ${TimeoutSec}s)..."
    while ((Get-Date) -lt $deadline) {
        if (Test-PortOpen -Port $Port) {
            Write-Ok "Runtime Rust prêt sur le port $Port."
            return $true
        }
        Start-Sleep -Milliseconds 500
    }
    Write-Warn "Délai dépassé (${TimeoutSec}s) sur le port $Port."
    return $false
}

Write-Host "`n================================================================" -ForegroundColor Cyan
Write-Host "  MOTION STUDIO - Environnement de développement local" -ForegroundColor Cyan
Write-Host "================================================================" -ForegroundColor Cyan

foreach ($tool in @('cargo', 'node', 'npm', 'ffmpeg')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Write-Err "Outil requis manquant dans le PATH : $tool"
        exit 1
    }
}
Write-Ok 'Prérequis vérifiés (cargo, node, npm, ffmpeg).'

$selected = $Services
if ($Only -and $Only.Count -gt 0) {
    $selected = @($selected | Where-Object { $Only -contains $_.Key })
}

$shellExe = if (Get-Command 'pwsh.exe' -ErrorAction SilentlyContinue) { 'pwsh.exe' } else { 'powershell.exe' }
$started = New-Object System.Collections.Generic.List[object]

foreach ($svc in $selected) {
    if (Test-PortOpen -Port $svc.Port) {
        Write-Warn "$($svc.Name) : port $($svc.Port) déjà utilisé, ignoré."
        continue
    }
    if ($DryRun) {
        Write-Info "[DRY-RUN] $($svc.Name) | $($svc.Dir) | $($svc.Command)"
        continue
    }

    $cmd = "`$Host.UI.RawUI.WindowTitle = '$($svc.Name)'; $($svc.Command)"
    $proc = Start-Process -FilePath $shellExe -WorkingDirectory $svc.Dir -ArgumentList @('-NoExit', '-Command', $cmd) -PassThru
    Write-Ok "$($svc.Name) lancé (PID $($proc.Id)) -> $($svc.Url)"
    $started.Add([PSCustomObject]@{ Name = $svc.Name; Pid = $proc.Id })

    if ($svc.Key -eq 'runtime' -and -not $SkipRuntimeWait) {
        $null = Wait-ForPort -Port $svc.Port -TimeoutSec $RuntimeTimeoutSec
    }
}

if (-not $DryRun -and -not $Detach -and $started.Count -gt 0) {
    Write-Host "`nAppuyez sur [Ctrl+C] pour fermer proprement tous les terminaux lancés." -ForegroundColor Yellow
    try {
        while ($true) {
            $alive = @($started | Where-Object { Get-Process -Id $_.Pid -ErrorAction SilentlyContinue })
            if ($alive.Count -eq 0) { break }
            Start-Sleep -Milliseconds 400
        }
    } finally {
        foreach ($s in $started) {
            & taskkill.exe /PID $s.Pid /T /F 2>$null | Out-Null
            Write-Ok "$($s.Name) (PID $($s.Pid)) fermé."
        }
    }
}
