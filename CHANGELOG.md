# Changelog

All notable changes to **NeoLocalServer** are documented in this file.

## [1.1.0] - 2026-12-19
- New machined **Server Prism** app icon with subtle negative-space `N`, brushed titanium monoliths, and electric-cobalt fiber bus.
- Default Windows Setup install directory changed to **`C:\NeoLocalServer`** via custom NSIS template.
- **Dynamic System Tray icon**: color-coded badge instantly reflects server health (Emerald = All Running, Amber = Partial, Slate = Stopped, Red = Error).
- **Pro System Tray menu**: status header, Start/Stop/Reload, live **Sites** submenu, per-service toggle **Services** submenu, **Quick Tools** submenu, and **Check for Updates**.
- **GitHub Auto-Updater & Version History**: checks `mr-shady/NeoLocalServer` Releases, streams setup `.exe` with progress, stops services cleanly, installs, and displays release notes after updating.
- **Cobalt / Titanium UI theme overhaul**: replaced green default with **Obsidian Cobalt**, **Graphite Amber**, **Nord Frost**, **Tokyo Indigo**, **Studio Light**, and **Alabaster Slate**.
- Rebuilt `docs/` website with multi-plane 3D parallax, spring motion choreography, dark/light mode, and native English/Persian (RTL) support.

## [1.0.0] - 2026-12-19
- Initial Rust + Tauri 2 local development server manager for Windows (`~38 MB` working set RAM).
- Full **Apache** (`mod_php` TS & `mod_fcgid` NTS), **Nginx**, **MariaDB** (default), **MySQL**, **Redis**, **Memcached**, **Mailpit**, **PostgreSQL**, and **MongoDB** lifecycle management.
- Automatic `.test` domains, pure-Rust Root CA & SAN HTTPS certificates (`rcgen`), and background `www/` watcher.
- **Laragon / WAMP / XAMPP Migration Wizard** with Zero-Copy Link and Safe Copy modes + automatic `my.ini` `datadir` rewriting.
- 1-click inline Windows `hosts` editor and Apache `sites-enabled` VHost editor with `httpd -t` syntax validation.
- Real-time CPU/RAM/Disk monitoring, port conflict killer, structured error logs with stack traces, Xdebug config, PHP compatibility scanner, and per-site Bug Tracker.
- Mobile preview via QR code and smart VC++/TS/NTS runtime recommendations with official download links.
