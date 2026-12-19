# Stages the 2 latest PHP versions, MariaDB, Apache, Nginx, Mailpit, Memcached, and phpMyAdmin
# into src-tauri/resources/bundle/ and builds a full offline Windows Setup (.exe) via Tauri NSIS.
param(
    [switch]$FromLocalLaragon,
    [string]$LaragonPath = "C:\laragon"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$BundleDir = Join-Path $RepoRoot "src-tauri\resources\bundle"
$BundleBin = Join-Path $BundleDir "bin"

if (Test-Path $BundleDir) { Remove-Item $BundleDir -Recurse -Force }
New-Item -ItemType Directory -Path $BundleBin -Force | Out-Null

function Copy-Folder($src, $dst) {
    if (Test-Path $src) {
        New-Item -ItemType Directory -Path (Split-Path $dst -Parent) -Force | Out-Null
        Copy-Item $src $dst -Recurse -Force
        Write-Host "Staged: $dst" -ForegroundColor Green
    }
}

if ($FromLocalLaragon -and (Test-Path "$LaragonPath\bin")) {
    Write-Host "Staging stack from local cache: $LaragonPath\bin" -ForegroundColor Cyan
    # 2 latest PHP versions
    $phpDirs = Get-ChildItem "$LaragonPath\bin\php" -Directory | Sort-Object Name -Descending | Select-Object -First 2
    foreach ($d in $phpDirs) { Copy-Folder $d.FullName "$BundleBin\php\$($d.Name)" }

    # Latest MariaDB
    $mariaDir = Get-ChildItem "$LaragonPath\bin\mysql" -Directory | Where-Object { $_.Name -like "mariadb*" } | Sort-Object Name -Descending | Select-Object -First 1
    if ($mariaDir) { Copy-Folder $mariaDir.FullName "$BundleBin\mysql\$($mariaDir.Name)" }

    # Latest Apache, Nginx, Mailpit, Memcached
    foreach ($cat in @("apache", "nginx", "mailpit", "memcached")) {
        $latest = Get-ChildItem "$LaragonPath\bin\$cat" -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
        if ($latest) { Copy-Folder $latest.FullName "$BundleBin\$cat\$($latest.Name)" }
    }

    # phpMyAdmin & mod_fcgid
    if (Test-Path "$LaragonPath\bin\phpmyadmin") { Copy-Folder "$LaragonPath\bin\phpmyadmin" "$BundleBin\phpmyadmin" }
    if (Test-Path "$LaragonPath\etc\apache2\modules\mod_fcgid.so") {
        New-Item -ItemType Directory -Path "$BundleDir\etc\apache2\modules" -Force | Out-Null
        Copy-Item "$LaragonPath\etc\apache2\modules\mod_fcgid.so" "$BundleDir\etc\apache2\modules\mod_fcgid.so" -Force
    }
} else {
    Write-Host "Downloading official latest stack (2x PHP + MariaDB + Nginx + Mailpit + phpMyAdmin)..." -ForegroundColor Cyan
    $tmp = Join-Path $env:TEMP "nls_bundle_dl"
    New-Item -ItemType Directory -Path $tmp -Force | Out-Null

    $items = @(
        @{ Cat = "php"; Name = "php-8.4.5-nts-Win32-vs17-x64"; Url = "https://windows.php.net/downloads/releases/archives/php-8.4.5-nts-Win32-vs17-x64.zip" },
        @{ Cat = "php"; Name = "php-8.3.16-Win32-vs16-x64"; Url = "https://windows.php.net/downloads/releases/archives/php-8.3.16-Win32-vs16-x64.zip" },
        @{ Cat = "mysql"; Name = "mariadb-11.4.5-winx64"; Url = "https://archive.mariadb.org/mariadb-11.4.5/winx64-packages/mariadb-11.4.5-winx64.zip" },
        @{ Cat = "nginx"; Name = "nginx-1.27.4"; Url = "https://nginx.org/download/nginx-1.27.4.zip" },
        @{ Cat = "mailpit"; Name = "1.22.3"; Url = "https://github.com/axllent/mailpit/releases/download/v1.22.3/mailpit-windows-amd64.zip" },
        @{ Cat = "phpmyadmin"; Name = ""; Url = "https://files.phpmyadmin.net/phpMyAdmin/5.2.2/phpMyAdmin-5.2.2-all-languages.zip" }
    )
    foreach ($it in $items) {
        $zip = Join-Path $tmp "$($it.Cat)-$($it.Name).zip"
        Write-Host "Downloading $($it.Url)..."
        Invoke-WebRequest -Uri $it.Url -OutFile $zip -UseBasicParsing
        $dest = if ($it.Name) { Join-Path "$BundleBin\$($it.Cat)" $it.Name } else { Join-Path $BundleBin $it.Cat }
        New-Item -ItemType Directory -Path $dest -Force | Out-Null
        Expand-Archive -Path $zip -DestinationPath $dest -Force
    }
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

# Temporarily register resources in tauri.conf.json for the bundled build
Set-Location $RepoRoot
Write-Host "Building full NSIS Setup installer..." -ForegroundColor Cyan
$confPath = Join-Path $RepoRoot "src-tauri\tauri.conf.json"
$origConf = Get-Content $confPath -Raw
$confObj = $origConf | ConvertFrom-Json
$confObj.bundle | Add-Member -NotePropertyName resources -NotePropertyValue @("resources/bundle") -Force
($confObj | ConvertTo-Json -Depth 10) | Set-Content $confPath -Encoding UTF8

try {
    npx tauri build --bundles nsis
} finally {
    Set-Content $confPath $origConf -Encoding UTF8
}

Write-Host "Done! Check src-tauri\target\release\bundle\nsis\" -ForegroundColor Green
