<div align="center">
  <img src="docs/icon.svg" width="92" alt="NeoLocalServer logo" />
  <h1>NeoLocalServer</h1>
  <p><strong>Precision local development server manager for Windows — machined with Rust &amp; Tauri 2.</strong></p>
  <p>
    <a href="https://mr-shady.github.io/NeoLocalServer/"><strong>Live Bilingual Website (EN / فارسی)</strong></a> •
    <a href="https://github.com/mr-shady/NeoLocalServer/releases">Releases (v1.2.0)</a> •
    <a href="#feature-matrix">Features</a> •
    <a href="#quick-install">Quick Install</a> •
    <a href="#build-from-source">Build From Source</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/release-v1.2.0-2563eb?style=flat-square" alt="Release v1.2.0" />
    <img src="https://img.shields.io/badge/engine-Rust_%2B_Tauri_2-0f172a?style=flat-square" alt="Rust + Tauri 2" />
    <img src="https://img.shields.io/badge/platform-Windows_x64-1e293b?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/RAM-~38_MB-3b82f6?style=flat-square" alt="Low RAM ~38 MB" />
    <img src="https://img.shields.io/badge/default_stack-Apache_%2B_MariaDB_%2B_PHP-f59e0b?style=flat-square" alt="Apache + MariaDB + PHP" />
    <img src="https://img.shields.io/badge/license-MIT-475569?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Why NeoLocalServer?

NeoLocalServer brings together the effortless local workflow of **Laragon** and the modern native performance of **Rust + Tauri 2** in a lightweight Windows desktop workstation (`~6.8 MB` binary, `~38 MB` working set RAM).

Everything lives cleanly inside **`C:\NeoLocalServer`** (`bin/`, `www/`, `data/`, `etc/`, `backup/`) — with official runtime management, trusted local HTTPS, a modern localhost dashboard, built-in database & phpMyAdmin tools, instant public sharing via Cloudflare Quick Tunnels, and non-destructive migration from existing stacks.

---

## Feature Matrix

| Area | What NeoLocalServer v1.2.0 Ships |
| --- | --- |
| **Default Stack & Full Services** | Ready-to-run **Apache 2.4** (`mod_fcgid` NTS & `mod_php` TS) + **MariaDB** (default) + multi-version **PHP**, alongside **Nginx** (FastCGI), **MySQL**, **PostgreSQL**, **MongoDB**, **Redis**, **Memcached**, **Mailpit** (SMTP UI), **Node.js**, and **Python** with official vector service icons. |
| **Online Catalog & Smart Runtime Advisor** | First-Run Stack Setup Wizard, multi-select batch runtime installer (`Queued → Downloading → Extracting → Configuring → Ready`), automatic Windows `x64` / `VC++` detection with **TS vs NTS** recommendations, and **1-Click Recommended PHP Config** (`memory_limit`, uploads, OPcache, essential extensions). |
| **Zero-Config HTTPS & `.test` Domains** | Pure-Rust Local Root CA (`rcgen`) + SAN certificates (`localhost`, `127.0.0.1`, `*.test`), background `www/` folder watcher, 1-click Windows `hosts` editor, and per-site Apache `sites-enabled/*.conf` VHost editor with live `httpd -t` syntax validation and `.bak` backups. |
| **Built-in Localhost Dashboard (`www/index.php`)** | Clean built-in `http://localhost` workspace dashboard featuring instant live project search, runtime stat pills (`PHP`, `Apache/2.4`, memory limit, `64-bit`), Grid/List view toggle, and color-coded initial-letter project avatars. |
| **Database Manager & phpMyAdmin** | Live MariaDB/MySQL database browser, first-class **phpMyAdmin** management (`/phpmyadmin` alias toggle, version switcher, auto `config.inc.php`), 1-click launch in **HeidiSQL / SQL CLI**, `.sql` snapshots, and safe Create/Drop actions. |
| **Instant Public Internet Sharing** | Expose any local `.test` project to a temporary public HTTPS URL (`https://*.trycloudflare.com`) via **Cloudflare Quick Tunnel** (`cloudflared`) with an instant scannable **QR code** for mobile and client testing — **zero Cloudflare account required**. |
| **One-Click Migration Wizard** | Migrate effortlessly from **Laragon**, **WAMP**, or **XAMPP**. Choose **Zero-Copy In-Place Link** (leaves your original folder 100% untouched) or **Safe Full Copy** with automatic MariaDB/MySQL `my.ini` `datadir` rewriting for sites, PHP builds, and databases. |
| **Live Monitoring, Debug & Bug Tracker** | Real-time CPU/RAM/Disk sparklines, per-service PID/CPU/RAM/uptime table, listening TCP **Port Conflict Inspector** with Safe Kill, structured PHP/Apache/MySQL stack-trace parser, Xdebug controls, `php -l` compatibility scanner, and per-site **Bug Tracker** with 1-click log-to-ticket capture. |
| **Seamless In-Place Updates & System Tray** | Custom NSIS installer targeting `C:\NeoLocalServer` that upgrades core binaries **in-place without uninstalling** or touching `www/`, `bin/`, or `data/`. Includes a color-coded **Dynamic System Tray** beacon (Emerald / Amber / Slate / Red), full right-click menu, and **GitHub Auto-Updater** with in-app release notes. |
| **Studio Themes** | 6 curated palettes led by **Obsidian Cobalt** and **Graphite Amber**, plus Nord Frost, Tokyo Indigo, Studio Light, and Alabaster Slate. |

