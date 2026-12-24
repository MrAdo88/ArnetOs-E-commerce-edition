<#
.SYNOPSIS
    Laadt apps/mcp-server/.env, start de ArnetOS WhatsApp-webhook (arnet-agentd --webhook-only)
    en herstart de lokale Remote MCP-server op poort 8787 (zonder de lopende Cloudflare Tunnel te onderbreken).
#>
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$AppRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$RepoRoot = Resolve-Path (Join-Path $AppRoot "..\..")
$EnvFile = Join-Path $AppRoot ".env"
$AgentdExe = Join-Path $RepoRoot "runtime\target\debug\arnet-agentd.exe"

if (-not (Test-Path $EnvFile)) {
    throw "apps/mcp-server/.env niet gevonden. Kopieer eerst .env.example naar .env."
}

# Laad .env variabelen in dit proces (erft door naar gestarte achtergrondprocessen)
$envMap = @{}
Get-Content $EnvFile | Where-Object { $_ -match '^\s*[^#]\S+=' } | ForEach-Object {
    $k, $v = $_ -split '=', 2
    $key = $k.Trim()
    $val = $v.Trim()
    $envMap[$key] = $val
    [System.Environment]::SetEnvironmentVariable($key, $val, "Process")
}

$webhookPort = if ($envMap.ContainsKey("WHATSAPP_WEBHOOK_PORT") -and $envMap["WHATSAPP_WEBHOOK_PORT"]) { [int]$envMap["WHATSAPP_WEBHOOK_PORT"] } else { 8766 }
$mcpPort = if ($envMap.ContainsKey("MCP_PORT") -and $envMap["MCP_PORT"]) { [int]$envMap["MCP_PORT"] } else { 8787 }

if (-not (Test-Path $AgentdExe)) {
    Write-Host "[arnet-whatsapp] Bouwen van arnet-agentd..." -ForegroundColor Cyan
    cargo +stable-x86_64-pc-windows-gnu build --manifest-path (Join-Path $RepoRoot "runtime\Cargo.toml")
}

# Stop eventuele oude webhook-only arnet-agentd op dezelfde poort
Get-NetTCPConnection -LocalPort $webhookPort -State Listen -ErrorAction SilentlyContinue | ForEach-Object {
    $proc = Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue
    if ($proc -and $proc.Name -eq "arnet-agentd") {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300
    }
}

Write-Host "[arnet-whatsapp] Start ArnetOS WhatsApp-webhook op 127.0.0.1:$webhookPort ..." -ForegroundColor Cyan
$waProc = Start-Process -FilePath $AgentdExe -ArgumentList @("--whatsapp-webhook", "$webhookPort", "--webhook-only") -WorkingDirectory $RepoRoot -PassThru -WindowStyle Hidden

# Herstart MCP-server op poort 8787 zodat de nieuwste /webhooks/whatsapp proxy + .env actief zijn
Get-NetTCPConnection -LocalPort $mcpPort -State Listen -ErrorAction SilentlyContinue | ForEach-Object {
    $proc = Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue
    if ($proc -and $proc.Name -eq "node") {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300
    }
}

Write-Host "[arnet-mcp] Start Remote MCP + WhatsApp proxy op 127.0.0.1:$mcpPort ..." -ForegroundColor Cyan
$mcpProc = Start-Process -FilePath "node" -ArgumentList @("dist/index.js") -WorkingDirectory $AppRoot -PassThru -WindowStyle Hidden

Start-Sleep -Milliseconds 1200
$health = Invoke-RestMethod -Uri "http://127.0.0.1:$mcpPort/health" -TimeoutSec 3
Write-Host "[OK] MCP-server (PID $($mcpProc.Id)) en WhatsApp-webhook (PID $($waProc.Id)) draaien. DB verbonden: $($health.arnet_db_available)" -ForegroundColor Green
