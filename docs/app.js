// NeoLocalServer v2.1.8 — Bilingual EN/FA + Dark/Light + Interactive Mockups + Multi-Plane Parallax

const I18N = {
  en: {
    navStack: "Stack",
    navFeatures: "Features",
    navCompare: "Compare",
    navReleases: "Releases",
    ctaDownload: "Download",
    ctaDownloadHero: "Download v2.1.8",
    ctaSource: "View Source",
    heroEyebrow: "v2.1.8 • 100% PURE RUST + GPUI • ZERO WEBVIEW2",
    heroTitle: "Local servers,<br />machined for speed.",
    heroSub:
      "GPU-accelerated Pure Rust Windows workstation for Apache, MariaDB, multi-PHP, trusted HTTPS, built-in localhost dashboard, Cloudflare Quick Tunnels, and zero-copy migration — 4.26 MB setup, 0 WebView2 processes.",
    heroLocalhost: "localhost ↗",
    heroKpiPhp: "Active PHP",
    heroKpiDb: "Database",
    heroKpiSites: "Local Sites",
    tagDefault: "Default",
    heroTunnelLive: "Live Tunnel",
    floatRam: "Memory Footprint",
    floatSsl: "Trusted Local Root CA • TLS 1.3",
    floatTray: "System Tray Live",
    mBinary: "NSIS Installer",
    mRam: "Pure Rust + GPUI",
    mRoot: "Default Install Root",
    mUpdater: "In-Place Auto-Update",

    stackKicker: "OFFICIAL STACK & RUNTIME CATALOG",
    stackTitle: "Every runtime, one machined catalog.",
    stackSub:
      "Install, switch, and batch-configure official Windows runtimes with automatic system detection, TS/NTS guidance, and zero manual INI hunting.",
    advisorPill: "Smart Runtime Advisor",
    advisorTitle: "Auto-detects x64, VC++, and TS vs NTS",
    advisorSub:
      "Probes your Windows architecture and active web handler to recommend the exact binary build — then installs multiple runtimes in one batch queue.",
    advisorReasonNts:
      "Fastest for FastCGI / mod_fcgid pools with zero thread-locking overhead.",
    advisorReasonTs:
      "Required for Apache mod_php in-process threading stability on Windows.",
    advisorMatch: "Best Match",
    batchReady: "Ready",
    batchQueued: "Queued",

    phpCfgPill: "1-Click PHP Config",
    phpCfgTitle: "Recommended php.ini in one click",
    phpCfgSub:
      "Auto-tunes memory, uploads, OPcache, timezone, and essential Laravel/WordPress extensions without editing raw INI lines by hand.",
    phpPresetApplied: "Recommended Applied ✓",
    phpPresetApply: "Apply Recommended",

    featKicker: "DEEP-DIVE WORKSTATION",
    featTitle: "Engineered for real daily workflows.",
    featSub:
      "From trusted local HTTPS and a searchable localhost portal to instant Cloudflare tunnels, phpMyAdmin integration, and live error diagnostics.",

    lhPill: "Built-in www/index.php",
    lhTitle: "Modern Localhost Dashboard",
    lhSub:
      "Every workspace ships with a crisp localhost portal featuring instant live search, runtime stat pills, Grid/List switching, and color-coded project avatars.",
    lhSearchPh: "Filter projects (try laravel, api, wp)...",

    sslPill: "Zero-Config HTTPS & .test",
    sslTitle: "Auto Hosts Watcher & VHost Editor",
    sslSub:
      "Drop a folder in <code>www/</code> and NeoLocalServer signs a trusted SAN certificate, syncs Windows <code>hosts</code>, and validates Apache VHosts with <code>httpd -t</code>.",
    sslTrusted: "Trusted",

    dbPill: "Databases & phpMyAdmin",
    dbTitle: "Manage MariaDB & MySQL effortlessly",
    dbSub:
      "Inspect live schemas, launch phpMyAdmin or HeidiSQL / SQL CLI in one click, capture instant <code>.sql</code> snapshots, and create or drop databases safely.",
    dbBtnSnap: "Snapshot .sql",
    dbBtnNew: "+ Create DB",

    tunPill: "Cloudflare Quick Tunnel",
    tunTitle: "Share localhost on the public internet",
    tunSub:
      "Expose any local <code>.test</code> site to a temporary HTTPS <code>trycloudflare.com</code> URL with an instant scannable QR code — zero Cloudflare account required.",
    tunCopy: "Copy Public URL",
    tunCopied: "Copied ✓",
    tunZeroAcct: "Zero Account Needed",
    tunScan: "Scan on Mobile",

    migPill: "Migration Wizard",
    migTitle: "Migrate from Laragon, WAMP, or XAMPP",
    migSub:
      "Link existing projects in-place with Zero-Copy mode or perform a Full Safe Copy with automatic MariaDB/MySQL <code>datadir</code> rewriting — without touching your source folder.",
    migModeLink: "Zero-Copy",
    migModeCopy: "Full Copy",
    migStatSites: "Sites",
    migStatPhp: "PHP Builds",
    migStatDb: "Databases",
    migNoteLink:
      "Non-destructive in-place link — source directory remains 100% untouched.",
    migNoteCopy:
      "Safe full copy to C:\\NeoLocalServer with automatic my.ini datadir rewrite.",

    dbgPill: "Monitor, Debug & Bug Tracker",
    dbgTitle: "Live telemetry, port killer & stack traces",
    dbgSub:
      "Watch real-time CPU/RAM sparklines, resolve port conflicts with Safe Kill, inspect structured PHP stack traces, and capture errors directly into per-site bug tickets.",
    dbgSafeKill: "Port Inspector",
    dbgTicketOpen: "Bug Tracker • Open",

    trayPill: "Dynamic System Tray",
    simTitle: "Live color-coded Tray Health Beacon",
    simSub:
      "Toggle services below to see the taskbar tray icon (and the floating hero beacon) update live across Emerald, Amber, and Slate states.",
    simAll: "All Running",
    simPartial: "Partial",
    simStopped: "Stopped",
    trayMenu1: "Start / Stop All",
    trayMenu2: "Sites Submenu ▸",
    trayMenu3: "Services Submenu ▸",
    trayMenu4: "Check for Updates",

    updPill: "Seamless NSIS Upgrades",
    updTitle: "In-Place Updates & Auto-Updater",
    updSub:
      "Installs to <code>C:\\NeoLocalServer</code> and upgrades binaries in-place from GitHub Releases without uninstalling or touching your workspace data.",
    presKept: "Preserved",
    updChangelog: "In-App Changelog",

    cmpKicker: "BENCHMARK COMPARISON",
    cmpTitle: "Built beyond legacy stacks",
    cmpSub:
      "Native Rust performance combined with modern developer tools that older local servers require plugins or manual scripts to replicate.",
    cmpColCap: "Capability",
    c1: "100% Pure Rust + GPUI native engine (0 WebView2)",
    c2: "Smart Runtime Advisor (x64/VC++/TS vs NTS) & Batch Queue",
    c3: "Built-in searchable localhost dashboard (www/index.php)",
    c4: "Zero-config .test HTTPS + inline hosts & VHost editor",
    c5: "Database Manager + 1-click phpMyAdmin & .sql snapshots",
    c6: "Instant Cloudflare Quick Tunnel + QR code (zero account)",
    c7: "Zero-copy Laragon / WAMP / XAMPP Migration Wizard",
    c8: "Live CPU/RAM monitor, port killer & per-site Bug Tracker",
    c9: "Seamless in-place NSIS updates & dynamic Tray Beacon",
    valYes: "Yes",
    valNo: "No",
    valPartial: "Partial",
    valManual: "Manual",

    relKicker: "VERSION HISTORY",
    relTitle: "Release timeline",
    tlLatest: "Latest",
    tlMore: "View more (10 older releases)",
    tlLess: "Show less",
    rel218: [
      "<strong>Installer Protected-Path Guard</strong>: automatically resets <code>Program Files</code> / <code>Windows</code> install paths back to <code>C:\\NeoLocalServer</code> (and warns clearly on the Directory page) to prevent non-admin setup write errors on Windows 10/11.",
    ],
    rel217: [
      "<strong>Minimal Dashboard Controls</strong>: quiet <code>Start All</code> / <code>Reload</code>, clear red <code>Stop All</code>, and inline <code>Auto-starts on launch</code> hint.",
      "<strong>Topbar Shutdown Button</strong> with confirmation modal — stops all local services (including External) + tunnels and exits cleanly.",
      "<strong>True System-Tray-Only Minimize &amp; Close</strong>: hides completely from the Windows Taskbar via <code>SW_HIDE</code>, with a dedicated toggle in <code>Settings → General</code>.",
    ],
    rel216: [
      "<strong>Fixed Startup Crash (<code>DirectWriteTextSystem</code>)</strong>: release builds now precompile and embed static <code>DXBC</code> DirectX shaders directly into the executable (zero runtime <code>.hlsl</code> file dependency).",
      "<strong>Fixed Embedded EXE Icon in MSVC Builds</strong>: <code>build.rs</code> now locates Windows SDK <code>rc.exe</code> reliably and CI verifies <code>RT_ICON</code>, <code>RT_GROUP_ICON</code>, <code>RT_MANIFEST</code>, and <code>DXBC</code> before publishing.",
    ],
    rel215: [
      "<strong>Studio-Matched <code>www/index.php</code> (v2.6)</strong>: calm atmospheric backdrop, frosted pill topbar, double-bezel cards, and fine grain noise overlay matching the official site.",
      "<strong>Official Website Link</strong> added to <code>Settings → About &amp; Updates</code> right next to GitHub Repo.",
      "<strong>Direct Latest Download</strong> on the website (auto-resolves the newest <code>setup.exe</code> release asset).",
    ],
    rel214: [
      "<strong>6× Parallel Downloads</strong> via HTTP <code>Range</code> with live <code>MB/s</code> speed and active queue labels (<code>[i/N] Label</code>).",
      "<strong>1-Click Xdebug Installer &amp; Toggle</strong> alongside ionCube in <code>php.ini &amp; Extensions</code> (auto-matches TS/NTS &amp; VS17/VS16, port 9003).",
      "Editable profile names (<strong>Rename</strong>), synced <strong>Auto-Start</strong> on individual toggles, and theme-matched native Windows titlebar.",
      "Icon-only topbar triggers, clickable <code>LAN IP</code> under App RAM, Monitoring version badges, and <code>www/index.php</code> v2.4 with <strong>Phone LAN Mode</strong>.",
    ],
    rel213: [
      "Redesigned two-pane <strong>Runtime &amp; Module Installer</strong> with grouped categories, <strong>Installed on This PC</strong> summary card, and clear release badges.",
      "Expanded live catalog: multi-branch MariaDB (Rolling + LTS), versioned <strong>phpMyAdmin 5.2.3 &amp; 6.0-dev Snapshot</strong>, and live Python builds.",
      "Safe 1-click <strong>Transfer DBs</strong> between MariaDB / MySQL versions (read-only SQL dump + isolated target <code>data/</code> + <code>.sql</code> backup).",
    ],
    rel212: [
      "Visible text selection highlight across all single-line and multiline inputs (mouse drag, double/triple-click, clipboard shortcuts).",
      "1-click <strong>Copy Database Name</strong> on the Databases page.",
      "1-click <strong>ionCube Loader</strong> installer &amp; toggle in <code>Runtimes → PHP → php.ini &amp; Extensions</code>.",
    ],
    rel200: [
      "<strong>100% Pure Rust + GPUI</strong> rewrite (zero WebView2, zero Node.js, 4.24 MB NSIS setup) with GPU-accelerated DirectX rendering.",
      "Native full-color official brand SVGs (<code>resvg</code>), bundled <strong>Inter</strong> + <strong>JetBrains Mono</strong> fonts, and color-coded site stack badges.",
      "Hardware-accelerated GPU sparkline charts &amp; scannable QR codes alongside bulletproof shared Root CA local HTTPS.",
      "Full feature parity: Cloudflare Quick Tunnels, all 12 Runtime categories, Databases + phpMyAdmin, Migration Wizard, and Dynamic System Tray.",
    ],
    rel120: [
      "Instant public sharing via <strong>Cloudflare Quick Tunnel</strong> (<code>*.trycloudflare.com</code>) + live QR code, zero account needed.",
      "Modernized built-in <code>www/index.php</code> localhost dashboard with live search, Grid/List toggle, runtime stat pills, and colored initial avatars.",
      "Official vector brand icons across services, 1-click localhost launcher, and 1-click Recommended PHP Config preset.",
      "Seamless NSIS in-place upgrades preserving <code>www/</code>, <code>bin/</code>, and <code>data/</code> without uninstalling.",
      "Expanded Database Manager with 1-click phpMyAdmin, HeidiSQL/CLI launch, and <code>.sql</code> snapshots.",
    ],
    rel111: [
      "First-Run Stack Setup Wizard with Online Recommended Stack and instant offline import from <code>C:\\laragon</code>.",
      "Multi-Select Batch Runtime Installer with live progress (<code>Queued → Downloading → Ready</code>).",
      "Ready-to-use auto-configuration for <code>php.ini</code>, <code>my.ini</code>, <code>config.inc.php</code>, and Apache/Nginx aliases.",
      "First-class <strong>phpMyAdmin</strong> tab in Runtimes with 1-click alias toggle and version switching.",
    ],
    rel110: [
      "New machined Server Prism app icon with subtle negative-space N.",
      "Default Windows Setup install directory set to <code>C:\\NeoLocalServer</code>.",
      "Color-coded dynamic System Tray icon and full pro right-click menu.",
      "Built-in GitHub Auto-Updater with automatic What's New release notes.",
      "Obsidian Cobalt & Graphite Amber theme overhaul.",
    ],
    rel100: [
      "Initial Rust + Tauri 2 release (~38 MB RAM footprint).",
      "Apache, Nginx, MariaDB (default), MySQL, PostgreSQL, MongoDB, Redis, Memcached, and Mailpit management.",
      "Laragon / WAMP / XAMPP Migration Wizard, Root CA HTTPS, QR preview, and per-site Bug Tracker.",
    ],

    footerNote: "Open source under MIT",
    footerCredit:
      'Developed by <a href="https://reza-nemati.ir" target="_blank" rel="noopener noreferrer">Reza Nemati</a>',
  },

  fa: {
    navStack: "استک و رانتم",
    navFeatures: "امکانات",
    navCompare: "مقایسه",
    navReleases: "انتشارها",
    ctaDownload: "دانلود",
    ctaDownloadHero: "دانلود نسخه 2.1.8",
    ctaSource: "سورس‌کد",
    heroEyebrow: "نسخه 2.1.8 • ۱۰۰٪ RUST خالص + GPUI • بدون WEBVIEW2",
    heroTitle: "سرور لوکال،<br />مهندسی‌شده برای سرعت.",
    heroSub:
      "محیط توسعه کاملاً بومی با Rust خالص و موتور گرافیکی GPUI برای Apache، MariaDB، چند نسخه PHP، HTTPS معتبر، داشبورد داخلی localhost، تانل فوری کلودفلر و مهاجرت بدون کپی — نصب‌کننده ۴.۲۶ مگابایتی بدون WebView2.",
    heroLocalhost: "localhost ↗",
    heroKpiPhp: "PHP فعال",
    heroKpiDb: "دیتابیس",
    heroKpiSites: "سایت‌های محلی",
    tagDefault: "پیش‌فرض",
    heroTunnelLive: "تانل فعال",
    floatRam: "مصرف حافظه رم",
    floatSsl: "گواهی Root CA معتبر • TLS 1.3",
    floatTray: "آیکن زنده System Tray",
    mBinary: "حجم اینستالر NSIS",
    mRam: "موتور خالص Rust + GPUI",
    mRoot: "مسیر پیش‌فرض نصب",
    mUpdater: "آپدیت درجا و خودکار",

    stackKicker: "استک رسمی و کاتالوگ رانتم‌ها",
    stackTitle: "همه ابزارهای سرور در یک کاتالوگ یکپارچه.",
    stackSub:
      "نصب، جابه‌جایی و پیکربندی گروهی رانتم‌های رسمی ویندوز با تشخیص خودکار سیستم، راهنمای TS/NTS و بدون نیاز به ویرایش دستی INI.",
    advisorPill: "مشاور هوشمند رانتم",
    advisorTitle: "تشخیص خودکار x64، VC++ و نسخه TS یا NTS",
    advisorSub:
      "معماری ویندوز و وب‌سرور فعال را بررسی می‌کند، دقیق‌ترین نسخه باینری را پیشنهاد می‌دهد و چند رانتم را در یک صف دسته‌ای نصب می‌کند.",
    advisorReasonNts:
      "سریع‌ترین انتخاب برای Apache mod_fcgid و Nginx بدون سربار قفل رشته‌ای.",
    advisorReasonTs:
      "نسخه ضروری برای پایداری اجرای درون‌پردازشی Apache mod_php در ویندوز.",
    advisorMatch: "بهترین انتخاب",
    batchReady: "آماده",
    batchQueued: "در صف",

    phpCfgPill: "کانفیگ یک‌کلیک PHP",
    phpCfgTitle: "تنظیم بهینه php.ini تنها با یک کلیک",
    phpCfgSub:
      "محدودیت حافظه، حجم آپلود، OPcache، منطقه زمانی و اکستنشن‌های کلیدی لاراول و وردپرس را خودکار تنظیم می‌کند.",
    phpPresetApplied: "تنظیمات پیشنهادی فعال شد ✓",
    phpPresetApply: "اعمال تنظیمات پیشنهادی",

    featKicker: "امکانات تخصصی محیط توسعه",
    featTitle: "ساخته‌شده برای کار واقعی و روزمره.",
    featSub:
      "از HTTPS خودکار و داشبورد قابل‌جستجوی localhost تا تانل عمومی کلودفلر، مدیریت دیتابیس با phpMyAdmin و مرکز دیباگ زنده.",

    lhPill: "داشبورد داخلی www/index.php",
    lhTitle: "داشبورد مدرن Localhost",
    lhSub:
      "هر فضای کاری شامل یک صفحه localhost آماده با جستجوی زنده، نمایشگر نسخه PHP و حافظه، تغییر نمای کارتی/لیستی و آواتارهای رنگی پروژه‌هاست.",
    lhSearchPh: "جستجوی پروژه (مثلاً laravel، api، wp)...",

    sslPill: "HTTPS خودکار و دامنه‌های .test",
    sslTitle: "پایشگر خودکار Hosts و ویرایشگر VHost",
    sslSub:
      "با ساخت پوشه در <code>www/</code>، گواهی SAN معتبر صادر می‌شود، فایل <code>hosts</code> همگام‌سازی شده و VHost آپاچی با <code>httpd -t</code> اعتبارسنجی می‌شود.",
    sslTrusted: "معتبر",

    dbPill: "مدیریت دیتابیس و phpMyAdmin",
    dbTitle: "مدیریت ساده MariaDB و MySQL",
    dbSub:
      "مشاهده زنده دیتابیس‌ها، باز کردن یک‌کلیک phpMyAdmin یا HeidiSQL / SQL CLI، تهیه بکاپ <code>.sql</code> و ساخت یا حذف امن پایگاه داده.",
    dbBtnSnap: "بکاپ .sql",
    dbBtnNew: "+ دیتابیس جدید",

    tunPill: "تانل فوری کلودفلر (Quick Tunnel)",
    tunTitle: "اشتراک‌گذاری فوری localhost روی اینترنت",
    tunSub:
      "هر سایت محلی <code>.test</code> را روی لینک موقت HTTPS <code>trycloudflare.com</code> با QR Code برای تست موبایل و مشتری منتشر کنید — بدون نیاز به اکانت.",
    tunCopy: "کپی لینک عمومی",
    tunCopied: "کپی شد ✓",
    tunZeroAcct: "بدون نیاز به اکانت",
    tunScan: "اسکن با موبایل",

    migPill: "ویزارد مهاجرت یک‌کلیک",
    migTitle: "مهاجرت از Laragon، WAMP یا XAMPP",
    migSub:
      "اتصال درجا بدون کپی (Zero-Copy) یا کپی کامل و امن با بازنویسی خودکار <code>datadir</code> در MariaDB/MySQL — بدون کوچک‌ترین تغییر در پوشه مبدا.",
    migModeLink: "اتصال بدون کپی",
    migModeCopy: "کپی کامل",
    migStatSites: "سایت",
    migStatPhp: "نسخه PHP",
    migStatDb: "دیتابیس",
    migNoteLink:
      "اتصال غیرمخرب درجا — پوشه و فایل‌های مبدا ۱۰۰٪ دست‌نخورده باقی می‌مانند.",
    migNoteCopy:
      "کپی امن به C:\\NeoLocalServer با بازنویسی خودکار مسیر datadir در my.ini.",

    dbgPill: "پایش زنده، دیباگ و باگ‌ترکر",
    dbgTitle: "تله‌متری لحظه‌ای، بررسی پورت و رهگیری خطا",
    dbgSub:
      "نمودار زنده CPU/RAM، رفع تداخل پورت با Safe Kill، تحلیل ساختاریافته Stack Trace در PHP و ثبت مستقیم خطاها در باگ‌ترکر اختصاصی هر سایت.",
    dbgSafeKill: "بررسی تداخل پورت",
    dbgTicketOpen: "باگ‌ترکر • باز",

    trayPill: "آیکن هوشمند System Tray",
    simTitle: "نشانگر رنگی زنده سلامت سرور در تسک‌بار",
    simSub:
      "سرویس‌های زیر را تغییر دهید تا رنگ آیکن تسک‌بار (و آیکن شناور بخش هدر) به‌صورت زنده بین حالت‌های سبز، نارنجی و خاکستری تغییر کند.",
    simAll: "همه فعال",
    simPartial: "فعال جزئی",
    simStopped: "متوقف",
    trayMenu1: "شروع / توقف همه",
    trayMenu2: "زیرمنوی سایت‌ها ◂",
    trayMenu3: "زیرمنوی سرویس‌ها ◂",
    trayMenu4: "بررسی آپدیت",

    updPill: "ارتقای درجا با NSIS",
    updTitle: "آپدیت بدون حذف و آپدیتر خودکار گیتهاب",
    updSub:
      "در مسیر <code>C:\\NeoLocalServer</code> نصب شده و باینری‌ها را بدون حذف نسخه قبلی و بدون دست زدن به فایل‌های شما به‌روزرسانی می‌کند.",
    presKept: "حفظ می‌شود",
    updChangelog: "لیست تغییرات داخلی",

    cmpKicker: "مقایسه فنی",
    cmpTitle: "یک گام فراتر از ابزارهای قدیمی",
    cmpSub:
      "سرعت بومی Rust همراه با ابزارهای مدرن توسعه که در سرورهای قدیمی نیازمند پلاگین یا اسکریپت‌های دستی هستند.",
    cmpColCap: "قابلیت",
    c1: "موتور ۱۰۰٪ بومی Rust + GPUI (بدون WebView2)",
    c2: "مشاور هوشمند رانتم (x64/VC++/TS/NTS) و نصب گروهی",
    c3: "داشبورد قابل‌جستجوی localhost داخلی (www/index.php)",
    c4: "HTTPS خودکار .test + ویرایشگر داخلی hosts و VHost",
    c5: "مدیریت دیتابیس + phpMyAdmin یک‌کلیک و بکاپ .sql",
    c6: "تانل فوری کلودفلر + QR Code (بدون اکانت)",
    c7: "ویزارد مهاجرت بدون کپی از Laragon / WAMP / XAMPP",
    c8: "پایش زنده CPU/RAM، رفع تداخل پورت و باگ‌ترکر سایت",
    c9: "آپدیت درجا NSIS و آیکن رنگی زنده System Tray",
    valYes: "بله",
    valNo: "خیر",
    valPartial: "محدود",
    valManual: "دستی",

    relKicker: "تاریخچه نسخه‌ها",
    relTitle: "مسیر انتشارها",
    tlLatest: "آخرین نسخه",
    tlMore: "مشاهده بیشتر (۱۰ نسخه قبلی)",
    tlLess: "نمایش کمتر",
    rel218: [
      "<strong>محافظ مسیر نصب در اینستالر</strong>: بازنشانی خودکار مسیرهای محافظت‌شده (<code>Program Files</code> و <code>Windows</code>) به <code>C:\\NeoLocalServer</code> همراه با پیام راهنمای واضح برای جلوگیری از خطای نوشتن روی ویندوز ۱۰ و ۱۱.",
    ],
    rel217: [
      "<strong>کنترل‌های مینیمال داشبورد</strong>: ساده‌سازی دکمه‌های <code>Start All</code> و <code>Reload</code>، قرمز کردن <code>Stop All</code> و افزودن توضیح <code>Auto-starts on launch</code>.",
      "<strong>دکمه شات‌داون در تاپ‌بار</strong> همراه با پنجره تأیید برای توقف کامل تمام سرویس‌ها (از جمله External) و بستن برنامه.",
      "<strong>مینیمایز واقعی فقط در System Tray</strong>: مخفی‌شدن کامل از تسک‌بار هنگام Close یا Minimize همراه با تنظیم مستقل در <code>Settings → General</code>.",
    ],
    rel216: [
      "<strong>رفع خطای اجرا (<code>DirectWriteTextSystem</code>)</strong>: بیلدهای نهایی اکنون تمام شیدرهای DirectX را به‌صورت بایت‌کد ثابت <code>DXBC</code> درون فایل اجرایی قرار می‌دهند و هیچ وابستگی زمان اجرا به فایل‌های <code>.hlsl</code> ندارند.",
      "<strong>رفع مشکل آیکن فایل اجرایی در بیلد MSVC</strong>: اسکریپت <code>build.rs</code> اکنون <code>rc.exe</code> را از Windows SDK پیدا می‌کند و CI پیش از انتشار وجود <code>RT_ICON</code>، <code>RT_GROUP_ICON</code>، <code>RT_MANIFEST</code> و <code>DXBC</code> را بررسی می‌کند.",
    ],
    rel215: [
      "<strong>داشبورد <code>www/index.php</code> نسخه 2.6 هماهنگ با سایت رسمی</strong>: پس‌زمینه آرام، تاپ‌بار شیشه‌ای، کارت‌های دوحاشیه‌ای و بافت نویز ظریف روی کارت‌ها.",
      "اضافه شدن دکمه <strong>وب‌سایت رسمی</strong> در <code>Settings → About &amp; Updates</code> کنار GitHub Repo.",
      "<strong>دانلود مستقیم آخرین نسخه</strong> روی سایت بدون رفتن به صفحه Releases.",
    ],
    rel214: [
      "<strong>دانلود موازی ۶ کانکشنه</strong> با HTTP <code>Range</code>، نمایش سرعت زنده <code>MB/s</code> و نام دقیق مورد در حال دانلود (<code>[i/N]</code>).",
      "<strong>نصب و فعال‌سازی تک‌کلیک Xdebug</strong> کنار ionCube در <code>php.ini &amp; Extensions</code> (تشخیص خودکار TS/NTS و پورت 9003).",
      "امکان ویرایش نام پروفایل (<strong>Rename</strong>)، همگام‌سازی خودکار <strong>Auto-Start</strong> و تایتل‌بار هماهنگ با تم ویندوز.",
      "تاپ‌بار فقط‌آیکن، انتقال <code>LAN IP</code> زیر App RAM، نمایش نسخه کنار سرویس‌ها در Monitoring و <code>www/index.php</code> نسخه 2.4 با <strong>حالت LAN گوشی</strong>.",
    ],
    rel213: [
      "بازطراحی دوپنلی مدال <strong>نصب‌کننده ران تایم</strong> با دسته‌بندی واضح، کارت <strong>نسخه‌های نصب‌شده</strong> و لیست تفکیک‌شده نسخه‌های قابل نصب.",
      "گسترش کاتالوگ آنلاین: چند شاخه MariaDB (Rolling و LTS)، <strong>phpMyAdmin 5.2.3 و 6.0-dev Snapshot</strong> و نسخه‌های زنده Python.",
      "انتقال امن یک‌کلیک <strong>Transfer DBs</strong> بین نسخه‌های MariaDB/MySQL (دامپ SQL فقط‌خواندنی + پوشه <code>data/</code> مجزا و بکاپ).",
    ],
    rel212: [
      "هایلایت واضح انتخاب متن در تمام فیلدهای تک‌خطی و چندخطی (دراگ ماوس، دابل‌کلیک، میانبرهای کلیپ‌بورد).",
      "کپی یک‌کلیک <strong>نام دیتابیس</strong> در صفحه Databases.",
      "نصب و فعال‌سازی یک‌کلیک <strong>ionCube Loader</strong> در <code>Runtimes → PHP → php.ini &amp; Extensions</code>.",
    ],
    rel200: [
      "بازنویسی کامل با <strong>Rust خالص + GPUI</strong> (بدون WebView2 و Node.js، اینستالر ۴.۲۴ مگابایتی) با رندر سخت‌افزاری DirectX.",
      "آیکن‌های تمام‌رنگی و اورجینال برندها (<code>resvg</code>)، فونت‌های داخلی <strong>Inter</strong> و <strong>JetBrains Mono</strong> و برچسب رنگی استک سایت‌ها.",
      "نمودار زنده Sparkline و QR Code با رندر GPU در کنار گواهی Root CA یکپارچه برای HTTPS محلی بدون خطا.",
      "پشتیبانی کامل از تمام امکانات: تانل فوری کلودفلر، ۱۲ دسته رانتم، دیتابیس و phpMyAdmin، ویزارد مهاجرت و آیکن زنده System Tray.",
    ],
    rel120: [
      "اشتراک‌گذاری عمومی با <strong>Cloudflare Quick Tunnel</strong> (<code>*.trycloudflare.com</code>) + QR Code زنده بدون نیاز به اکانت.",
      "بازطراحی داشبورد داخلی <code>www/index.php</code> با جستجوی زنده، نمای کارتی/لیستی، آمار رانتم و آواتار رنگی پروژه‌ها.",
      "آیکن‌های رسمی برندها برای سرویس‌ها، دسترسی یک‌کلیک localhost و پیش‌تنظیم پیشنهادی PHP.",
      "ارتقای درجای NSIS بدون حذف نصب قبلی و با حفظ کامل پوشه‌های <code>www/</code>، <code>bin/</code> و <code>data/</code>.",
      "گسترش مدیریت دیتابیس با phpMyAdmin یک‌کلیک، اجرای HeidiSQL/CLI و تهیه بکاپ <code>.sql</code>.",
    ],
    rel111: [
      "ویزارد راه‌اندازی اولیه استک با دانلود آنلاین استک پیشنهادی و ایمپورت آفلاین از <code>C:\\laragon</code>.",
      "نصب‌کننده چندانتخابی رانتم‌ها با نمایش پیشرفت زنده (<code>در صف ← دانلود ← آماده</code>).",
      "پیکربندی خودکار و آماده به‌کار برای <code>php.ini</code>، <code>my.ini</code>، <code>config.inc.php</code> و آلیاس‌ها.",
      "تب اختصاصی <strong>phpMyAdmin</strong> در بخش رانتم‌ها برای مدیریت نسخه و فعال‌سازی آلیاس.",
    ],
    rel110: [
      "آیکن جدید Server Prism با طراحی تیتانیوم/کبالت و حرف N نامحسوس.",
      "تنظیم مسیر پیش‌فرض نصب Setup روی <code>C:\\NeoLocalServer</code>.",
      "آیکن رنگی زنده System Tray و منوی کلیک‌راست کامل و حرفه‌ای.",
      "آپدیتر خودکار از گیتهاب با نمایش تغییرات نسخه جدید پس از راه‌اندازی.",
      "بازطراحی تم‌ها با Obsidian Cobalt و Graphite Amber.",
    ],
    rel100: [
      "انتشار اولیه با Rust + Tauri 2 و مصرف رم ~38 MB.",
      "مدیریت Apache، Nginx، MariaDB (پیش‌فرض)، MySQL، PostgreSQL، MongoDB، Redis، Memcached و Mailpit.",
      "ویزارد مهاجرت Laragon / WAMP / XAMPP، گواهی Root CA HTTPS، پیش‌نمایش QR و باگ‌ترکر.",
    ],

    footerNote: "متن‌باز تحت لایسنس MIT",
    footerCredit:
      'توسعه داده شده توسط <a href="https://reza-nemati.ir" target="_blank" rel="noopener noreferrer">رضا نعمتی</a>',
  },
};

