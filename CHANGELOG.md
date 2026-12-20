# Changelog

All notable changes to **NeoLocalServer** are documented in this file.

## [2.0.7] - 2026-12-20
- **Fixed External Apache Reload on phpMyAdmin Switch**: `reload_web_async` now detects running `External` Apache/Nginx instances (not only processes spawned in the current session), so activating **phpMyAdmin 5.2.3** vs **6.0.0-dev** immediately restarts Apache with the updated `/phpmyadmin` alias.
- **Indestructible UI Event Poller (Fixes Empty Hosts Editor & Stuck Public Tunnel)**: Fixed a GPUI re-entrancy bug where opening a native Windows `FileDialog` could cause the 120ms background message poller to break permanently — preventing `Windows Hosts File Editor`, `App RAM`, and `Public Tunnel` completions from updating. Also added live `"Connecting…"` feedback inside the Public Tunnel modal, instant live URL + QR refresh on tunnel creation, and cached `cloudflared` lookup.
- **Native Drag & Drop `.ZIP` Runtime Installer**: Drag any runtime `.zip` (PHP, Apache, Nginx, MariaDB/MySQL, phpMyAdmin, Redis, Memcached, Mailpit, PostgreSQL, MongoDB, Node.js, Python) anywhere onto the app window or into **Add Runtime → Local Archive** to auto-detect its engine from filename/contents, extract safely off the UI thread, and auto-configure ready to use.
- **Default Sites View → List View**: `Sites` now opens directly in **List View** (with Grid toggle still 1 click away).
- **Rich Styled Markdown Release Notes**: Rendered changelogs in **Settings → About & Updates** and the **Updates Modal** with native GPUI `StyledText` — structured accent bullets, semibold highlights, and accented inline code spans instead of raw `**` / backticks.

## [2.0.6] - 2026-12-20
- **Zero-Freeze Performance & Instant Startup Architecture**:
  - Replaced repeated `netstat.exe -ano -p tcp` subprocess spawns with native Win32 **`GetExtendedTcpTable`** (`iphlpapi.dll`) kernel queries (~0.15ms, zero child process overhead).
  - Moved the live telemetry & service heartbeat **100% off the GPUI main UI thread** onto a non-blocking background worker reusing cached runtime discovery and querying only the 2–6 service PIDs (instead of enumerating all Windows processes every 1.5 seconds).
  - Made GUI launch open & paint Frame 1 immediately (`CoreState::init_fast()` + placeholder service cards + async background workspace hydration) so there is zero blank-window pause on startup, and made `refresh_all()` non-blocking with 60s TTL caching on Windows Root CA `certutil` checks and 15s disk stats caching.
- **Fixed phpMyAdmin 6 Direct-to-Database Links**: Automatically detects phpMyAdmin 6's `public/index.php` entry point and opens `https://localhost/phpmyadmin/public/index.php?route=/database/structure&db=<name>` directly so phpMyAdmin 6's root meta-refresh never drops the `db` query parameter.
- **Fixed Topbar Busy Pill Overlap**: Moved the live `Starting services…` / busy status pill out of the crowded topbar (where it could collide with `localhost`) into a dedicated full-width indicator in the Sidebar footer, and clipped topbar left items safely.

## [2.0.5] - 2026-12-20
- **Built-in MCP Server for AI Agents (`neo-local-server.exe --mcp`)**: Embedded JSON-RPC 2.0 stdio Model Context Protocol (`2024-11-05`) server exposing **17 tools** (`nls_get_status`, `nls_list_sites`, `nls_create_site`, `nls_start/stop/reload_service`, `nls_start/stop_all`, `nls_list_runtimes`, `nls_switch_version`, `nls_list_databases`, `nls_create_database`, `nls_run_sql_query`, `nls_read_logs`, `nls_list_bugs`, `nls_create_bug`, `nls_sync_sites_ssl`), plus a new **Settings → AI & MCP** tab with 1-click JSON config copy and live stdio handshake test.
- **Safe Runtime Version Deletion & Single-Active phpMyAdmin**: Added a safe red Delete button + path-verified confirmation modal for unused/old runtime builds (strictly contained inside managed `bin/` or `etc/apps/phpmyadmin*` folders), fixed duplicate `Active` badges when multiple `phpmyadmin` folders exist (`bin\phpmyadmin` vs `etc\apps\phpmyadmin`), and added relative path subtitles so every copy is immediately distinguishable.
- **Direct-to-Database phpMyAdmin Links + Topbar Shortcut**: Replaced `cmd.exe /C start` with direct Win32 `ShellExecuteW` so query parameters (`&server=1&db=<name>`) are never truncated by Windows shell parsing — clicking **phpMyAdmin** next to any database now opens that exact database directly! Also added a 1-click **phpMyAdmin** button right next to **localhost** in the top bar.
- **Fixed Floating Dropdown Anchoring**: Service version selectors (MariaDB/MySQL, Apache, Nginx, Redis, etc.), per-site PHP pickers, and topbar menus now capture click coordinates and anchor directly below the clicked box (flipping above automatically near the bottom edge and clamping inside viewport bounds).
- **True Window Resize Responsiveness & Redesigned Dashboard**: Lowered minimum window size (`860×580`), added live viewport-aware layouts across sidebar, topbar, modals (including VHost split pane), Sites grid, and Runtimes rail, and redesigned the **Dashboard** with a cleaner Workspace Command Hero, compact 4-card overview KPI strip, balanced equal-width service grid rows, and streamlined Quick Tools dock.

