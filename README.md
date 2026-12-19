<div align="center">
  <img src="docs/icon.svg" width="92" alt="NeoLocalServer logo" />
  <h1>NeoLocalServer</h1>
  <p><strong>A blazing-fast, low-memory local development server manager for Windows — built with Rust &amp; Tauri 2.</strong></p>
  <p>
    <a href="https://mr-shady.github.io/NeoLocalServer/">Website</a> •
    <a href="https://github.com/mr-shady/NeoLocalServer/releases">Releases</a> •
    <a href="#features">Features</a> •
    <a href="#migration">Migrate from Laragon / WAMP / XAMPP</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/built_with-Rust_%2B_Tauri_2-10b981?style=flat-square" alt="Rust + Tauri 2" />
    <img src="https://img.shields.io/badge/platform-Windows_x64-0d9488?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/RAM-~38MB-34d399?style=flat-square" alt="Low RAM" />
    <img src="https://img.shields.io/badge/default_DB-MariaDB-f59e0b?style=flat-square" alt="MariaDB" />
  </p>
</div>

---

## Why NeoLocalServer?

NeoLocalServer combines the simplicity of **Laragon** with the modern power of **OpenLocalServer (OLS)** — in a tiny native **Rust** desktop app (`~6.8 MB` binary, `~38 MB` working set RAM) that keeps your local dev environment fast, clean, and under control.

Default workspace: **`C:\NeoLocalServer`** (`bin/`, `www/`, `data/`, `etc/`, `backup/`).

## Features

- **Full Local Stack Control** — Manage **Apache** (`mod_php` TS & `mod_fcgid` NTS), **Nginx** (FastCGI), **MariaDB** (default!), **MySQL**, **Redis**, **Memcached**, **Mailpit**, **PostgreSQL**, and **MongoDB**.
- **Automatic `.test` Domains & Trusted HTTPS** — Built-in pure-Rust Root CA (`rcgen`) + SAN certificates covering `localhost`, `127.0.0.1`, `*.test`, and all your projects.
- **Live `www/` Watcher** — Automatically detects new project folders, regenerates virtual hosts & SSL certificates, and syncs Windows `hosts` in the background.
- **1-Click Hosts & Apache VHosts Editors** — Edit Windows `hosts` or inspect/edit every `sites-enabled/*.conf` file with automatic `.bak` backups and live `httpd -t` validation.
- **Laragon / WAMP / XAMPP Migration Wizard** — Link directly in **Zero-Copy mode** (never mutating `C:\laragon`) or perform a **Safe Copy** with automatic `my.ini` `datadir` rewriting and MariaDB defaults.
- **Smart Runtime Manager** — System-aware recommendations (x64, VC++ runtime, TS vs NTS), direct links to official download sites, online catalog downloads, local ZIP extraction, and extracted folder import.
- **Real-Time Server Monitoring** — Live CPU/RAM/Disk sparklines, per-service PID/CPU/RAM/uptime breakdown, and listening TCP port conflict inspector with safe Kill PID.
- **Debug Center & Per-Site Bug Tracker** — Structured PHP/Apache/Nginx/MySQL log parser with expandable stack traces, PHP extensions & `php.ini` editor, Xdebug controls, `php -l` compatibility scanner, and 1-click log-to-bug ticket capture.
- **Mobile Preview via QR Code** — Scan any site's QR code to open it immediately on your phone over LAN.
- **6 Curated Themes** — Obsidian, Midnight Emerald, Nord Frost, Tokyo Night, Clean Light, and Warm Paper.

## Built-in Localhost Dashboard

Every new `C:\NeoLocalServer\www\` workspace includes a ready-to-use `index.php` that lists your local projects as clickable `.test` links alongside your active PHP version, server software, and memory limit.

## Build From Source

### Prerequisites
- Rust (stable)
- Node.js 20+
- WebView2 runtime (built into Windows 10/11)

### Commands
```bash
npm install
npm run build
cd src-tauri && cargo test --lib
npx tauri build --bundles nsis
```

### Build Full Bundled Setup Installer (2x PHP + MariaDB + Apache + Nginx + Mailpit + phpMyAdmin)
```powershell
# Download official latest runtimes & build NSIS setup:
.\scripts\build-full-setup.ps1

# Or stage quickly from an existing local Laragon bin/ cache:
.\scripts\build-full-setup.ps1 -FromLocalLaragon
```

Output installer is written to `src-tauri/target/release/bundle/nsis/`.

## Architecture

- **Backend:** `src-tauri/src/` — pure-Rust crates (`tokio`, `sysinfo`, `rcgen`, `reqwest` with `rustls-tls`, `zip`, `regex`, `walkdir`, `chrono`).
- **Frontend:** `src/` — React 19, TypeScript, Vite, Tailwind CSS v4, Lucide icons, `qrcode`.
- **Site:** `docs/` — static landing page deployed via GitHub Pages.

## License

MIT
