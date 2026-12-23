# Builds NeoLocalServer v2.1.7 (Pure Rust + GPUI) release binary + seamless NSIS setup installer.
# Optionally stages runtimes under C:\NeoLocalServer or installer/bundle when -FromLocalLaragon is set.
param(
    [switch]$FromLocalLaragon,
    [string]$LaragonPath = "C:\laragon"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

if (-not $env:GPUI_FXC_PATH -or -not (Test-Path $env:GPUI_FXC_PATH)) {
    $fxc = Get-Command fxc.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
    if (-not $fxc) {
        $kitsRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
        if (Test-Path $kitsRoot) {
            $fxc = Get-ChildItem $kitsRoot -Directory |
                Sort-Object Name -Descending |
                ForEach-Object { Join-Path $_.FullName "x64\fxc.exe" } |
                Where-Object { Test-Path $_ } |
                Select-Object -First 1
        }
    }
    if (-not $fxc) {
        $localTools = Join-Path $env:LOCALAPPDATA "NeoLocalServer-BuildTools\bin"
        if (Test-Path $localTools) {
            $fxc = Get-ChildItem $localTools -Directory |
                Sort-Object Name -Descending |
                ForEach-Object { Join-Path $_.FullName "x64\fxc.exe" } |
                Where-Object { Test-Path $_ } |
                Select-Object -First 1
        }
    }
    if ($fxc) {
        $env:GPUI_FXC_PATH = $fxc
        Write-Host "Using GPUI_FXC_PATH=$fxc" -ForegroundColor DarkCyan
    } else {
        Write-Warning "fxc.exe not found; cargo build --release will fail unless GPUI_FXC_PATH is set."
    }
}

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

Write-Host "Done! Installer generated at installer\NeoLocalServer_2.1.7_x64-setup.exe" -ForegroundColor Green
