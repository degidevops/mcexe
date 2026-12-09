# ============================================================
# Real Execution Test - mcexe v0.3.0 (PowerShell)
# Prerequisite: RobloxPlayerBeta.exe must be running first!
# Usage: .\scripts\verify_execution.ps1 [-Debug]
# ============================================================
param(
    [switch]$Debug,
    [switch]$NoRobloxCheck
)

$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
$profileDir = if ($Debug) { "debug" } else { "release" }
$executor = Join-Path $repoRoot "target\$profileDir\roblox-executor.exe"
$apiUrl = "http://127.0.0.1:3000/execute"
$scriptBody = 'local h=Instance.new("TextLabel");h.Size=UDim2.new(0,150,0,60);h.Position=UDim2.new(0.5,-75,0.5,-30);h.BackgroundTransparency=1;h.TextColor3=Color3.fromRGB(48,255,79);h.Font=Enum.Font.GothamBold;h.Parent=game.Players.LocalPlayer.PlayerGui;print("mcexe v0.3.0 - EXECUTION VERIFIED")'
$logFile = Join-Path $env:TEMP "mcexe-executor.log"

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "  mcexe Real Execution Test (v0.3.0) - PowerShell" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host ""

if (-not (Test-Path $executor)) {
    Write-Host "[FAIL] Executor not found: $executor" -ForegroundColor Red
    Write-Host "       Build first: cargo build --release" -ForegroundColor Red
    exit 1
}

$roblox = Get-Process -Name "RobloxPlayerBeta" -ErrorAction SilentlyContinue
if ($roblox) {
    Write-Host "[OK]   RobloxPlayerBeta.exe detected ($($roblox.Count) process)" -ForegroundColor Green
} elseif (-not $NoRobloxCheck) {
    Write-Host "[WARN] RobloxPlayerBeta.exe not detected - executor may fail to attach." -ForegroundColor Yellow
    Write-Host "       Launch Roblox first, then re-run this script." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "[INFO] Starting executor (log: $logFile)..." -ForegroundColor Yellow
$proc = Start-Process -FilePath $executor -ArgumentList "--verbose","--no-stealth" -PassThru -RedirectStandardOutput $logFile -RedirectStandardError $logFile

Write-Host "[INFO] Waiting for API server (up to 30s)..." -ForegroundColor Yellow
$ready = $false
for ($i = 0; $i -lt 60; $i++) {
    if ($proc.HasExited) {
        Write-Host "[FAIL] Executor process died early (PID $($proc.Id)). See $logFile" -ForegroundColor Red
        Get-Content $logFile -ErrorAction SilentlyContinue | Select-Object -Last 20
        exit 1
    }
    try {
        $tc = Test-NetConnection -ComputerName "127.0.0.1" -Port 3000 -InformationLevel Quiet -WarningAction SilentlyContinue
        if ($tc) {
            $ready = $true
            Write-Host "[OK]   API server ready" -ForegroundColor Green
            break
        }
    } catch {
        $null
    }
    Start-Sleep -Milliseconds 500
}

if (-not $ready) {
    Write-Host "[FAIL] API server never became ready. See $logFile" -ForegroundColor Red
    Get-Content $logFile -ErrorAction SilentlyContinue | Select-Object -Last 20
    $proc.Kill()
    exit 1
}

Write-Host ""
Write-Host "[INFO] Executing GUI verification script..." -ForegroundColor Yellow
$response = ""
try {
    $body = @{ script = $scriptBody } | ConvertTo-Json -Compress
    $response = Invoke-RestMethod -Uri $apiUrl -Method Post -ContentType "application/json" -Body $body -TimeoutSec 35 -ErrorAction Stop
    $responseJson = $response | ConvertTo-Json -Compress
    Write-Host "[INFO] Response: $responseJson" -ForegroundColor Yellow
} catch {
    $response = "ERROR: $($_.Exception.Message)"
    Write-Host "[WARN] $response" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "[INFO] Waiting 8s for GUI to appear..." -ForegroundColor Yellow
Start-Sleep -Seconds 8

Write-Host ""
Write-Host "============================================================" -ForegroundColor Cyan
if ($response -and $response -notlike "ERROR*") {
    Write-Host "  Test completed - please visually verify in-game:" -ForegroundColor Green
    Write-Host "  - A green label should be floating at screen center" -ForegroundColor Green
    Write-Host '  - Console output shows: "mcexe v0.3.0 - EXECUTION VERIFIED"' -ForegroundColor Green
} else {
    Write-Host "  Response was empty/error - check $logFile for details" -ForegroundColor Yellow
}
Write-Host "============================================================" -ForegroundColor Cyan

# Cleanup: kill the executor we started
try { $proc.Kill() } catch {}
exit 0
