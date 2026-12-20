# Builds NeoLocalServer v2.0.6 (Pure Rust + GPUI) release binary + seamless NSIS setup installer.
# Optionally stages runtimes under C:\NeoLocalServer or installer/bundle when -FromLocalLaragon is set.
param(
    [switch]$FromLocalLaragon,
    [string]$LaragonPath = "C:\laragon"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

Write-Host "Running unit tests..." -ForegroundColor Cyan
cargo test

Write-Host "Building Pure Rust + GPUI release executable..." -ForegroundColor Cyan
cargo build --release

$makensis = Get-Command makensis -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $makensis) {
    $fallback = Join-Path $env:LOCALAPPDATA "tauri\NSIS-3.13\makensis.exe"
    if (Test-Path $fallback) { $makensis = $fallback }
}
if (-not $makensis) {
    throw "makensis.exe not found. Install NSIS or add makensis to PATH."
}

Write-Host "Building seamless in-place NSIS installer..." -ForegroundColor Cyan
& $makensis "installer\setup.nsi"

Write-Host "Done! Installer generated at installer\NeoLocalServer_2.0.6_x64-setup.exe" -ForegroundColor Green