let lang = localStorage.getItem("nls-lang") || "en";
let theme = localStorage.getItem("nls-theme") || "dark";
let advisorMode = "fcgid";
let phpPresetOn = true;
let migSrc = "laragon";
let migMode = "link";
let tunnelCopiedTimer = null;
let latestReleaseTag = null;
let latestDownloadUrl = null;

const MIG_PRESETS = {
  laragon: { path: "C:\\laragon", sites: "34", phps: "3", dbs: "8" },
  wamp: { path: "C:\\wamp64", sites: "19", phps: "2", dbs: "5" },
  xampp: { path: "C:\\xampp", sites: "12", phps: "1", dbs: "4" },
};

function applyLang(next) {
  lang = next === "fa" ? "fa" : "en";
  localStorage.setItem("nls-lang", lang);
  const html = document.documentElement;
  html.setAttribute("lang", lang);
  html.setAttribute("dir", lang === "fa" ? "rtl" : "ltr");

  const dict = I18N[lang];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (dict[key] !== undefined) el.innerHTML = dict[key];
  });
  document.querySelectorAll("[data-i18n-list]").forEach((ul) => {
    const key = ul.getAttribute("data-i18n-list");
    if (Array.isArray(dict[key])) {
      ul.innerHTML = dict[key].map((item) => `<li>${item}</li>`).join("");
    }
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((input) => {
    const key = input.getAttribute("data-i18n-placeholder");
    if (dict[key] !== undefined) input.setAttribute("placeholder", dict[key]);
  });

  renderAdvisor();
  renderPhpPreset();
  renderMigration();
  updateSimState();
  updateTimelineToggleLabel();
  applyLatestDownloadUI();
}

function applyLatestDownloadUI() {
  if (latestDownloadUrl) {
    document.querySelectorAll(".js-direct-download").forEach((a) => {
      a.setAttribute("href", latestDownloadUrl);
    });
  }
  if (latestReleaseTag) {
    const heroSpan = document.querySelector('[data-i18n="ctaDownloadHero"]');
    if (heroSpan) {
      const clean = latestReleaseTag.replace(/^v/i, "");
      heroSpan.textContent = lang === "fa" ? `دانلود نسخه ${clean}` : `Download v${clean}`;
    }
  }
}

async function hydrateLatestDownload() {
  try {
    const resp = await fetch("https://api.github.com/repos/mr-shady/NeoLocalServer/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!resp.ok) return;
    const data = await resp.json();
    const asset = (data.assets || []).find((a) =>
      typeof a.name === "string" && /setup\.exe$/i.test(a.name) && a.browser_download_url
    );
    if (asset) {
      latestDownloadUrl = asset.browser_download_url;
      latestReleaseTag = data.tag_name || null;
      applyLatestDownloadUI();
    }
  } catch {
    // Keep static fallback URL pointing directly to v2.1.4 setup.exe
  }
}

function applyTheme(next) {
  theme = next === "light" ? "light" : "dark";
  localStorage.setItem("nls-theme", theme);
  document.documentElement.setAttribute("data-theme", theme);
}

document.getElementById("lang-toggle")?.addEventListener("click", () => {
  applyLang(lang === "en" ? "fa" : "en");
});
document.getElementById("theme-toggle")?.addEventListener("click", () => {
  applyTheme(theme === "dark" ? "light" : "dark");
});

// 1. Smart Runtime Advisor Interactive Switch
function renderAdvisor() {
  const buildEl = document.getElementById("advisor-build");
  const pkgEl = document.getElementById("advisor-pkg");
  const reasonEl = document.getElementById("advisor-reason");
  const dict = I18N[lang];
  if (!buildEl || !pkgEl || !reasonEl) return;

  if (advisorMode === "fcgid") {
    buildEl.textContent = "NTS x64";
    pkgEl.textContent = "PHP 8.4.5 VS17 x64 Non-Thread-Safe";
    reasonEl.textContent = dict.advisorReasonNts;
  } else {
    buildEl.textContent = "TS x64";
    pkgEl.textContent = "PHP 8.4.5 VS17 x64 Thread-Safe";
    reasonEl.textContent = dict.advisorReasonTs;
  }
}

document.querySelectorAll("[data-advisor-mode]").forEach((btn) => {
  btn.addEventListener("click", () => {
    advisorMode = btn.getAttribute("data-advisor-mode") || "fcgid";
    document.querySelectorAll("[data-advisor-mode]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    renderAdvisor();
  });
});

// 2. 1-Click Recommended PHP Config Toggle
function renderPhpPreset() {
  const btn = document.getElementById("php-preset-btn");
  const dict = I18N[lang];
  if (btn) {
    btn.classList.toggle("active", phpPresetOn);
    btn.textContent = phpPresetOn ? dict.phpPresetApplied : dict.phpPresetApply;
  }
  document.querySelectorAll("#php-ini-grid strong[data-rec]").forEach((el) => {
    el.textContent = phpPresetOn
      ? el.getAttribute("data-rec")
      : el.getAttribute("data-def");
  });
  document.querySelectorAll(".ext-strip .ext-chip").forEach((chip, i) => {
    chip.classList.toggle("on", phpPresetOn || i < 2);
  });
}

document.getElementById("php-preset-btn")?.addEventListener("click", () => {
  phpPresetOn = !phpPresetOn;
  renderPhpPreset();
});

// 3. Built-in Localhost Dashboard (www/index.php) Interactive Search + Grid/List Toggle
const lhSearch = document.getElementById("lh-search");
const lhProjects = document.getElementById("lh-projects");
lhSearch?.addEventListener("input", () => {
  const q = lhSearch.value.trim().toLowerCase();
  document.querySelectorAll("#lh-projects .bm-proj").forEach((card) => {
    const name = (card.getAttribute("data-name") || "").toLowerCase();
    card.classList.toggle("hidden", q.length > 0 && !name.includes(q));
  });
});

document.querySelectorAll("[data-lh-view]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const mode = btn.getAttribute("data-lh-view");
    document.querySelectorAll("[data-lh-view]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    if (lhProjects) {
      lhProjects.classList.toggle("grid-mode", mode === "grid");
      lhProjects.classList.toggle("list-mode", mode === "list");
    }
  });
});