## [2.0.4] - 2026-12-20
- **Live Upstream Runtime Catalog (`Fetch Latest Online`)**: Pulls the newest official Windows builds live on demand from `downloads.php.net` (all PHP 8.x TS/NTS including **PHP 8.6.1** & **8.5.14**), `apachelounge.com` (Apache 2.4.72), `nginx.org` (Nginx 1.31.9), `mariadb.org` (MariaDB 12.3.4), `phpmyadmin.net` (5.2.3), GitHub Releases (Mailpit 1.35.1), and `nodejs.org` (LTS & Current), paired with quick category filters (`All | PHP | Web | Database | Tools & Node`).
- **Upgraded Apache Virtual Hosts & `httpd.conf` Editor**: True split-pane modal with instant filename **search filter**, independently scrollable left file list, **fixed right editor** that stays pinned while browsing 30+ sites, **Syntax View** with line numbers and colorized Apache directives/tags/strings, and inline **`Test Syntax (httpd -t)`** validation badge.
- **Redesigned Calm Master-Detail Runtimes Page**: Replaced the dense 2-row 12-pill wall with a clean grouped left engine rail (`CORE STACK` / `SERVICES` / `LANGUAGES`), a single unified engine control card, compact version rows, and dedicated PHP sub-tabs (`Installed Versions` vs `php.ini & Extensions`).

