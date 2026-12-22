<div align="center">
  <img src="docs/icon.svg" width="92" alt="NeoLocalServer logo" />
  <h1>NeoLocalServer</h1>
  <p><strong>Precision local development server manager for Windows — 100% Pure Rust &amp; GPUI (Zero WebView2, Zero Node.js).</strong></p>
  <p>
    <a href="https://mr-shady.github.io/NeoLocalServer/"><strong>Live Bilingual Website (EN / فارسی)</strong></a> •
    <a href="https://github.com/mr-shady/NeoLocalServer/releases">Releases (v2.1.3)</a> •
    <a href="#feature-matrix">Features</a> •
    <a href="#quick-install">Quick Install</a> •
    <a href="#build-from-source">Build From Source</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/release-v2.1.3-2563eb?style=flat-square" alt="Release v2.1.3" />
    <img src="https://img.shields.io/badge/engine-100%25_Pure_Rust_%2B_GPUI-0f172a?style=flat-square" alt="Pure Rust + GPUI" />
    <img src="https://img.shields.io/badge/platform-Windows_x64-1e293b?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/setup-4.29_MB_NSIS-3b82f6?style=flat-square" alt="4.29 MB NSIS Setup" />
    <img src="https://img.shields.io/badge/WebView2_processes-0-10b981?style=flat-square" alt="Zero WebView2" />
    <img src="https://img.shields.io/badge/default_stack-Apache_%2B_MariaDB_%2B_PHP-f59e0b?style=flat-square" alt="Apache + MariaDB + PHP" />
    <img src="https://img.shields.io/badge/license-MIT-475569?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Why NeoLocalServer v2.0?