// 4. Cloudflare Quick Tunnel URL Copy Demo
const copyTunnelBtn = document.getElementById("copy-tunnel-btn");
copyTunnelBtn?.addEventListener("click", () => {
  const url = document.getElementById("tunnel-url-text")?.textContent || "";
  if (navigator.clipboard?.writeText && url) {
    navigator.clipboard.writeText(url).catch(() => {});
  }
  copyTunnelBtn.textContent = I18N[lang].tunCopied;
  if (tunnelCopiedTimer) clearTimeout(tunnelCopiedTimer);
  tunnelCopiedTimer = setTimeout(() => {
    copyTunnelBtn.textContent = I18N[lang].tunCopy;
  }, 1800);
});

// 5. Migration Wizard Interactive Source & Mode Switcher
function renderMigration() {
  const preset = MIG_PRESETS[migSrc] || MIG_PRESETS.laragon;
  const pathEl = document.getElementById("mig-src-path");
  const sitesEl = document.getElementById("mig-sites");
  const phpsEl = document.getElementById("mig-phps");
  const dbsEl = document.getElementById("mig-dbs");
  const noteEl = document.getElementById("mig-note");
  const dict = I18N[lang];

  if (pathEl) pathEl.textContent = preset.path;
  if (sitesEl) sitesEl.textContent = preset.sites;
  if (phpsEl) phpsEl.textContent = preset.phps;
  if (dbsEl) dbsEl.textContent = preset.dbs;
  if (noteEl) {
    noteEl.textContent = migMode === "link" ? dict.migNoteLink : dict.migNoteCopy;
  }
}