## [2.0.3] - 2026-12-20
- **Single-Instance Guard (No Duplicate Processes / Tray Icons)**: Launching NeoLocalServer when it is already running now focuses/restores the existing window instead of spawning a second instance or duplicate system tray icon.
- **Core Stack Green System Tray Beacon**: The system tray beacon now turns **Emerald Green** as soon as the 3 core pillars are active — Web Server (**Apache** or **Nginx**) + Database (**MariaDB/MySQL/PostgreSQL/MongoDB**) + **PHP** — even when optional services like Mailpit or Redis are stopped.
- **Laragon `etc/apps/phpmyadmin` Auto-Discovery (Fixes `404 Not Found` on Linked Laragon)**: Automatically discovers phpMyAdmin & phpMyAdmin6 installed under `<root>/etc/apps/` (Laragon's standard folder) in addition to `<root>/bin/` and mounts `/phpmyadmin` & `/phpmyadmin6` read-only without mutating `C:\laragon`.
- **Clear "Not Installed" Indicators Everywhere for phpMyAdmin & Mailpit**: Dashboard Quick Tools, Databases header & per-DB actions, Runtimes → phpMyAdmin, System Tray, and the built-in `www/index.php` portal now clearly display **`Not installed`** / **`Disabled`** status badges and guide directly to 1-click installation instead of opening a broken `404 Not Found` URL.

## [2.0.2] - 2026-12-20
- **Zero-Zombie Service Stop (Fixes `502 Bad Gateway` & Stuck Toggles)**: `stop_service` now terminates full process trees (`/F /T`) for Apache (`httpd.exe` parent + child workers) and Nginx (`nginx.exe` master + workers + `php-cgi.exe`), sweeps any remaining matching workers on HTTP/HTTPS/:9000 ports, and makes **Stop All** stop both managed and external services cleanly.
- **Verified Service Startup & Exact Port Conflict Diagnostics**: `start_service` now checks ports before launching and verifies actual listening socket bind (up to 1.4s) so Apache/Nginx/Mailpit never report a false "Started" toast when a port conflict occurs; instead they immediately report the exact blocking process and PID.
- **Fixed Nginx Per-Site `fastcgi_params` Crash**: Generated Nginx site vhosts inline standard FastCGI parameters directly and `generate_nginx_config` auto-seeds `etc/nginx/fastcgi_params` so starting Nginx works seamlessly on profiles with existing sites (including Linked Laragon profiles).
- **Fixed Apache PHP DLL Isolation**: Emits `LoadFile ".../php8ts.dll"` and prepends the active PHP folder to Apache's `PATH` so Apache never loads a mismatched `php8ts.dll` from another PHP installation on Windows `PATH` (preventing worker crashes on `https://localhost/`).
- **Native System Tray Checkmarks & Clear Settings Headers**: System Tray **Services** menu now uses native Windows `CheckMenuItem` checkmarks that refresh on every individual service change, and **Settings → Services & Ports** displays live `Running` badges plus clear `PORT` / `AUTO-START` column headers.

## [2.0.1] - 2026-12-20
- **Cohesive Lucide Icon System**: Replaced all UI symbols across navigation, top bar, buttons, modals, context menu, and all 8 pages with 53 crisp vector **Lucide** icons rendered natively at exact device pixels via GPUI.
- **Razor-Sharp Brand Logos & Aligned Service Cards**: Normalized all 15 official full-color brand SVGs to native 2× Retina textures (`72×72` with `ObjectFit::Contain`), cutting GPU atlas memory dramatically and aligning every Dashboard service card icon cleanly at the top row.
- **Readable Hover States Everywhere**: Fixed GPUI button hover contrast across all 6 dark/light themes (`localhost`, `Kill`, `Delete`, `Start All`, `Updates`, and soft accent/danger pills) so text and icons always remain 100% legible on hover.
- **Sticky Modal Footers**: All 12 modals (including **Add Runtime / Module**, **First-Run Setup Wizard**, **Hosts**, **VHost**, **New Site**, **Updates**, and **Tunnel**) now pin their action buttons & install progress bar at the bottom while the body scrolls cleanly above.
- **Fixed phpMyAdmin on PHP 8.4+**: Automatically deploys `.user.ini`, Apache `<IfModule php_module>` directives, Nginx `fastcgi_param PHP_VALUE` (`display_errors=0`, `error_reporting=6143`), deduplicated PHP extensions, and automatic `php.ini` creation for every installed PHP runtime so `https://localhost/phpmyadmin/` loads cleanly out of the box.
- **Monitoring Polish & Smart Port Ownership**: Aligned Per-Service and TCP Port Conflict tables, sorted real conflicts to the top, labeled legitimate active NeoLocalServer services (`Active: mysql`, etc.) separately from real conflicts (`Conflict: apache`), marked Windows OS processes (`System`, `svchost.exe`) as `Protected`, prevented external `nginx.exe` on port 80 from falsely flagging Apache as running, wrapped long toast messages inside a bounded 400px card, and renamed the topbar shortcut to full **`Terminal`**.

## [2.0.0] - 2026-12-20
- **100% Pure Rust + GPUI Rewrite (Zero WebView2 / Zero Node.js)**: Rebuilt the entire desktop interface from scratch on Zed's hardware-accelerated **GPUI (`gpui 0.2.2`)** DirectX/Vulkan engine — eliminating Edge WebView2 child processes for ultra-low single-process memory footprint, instant cold startup, and silky 120fps studio responsiveness.
- **Native Full-Color Official Brand SVGs**: All 14 authentic original brand logos (Apache, Nginx, PHP, MariaDB, MySQL, PostgreSQL, MongoDB, Redis, Memcached, Mailpit, phpMyAdmin, Node.js, Python, Cloudflare) plus the machined Server Prism logo render directly on GPU via `resvg` with crisp light/dark tile backing across all 6 themes.
- **Crisp Bundled Typography & 6 Studio Themes**: Bundled **Inter Variable** and **JetBrains Mono Variable** loaded directly into DirectWrite, paired with Obsidian Cobalt, Graphite Amber, Nord Frost, Tokyo Indigo, Studio Light, and Alabaster Slate.
- **GPU Telemetry Sparklines & Scannable QR Codes**: Live 1.5s CPU/RAM sparkline charts and pixel-exact QR codes (for LAN & Cloudflare Quick Tunnels) render directly via hardware-accelerated `gpui::canvas`.
- **Complete Feature Parity + Seamless In-Place NSIS Setup**: Preserves every v1.x capability (Shared Root CA local HTTPS, Auto-Start on launch, Sites Grid/List with color-coded stack badges & zero overflow, Cloudflare Quick Tunnels, all 12 Runtimes categories + PHP INI/Extensions + 1-click Recommended Defaults, Databases + phpMyAdmin + SQL Client + Snapshots, Error Logs + Bug Tracker + Diagnostics + PHP Compat Scanner, Laragon/WAMP/XAMPP Migration Wizard, Dynamic Color-Coded System Tray, and GitHub Auto-Updater) in a single-file pure-Rust NSIS installer that upgrades directly over `C:\NeoLocalServer` without ever asking to uninstall first.

## [1.2.1] - 2026-12-20
- **Bulletproof Local HTTPS (Firefox + Chrome + Edge)**: All profiles now share one unified Root CA (`neo-ca-v2.crt`) with a unique Common Name to eliminate `SEC_ERROR_BAD_SIGNATURE` collisions across profiles and cached browser roots, strictly compliant ECDSA `DigitalSignature` KeyUsage (RFC 5480), leaf-only wire PEM (RFC 8446), and automatic web server reload after trusting the Root CA.
- **Original Official Brand Icons**: Replaced hand-drawn service/runtime SVGs with authentic original brand artwork from **Devicon** and **Simple Icons**.
- **Crisp Studio Typography**: Bundled **Inter Variable** + **JetBrains Mono Variable** directly into the app for sharp, effortless readability on Windows.
- **Color-Coded Site Stack Badges & Grid View Overflow Fix**: Every detected framework (`WordPress`, `Laravel`, `DLE`, `Symfony`, `Drupal`, `Node`, `PHP`, `Static`, etc.) now displays a distinct color-coded badge, and Sites Grid View cards cleanly hold all action buttons without overflowing.

## [1.2.0] - 2026-12-20
- **Default Stack = Apache + MariaDB + PHP**: Apache 2.4.66 (Win64 VS17) added directly to the Online Runtime Catalog & Setup Wizard, enabled alongside MariaDB and PHP by default (optional services like Memcached stay off until installed).
- **Fixed Local HTTPS (`SEC_ERROR_BAD_SIGNATURE`)**: Leaf SAN certificates are now signed using the exact on-disk Root CA certificate (`rcgen` `x509-parser`), Windows Root Store trust checks verify the live CA SHA-1 thumbprint, and re-trusting automatically removes stale duplicate CAs.
- **Auto-Start Ready on Launch**: Enabled and installed services automatically start when NeoLocalServer launches so localhost and `.test` sites work immediately.
- **Public Internet Sharing (Cloudflare Quick Tunnel)**: Temporarily expose any local `.test` site to a public HTTPS URL (`https://*.trycloudflare.com`) with 1-click `cloudflared` auto-install, live URL copy, and QR code.
- **Redesigned UI & Official Brand Icons**: Official vector icons for every service and runtime (Apache, Nginx, PHP, MariaDB, MySQL, PostgreSQL, MongoDB, Redis, Memcached, Mailpit, phpMyAdmin, Node.js, Python, Tunnel), crisp hover/pointer feedback across the entire app, suppressed default browser right-click menu with a native NeoLocalServer context menu, streamlined Top Bar (1-click `localhost` link, theme moved to Settings, Updates shown only when an update exists), and direct runtime settings shortcut on every Dashboard service card.
- **Upgraded Setup Wizard, Runtimes & Databases**: Already-installed catalog runtimes display `Installed` badges (never accidentally re-downloaded), downloads can be cancelled cleanly mid-stream, **PostgreSQL** and **MongoDB** now have first-class Runtimes tabs & guidance, 1-click **Apply Recommended PHP Settings** for any PHP version, upgraded built-in `www/index.php` dashboard, and Databases quick actions (**Open phpMyAdmin**, **Open in SQL Client**, **Snapshot**, **Delete**).
- **Seamless In-Place Installer Upgrades**: Running a newer Windows Setup upgrades directly over `C:\NeoLocalServer` without prompting to uninstall first, keeping `www/`, `bin/`, `data/`, `etc/`, and `backup/` intact.

## [1.1.1] - 2026-12-19
- Fixed **Start All** error toast coloring (missing binaries / startup failures now show as red errors instead of green success).
- **First-Run Stack Setup Wizard**: automatically detects missing core runtimes on launch (or when Start All finds missing binaries) with selectable Online Recommended Stack and instant offline import from `C:\laragon`.
- **Multi-Select Batch Runtime Installer**: select multiple modules in the Online Catalog and install them sequentially with live per-item status (`Queued`, `Downloading %`, `Extracting`, `Configuring`, `Ready`).
- **Ready-to-Use Auto-Configuration**: installing PHP, MariaDB/MySQL, Apache, Nginx, or phpMyAdmin automatically generates `php.ini` (with essential extensions), `config.inc.php`, `my.ini`, SSL certs, and Apache/Nginx aliases.
- **First-Class phpMyAdmin Management**: dedicated `phpMyAdmin` tab in Runtimes to enable/disable `/phpmyadmin` alias (Apache & Nginx), switch versions, regenerate `config.inc.php`, or install/update directly.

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