NeoLocalServer v2.0 is rebuilt from the ground up in **100% Pure Rust + GPUI** (Zed's GPU-accelerated DirectX UI framework). There is **no Electron, no Edge WebView2, no Node.js, and no browser subprocesses** — just a single native Windows executable wrapped in a **4.26 MB** NSIS setup installer.

Everything lives cleanly inside **`C:\NeoLocalServer`** (`bin/`, `www/`, `data/`, `etc/`, `backup/`) — combining the effortless local workflow of **Laragon** with GPU-rendered telemetry, official full-color brand icons, bulletproof shared-CA local HTTPS, built-in database & phpMyAdmin controls, Cloudflare Quick Tunnels, and zero-copy migration.

---

## Feature Matrix

| Area | What NeoLocalServer v2.1.3 Ships |
| --- | --- |
| **100% Pure Rust + GPUI Engine** | Hardware-accelerated DirectX UI (`gpui 0.2.2`), **0 WebView2 child processes**, bundled **Inter Variable** + **JetBrains Mono Variable** fonts, 53 cohesive **Lucide** vector icons + 15 native 2× Retina official brand SVGs (`resvg`), sticky modal footers, and **4.26 MB** compressed Windows Setup. |
| **Default Stack & Full Services** | Auto-starts ready-to-use **Apache 2.4** (`mod_php` TS & `mod_fcgid` NTS) + **MariaDB** (default) + multi-version **PHP**, plus **Nginx**, **MySQL**, **PostgreSQL**, **MongoDB**, **Redis**, **Memcached**, **Mailpit**, **Node.js**, and **Python**. |
| **Online Catalog & Smart Runtime Advisor** | First-Run Stack Setup Wizard (Laragon offline import or Online Catalog), multi-select batch installer with real **Cancel Download** support & `Installed ✓` badges, automatic `x64` / `VC++` / **TS vs NTS** advisor, and **1-Click Recommended PHP Config**. |
| **Bulletproof Local HTTPS & `.test` Domains** | Shared global Root CA (`neo-ca-v2.crt`, unique CN per installation, RFC 5480 ECDSA leaf certs, leaf-only wire PEM) trusted in Windows Root Store for Firefox, Chrome, and Edge — plus background `www/` watcher, inline Windows `hosts` editor, and Apache `sites-enabled/*.conf` VHost editor with `httpd -t` validation. |
| **Sites Manager & Built-in Localhost Portal** | Grid/List toggle with zero-overflow cards, vibrant **color-coded stack badges** (`WordPress`, `Laravel`, `DLE`, `Symfony`, `Drupal`, `Node`, `PHP`, `Static`), colored letter avatars, per-site PHP overrides, and upgraded built-in `www/index.php` localhost dashboard. |
| **Database Manager & phpMyAdmin** | Live MariaDB/MySQL schema browser, first-class **phpMyAdmin** management (`/phpmyadmin` toggle, version switcher, auto `config.inc.php`), 1-click **HeidiSQL / SQL CLI** launch, `.sql` snapshots & restore, and safe Create/Drop dialogs. |
| **Instant Public Internet Sharing** | Expose any local `.test` site to a temporary public HTTPS URL (`https://*.trycloudflare.com`) via **Cloudflare Quick Tunnel** (`cloudflared`) with 1-click install and a GPU-rendered scannable **QR code** — zero account required. |
| **One-Click Migration Wizard** | Migrate from **Laragon**, **WAMP**, or **XAMPP** using **Zero-Copy In-Place Link** (100% non-destructive) or **Safe Full Copy** with automatic `my.ini` `datadir` rewriting for sites, PHP builds, and databases. |
| **GPU Monitoring, Debug & Bug Tracker** | Live 1.5s GPU-rendered CPU/RAM sparklines (`gpui::canvas`), per-service PID/CPU/RAM/uptime table, TCP **Port Conflict Inspector** with Safe Kill, structured error logs with stack traces, `php -l` compatibility scanner, and per-site **Bug Tracker**. |
| **Seamless In-Place Updates & System Tray** | Custom NSIS installer targeting `C:\NeoLocalServer` that upgrades in place without uninstalling or touching `www/`, `bin/`, or `data/`. Includes a color-coded **Dynamic System Tray** beacon, full pro right-click menu, and **GitHub Auto-Updater**. |
| **Built-in MCP Server for AI Agents** | Native stdio MCP server (`neo-local-server.exe --mcp`, JSON-RPC 2.0 `2024-11-05`) exposing **17 tools** for Antigravity, Claude Desktop, Cursor, and VS Code — control services, switch PHP, query MariaDB, read error logs, manage `.test` sites, and log bugs directly from AI agents (**Settings → AI & MCP**). |
| **6 Studio Themes** | **Obsidian Cobalt**, **Graphite Amber**, **Nord Frost**, **Tokyo Indigo**, **Studio Light**, and **Alabaster Slate**. |

---

## Quick Install

1. Download `NeoLocalServer_2.1.3_x64-setup.exe` from [**GitHub Releases**](https://github.com/mr-shady/NeoLocalServer/releases).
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
   - Use the **First-Run Stack Setup Wizard** to import offline from `C:\laragon` or download Apache + MariaDB + PHP + phpMyAdmin online, **or**
   - Open the **Migration Wizard** to link an existing **Laragon**, **WAMP**, or **XAMPP** workspace in Zero-Copy mode.

> **Seamless Upgrades:** Running any newer setup over `C:\NeoLocalServer` updates only `neo-local-server.exe` & `uninstall.exe` without asking to uninstall first, keeping `www/`, `bin/`, `data/`, `etc/`, and `backup/` 100% intact.

---

## Build From Source

### Prerequisites
- **Rust** stable toolchain (`x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc`) — **no Node.js, no WebView2 SDK, no Visual Studio Build Tools required**!
- **NSIS (`makensis`)** (optional, for packaging the Windows installer)

### Commands
```powershell
cargo test
cargo build --release
makensis installer\setup.nsi
```

The standalone installer is written to `installer\NeoLocalServer_2.1.3_x64-setup.exe`.

---

## Architecture

- **100% Pure Rust (`src/`):**
  - `src/core/` — Config/Profiles, Runtime Discovery & Advisor, Service Lifecycle Manager, Local Root CA & SAN SSL (`rcgen`), Hosts & VHost Engine, MariaDB/MySQL Manager, Telemetry & Port Inspector, Structured Logs & Bug Tracker, Laragon/WAMP/XAMPP Migration, Cloudflare Quick Tunnel, GitHub Updater, Dynamic System Tray (`tray-icon`).
  - `src/ui/` — Hardware-accelerated **GPUI (`gpui 0.2.2`)** desktop UI with embedded full-color brand SVGs, bundled Inter + JetBrains Mono fonts, GPU canvas sparklines & QR codes, native file dialogs (`rfd`), and 6 Studio Themes.
- **Website (`docs/`):** Static bilingual (`EN` LTR / `فارسی` RTL) Dark/Light showcase with multi-plane 3D parallax deployed via GitHub Pages at [mr-shady.github.io/NeoLocalServer](https://mr-shady.github.io/NeoLocalServer/).

---

## Author & License

Developed by [Reza Nemati](https://reza-nemati.ir)  
<sub>توسعه داده شده توسط <a href="https://reza-nemati.ir">رضا نعمتی</a></sub>

Released under the **MIT License**.