document.querySelectorAll("[data-mig-src]").forEach((btn) => {
  btn.addEventListener("click", () => {
    migSrc = btn.getAttribute("data-mig-src") || "laragon";
    document.querySelectorAll("[data-mig-src]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    renderMigration();
  });
});

document.querySelectorAll("[data-mig-mode]").forEach((btn) => {
  btn.addEventListener("click", () => {
    migMode = btn.getAttribute("data-mig-mode") || "link";
    document.querySelectorAll("[data-mig-mode]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    renderMigration();
  });
});

// 6. Interactive Live System Tray Status Beacon Simulator
const simButtons = document.querySelectorAll("[data-sim-svc]");
function updateSimState() {
  const total = simButtons.length;
  const active = document.querySelectorAll("[data-sim-svc].on").length;
  const dot = document.getElementById("sim-dot");
  const heroBeacon = document.getElementById("floating-beacon");
  const label = document.getElementById("sim-status");
  const dict = I18N[lang];

  let cls = "slate";
  let text = dict.simStopped;
  if (active === total) {
    cls = "emerald";
    text = dict.simAll;
  } else if (active > 0) {
    cls = "amber";
    text = `${dict.simPartial} (${active}/${total})`;
  }
  if (dot) dot.className = `tray-beacon ${cls}`;
  if (heroBeacon) heroBeacon.className = `tray-beacon ${cls}`;
  if (label) label.textContent = text;
}

simButtons.forEach((btn) => {
  btn.addEventListener("click", () => {
    btn.classList.toggle("on");
    updateSimState();
  });
});

// 7. Scroll choreography reveals via IntersectionObserver (no continuous scroll reflow)
const observer = new IntersectionObserver(
  (entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add("in");
        observer.unobserve(e.target);
      }
    });
  },
  { threshold: 0.12 }
);
document.querySelectorAll(".reveal").forEach((el) => observer.observe(el));