---

## Quick Install

1. Download the latest Windows Setup `.exe` from [**GitHub Releases**](https://github.com/mr-shady/NeoLocalServer/releases).
2. Run the NSIS installer — default workspace installs cleanly to **`C:\NeoLocalServer`**:
   ```text
   C:\NeoLocalServer\
   ├── bin\      # Apache, Nginx, PHP builds, MariaDB, MySQL, phpMyAdmin, cloudflared, Mailpit...
   ├── www\      # Your local projects + built-in localhost dashboard (index.php)
   ├── data\     # Database data directories (preserved across upgrades)
   ├── etc\      # Generated VHosts, SSL Root CA / SAN certs, service configs
   └── backup\   # Automatic .bak config backups & .sql snapshots
   ```
3. Launch **NeoLocalServer**:
   - Use the **First-Run Stack Setup Wizard** to download the recommended Apache + MariaDB + PHP + phpMyAdmin stack, **or**
   - Open the **Migration Wizard** to link an existing **Laragon**, **WAMP**, or **XAMPP** setup in Zero-Copy mode.
4. Click **Start All** and open **`http://localhost`** in one click.

> **Seamless Upgrades:** When a new release ships, either accept the in-app **GitHub Auto-Updater** prompt or run the new NSIS setup directly over `C:\NeoLocalServer`. Binaries update in place while `www/`, `bin/`, and `data/` remain completely intact.

---

## Build From Source

### Prerequisites
- **Rust** (stable toolchain)
- **Node.js 20+**
- **WebView2 Runtime** (pre-installed on Windows 10/11)

### Build Commands
```powershell
npm install
npm run build
cd src-tauri; cargo test --lib; cd ..
npx tauri build --bundles nsis
```

### Build Full Bundled Setup Installer (2x PHP + MariaDB + Apache + Nginx + Mailpit + phpMyAdmin)
```powershell
# Download latest official runtimes and build the full NSIS setup:
.\scripts\build-full-setup.ps1

# Or stage quickly from an existing local Laragon bin/ cache:
.\scripts\build-full-setup.ps1 -FromLocalLaragon
```

The generated NSIS setup installer is written to `src-tauri/target/release/bundle/nsis/`.

---

## Architecture

- **Native Core (`src-tauri/src/`):** Pure Rust + Tauri 2 (`tokio`, `sysinfo`, `rcgen`, `reqwest` with `rustls-tls`, `zip`, `regex`, `walkdir`, `chrono`).
- **Desktop UI (`src/`):** React 19, TypeScript, Vite, Tailwind CSS v4, Lucide icons, `qrcode`.
- **Website (`docs/`):** Static bilingual (`EN` LTR / `فارسی` RTL) Dark/Light showcase with multi-plane 3D parallax deployed via GitHub Pages at [mr-shady.github.io/NeoLocalServer](https://mr-shady.github.io/NeoLocalServer/).

---

## Author & License

Developed by [Reza Nemati](https://reza-nemati.ir)  
<sub>توسعه داده شده توسط <a href="https://reza-nemati.ir">رضا نعمتی</a></sub>

Released under the **MIT License**.
