<#
.SYNOPSIS
    Start de ArnetOS Remote MCP-server en publiceer deze via Cloudflare Tunnel (cloudflared) op HTTPS.

.DESCRIPTION
    Ondersteunt twee standen:
    - Named (aanbevolen voor vaste Gemini/Claude/ChatGPT koppelingen):
      Gebruikt cloudflared.config.yml op een vast https://-domein.
    - Quick (snel testen zonder Cloudflare-account):
      Start een tijdelijke https://<random>.trycloudflare.com tunnel.

.EXAMPLE
    .\scripts\start-tunnel.ps1 -Mode quick
    .\scripts\start-tunnel.ps1 -Mode named -ConfigPath .\cloudflared.config.yml
    .\scripts\start-tunnel.ps1 -Mode named -TunnelOnly
#>
[CmdletBinding()]
param(
    [ValidateSet("quick", "named")]
    [string]$Mode = "quick",

    [string]$ConfigPath = "",

    [int]$Port = 0,

    [switch]$TunnelOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$AppRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$EnvFile = Join-Path $AppRoot ".env"

# Lees MCP_PORT uit .env indien niet meegegeven
if ($Port -le 0) {
    $Port = 8787
    if (Test-Path $EnvFile) {
        $match = Select-String -Path $EnvFile -Pattern '^\s*MCP_PORT\s*=\s*(\d+)' | Select-Object -First 1
        if ($match) {
            $Port = [int]$match.Matches[0].Groups[1].Value
        }
    }
}

$cloudflaredExe = Get-Command cloudflared -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $cloudflaredExe) {
    $cloudflaredExe = @(
        "C:\Program Files (x86)\cloudflared\cloudflared.exe",
        "C:\Program Files\cloudflared\cloudflared.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $cloudflaredExe) {
    Write-Host ""
    Write-Host "cloudflared is nog niet geinstalleerd." -ForegroundColor Yellow
    Write-Host "Installeer gratis op Windows met PowerShell:" -ForegroundColor Cyan
    Write-Host "  winget install --id Cloudflare.cloudflared" -ForegroundColor White
    Write-Host ""
    exit 1
}

$serverProc = $null
try {
    if (-not $TunnelOnly) {
        $distEntry = Join-Path $AppRoot "dist\index.js"
        if (-not (Test-Path $distEntry)) {
            Write-Host "[arnet-mcp] Bouwen van TypeScript server..." -ForegroundColor Cyan
            Push-Location $AppRoot
            try {
                npm run build
            } finally {
                Pop-Location
            }
        }

        Write-Host "[arnet-mcp] Start lokale MCP-server op http://127.0.0.1:$Port ..." -ForegroundColor Cyan
        $serverProc = Start-Process -FilePath "node" -ArgumentList @($distEntry) -WorkingDirectory $AppRoot -PassThru -NoNewWindow

        # Wacht kort tot /health bereikbaar is
        $ready = $false
        for ($i = 0; $i -lt 20; $i++) {
            Start-Sleep -Milliseconds 300
            try {
                $resp = Invoke-RestMethod -Uri "http://127.0.0.1:$Port/health" -TimeoutSec 2
                if ($resp.ok -eq $true) {
                    $ready = $true
                    break
                }
            } catch {
                # nog aan het opstarten
            }
        }
        if (-not $ready) {
            throw "De lokale ArnetOS MCP-server reageerde niet op http://127.0.0.1:$Port/health"
        }
        Write-Host "[arnet-mcp] Lokale server is actief en gezond (/health OK)." -ForegroundColor Green
    }

    if ($Mode -eq "named") {
        if (-not $ConfigPath) {
            $ConfigPath = Join-Path $AppRoot "cloudflared.config.yml"
        }
        if (-not (Test-Path $ConfigPath)) {
            throw "Configuratiebestand niet gevonden: $ConfigPath. Kopieer cloudflared.config.yml.example naar cloudflared.config.yml."
        }
        Write-Host "[cloudflared] Start vaste tunnel via $ConfigPath ..." -ForegroundColor Cyan
        & $cloudflaredExe tunnel --config $ConfigPath run
    } else {
        Write-Host ""
        Write-Host "[cloudflared] Start tijdelijke Quick Tunnel naar http://127.0.0.1:$Port ..." -ForegroundColor Cyan
        Write-Host "TIP: Zet na het verschijnen van de https://*.trycloudflare.com URL die exacte URL in PUBLIC_BASE_URL in .env en herstart de MCP-server zodat OAuth-metadata exact overeenkomt." -ForegroundColor Yellow
        Write-Host ""
        & $cloudflaredExe tunnel --url "http://127.0.0.1:$Port"
    }
} finally {
    if ($serverProc -and -not $serverProc.HasExited) {
        Write-Host "[arnet-mcp] Stop lokale MCP-server..." -ForegroundColor Yellow
        Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue
    }
}