// 8. Multi-plane GPU-safe Lerp parallax (transform: translate3d only)
const stage = document.getElementById("parallax-stage");
const planes = document.querySelectorAll(".p-plane");
let targetX = 0;
let targetY = 0;
let curX = 0;
let curY = 0;
let scrollYVal = 0;
let curScrollY = 0;
const prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

if (!prefersReduced && stage && window.innerWidth > 960) {
  window.addEventListener(
    "pointermove",
    (ev) => {
      const rect = stage.getBoundingClientRect();
      targetX = (ev.clientX - (rect.left + rect.width / 2)) / rect.width;
      targetY = (ev.clientY - (rect.top + rect.height / 2)) / rect.height;
    },
    { passive: true }
  );
  window.addEventListener(
    "scroll",
    () => {
      scrollYVal = Math.min(window.scrollY, 900);
    },
    { passive: true }
  );

  function tick() {
    curX += (targetX - curX) * 0.08;
    curY += (targetY - curY) * 0.08;
    curScrollY += (scrollYVal - curScrollY) * 0.08;
    planes.forEach((p) => {
      const depth = parseFloat(p.getAttribute("data-depth") || "0.05");
      const scrollFactor = parseFloat(p.getAttribute("data-scroll-y") || "0");
      const tx = curX * depth * 120;
      const ty = curY * depth * 120 + curScrollY * scrollFactor;
      if (p.classList.contains("plane-back")) {
        p.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0) rotateY(${(curX * 4).toFixed(2)}deg) rotateX(${(-curY * 3).toFixed(2)}deg)`;
      } else {
        p.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`;
      }
    });
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}

applyTheme(theme);
applyLang(lang);

// 9. Release timeline collapse toggle (latest 2 visible, older behind View more)
function updateTimelineToggleLabel() {
  const tl = document.getElementById("release-timeline");
  const btn = document.getElementById("timeline-toggle");
  const lbl = document.getElementById("timeline-toggle-label");
  if (!tl || !btn || !lbl) return;
  const expanded = tl.classList.contains("is-expanded");
  btn.setAttribute("aria-expanded", String(expanded));
  lbl.textContent = expanded ? I18N[lang].tlLess : I18N[lang].tlMore;
}
document.getElementById("timeline-toggle")?.addEventListener("click", () => {
  const tl = document.getElementById("release-timeline");
  if (!tl) return;
  tl.classList.toggle("is-expanded");
  updateTimelineToggleLabel();
  if (tl.classList.contains("is-expanded")) {
    tl.querySelectorAll(".tl-older").forEach((el) => el.classList.add("in"));
  }
});
updateTimelineToggleLabel();
hydrateLatestDownload();
