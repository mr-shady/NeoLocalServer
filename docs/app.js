// NeoLocalServer Website — Bilingual EN/FA + Dark/Light + Lerp Multi-Plane Parallax + Live Tray Sim

const I18N = {
  en: {
    navStack: "Architecture",
    navCompare: "Compare",
    navReleases: "Releases",
    ctaDownload: "Download",
    ctaSource: "View Source",
    heroEyebrow: "v1.1.0 • RUST & TAURI 2 • WINDOWS X64",
    heroTitle: "Local servers,<br />machined for speed.",
    heroSub: "Native Windows workstation for multi-PHP, MariaDB, trusted HTTPS, live telemetry, and instant Laragon migration at 38 MB RAM.",
    floatRam: "Memory Footprint",
    floatSsl: "Trusted Local Root CA • TLS 1.3",
    floatTray: "System Tray Live",
    mBinary: "Release Binary",
    mRam: "Working Set RAM",
    mRoot: "Default Install Root",
    mUpdater: "GitHub Auto-Update",
    bentoTitle: "Engineered for daily craft",
    bentoSub: "Every component works as one cohesive native workstation without touching your existing setup.",
    simTitle: "Live Tray Status Beacon",
    simSub: "Toggle services below to see how the taskbar tray icon changes color in real time.",
    simAll: "All Running",
    simPartial: "Partial",
    simStopped: "Stopped",
    migTitle: "Zero-Copy Migration",
    migSub: "Import from Laragon, WAMP, or XAMPP — link in place or copy safely with automatic MariaDB datadir rewriting.",
    watchTitle: "Auto-Watch & Config Editors",
    watchSub: "Detects new folders in <code>www/</code> automatically. Includes 1-click Windows <code>hosts</code> editor and Apache <code>sites-enabled</code> editor with <code>httpd -t</code> validation.",
    dbgTitle: "Debug Center & Bug Tracker",
    dbgSub: "Structured PHP/Apache/MySQL log parser, Xdebug controls, <code>php -l</code> upgrade checks, and 1-click log-to-ticket capture.",
    updTitle: "GitHub Auto-Updater",
    updSub: "Checks GitHub Releases automatically, downloads and launches the NSIS upgrade, and displays What's New after restart.",
    cmpTitle: "Built beyond legacy stacks",
    cmpColCap: "Capability",
    c1: "Rust + Tauri 2 native engine",
    c2: "Zero-copy Laragon link mode",
    c3: "Color-coded dynamic tray beacon",
    c4: "Inline hosts & Apache VHost editor",
    c5: "Per-site Bug Tracker & log capture",
    c6: "GitHub Auto-Updater + Changelog",
    relTitle: "Release timeline",
    tlLatest: "Latest",
    footerNote: "Open source under MIT • Crafted with Rust, Tauri 2, and precision motion.",
    rel110: [
      "New machined Server Prism app icon with subtle negative-space N.",
      "Default Windows Setup install directory set to <code>C:\\NeoLocalServer</code>.",
      "Color-coded dynamic System Tray icon and full pro right-click menu.",
      "Built-in GitHub Auto-Updater with automatic What's New release notes.",
      "Cobalt & Titanium theme overhaul replacing green defaults.",
      "Motion-choreographed bilingual (EN / فارسی) parallax website.",
    ],
    rel100: [
      "Initial Rust + Tauri 2 release (~38 MB RAM footprint).",
      "Apache, Nginx, MariaDB (default), Redis, Memcached, Mailpit management.",
      "Laragon / WAMP / XAMPP Migration Wizard, Root CA HTTPS, QR preview, and Bug Tracker.",
    ],
  },
  fa: {
    navStack: "معماری",
    navCompare: "مقایسه",
    navReleases: "انتشارها",
    ctaDownload: "دانلود",
    ctaSource: "سورس‌کد",
    heroEyebrow: "نسخه 1.1.0 • RUST و TAURI 2 • ویندوز 64 بیتی",
    heroTitle: "سرور لوکال،<br />مهندسی‌شده برای سرعت.",
    heroSub: "محیط توسعه بومی ویندوز با چند نسخه PHP، MariaDB، HTTPS معتبر، پایش زنده و مهاجرت فوری از لاراگون با مصرف رم 38 مگابایت.",
    floatRam: "مصرف حافظه رم",
    floatSsl: "گواهی Root CA معتبر • TLS 1.3",
    floatTray: "آیکن زنده System Tray",
    mBinary: "حجم فایل اجرایی",
    mRam: "مصرف رم واقعی",
    mRoot: "مسیر پیش‌فرض نصب",
    mUpdater: "آپدیت خودکار گیتهاب",
    bentoTitle: "ساخته‌شده برای کار حرفه‌ای روزمره",
    bentoSub: "هر بخش مانند یک ابزار یکپارچه و دقیق کنار هم کار می‌کند، بدون اینکه فایل‌های قبلی شما تغییر کند.",
    simTitle: "نشانگر رنگی زنده System Tray",
    simSub: "سرویس‌های زیر را خاموش و روشن کنید تا تغییر رنگ آیکن تسک‌بار را زنده ببینید.",
    simAll: "همه فعال",
    simPartial: "فعال جزئی",
    simStopped: "متوقف",
    migTitle: "مهاجرت بدون کپی (Zero-Copy)",
    migSub: "انتقال از Laragon، WAMP یا XAMPP — اتصال درجا یا کپی امن با بازنویسی خودکار مسیر datadir در MariaDB.",
    watchTitle: "پایش خودکار و ویرایشگر کانفیگ",
    watchSub: "تشخیص خودکار پروژه‌های جدید در <code>www/</code> به‌همراه ویرایشگر یک‌کلیک فایل <code>hosts</code> و <code>sites-enabled</code> آپاچی با تست <code>httpd -t</code>.",
    dbgTitle: "مرکز دیباگ و مدیریت باگ",
    dbgSub: "پارسر ساختاریافته لاگ PHP/Apache/MySQL، تنظیم Xdebug، اسکن سازگاری <code>php -l</code> و تبدیل خطا به تیکت باگ.",
    updTitle: "آپدیت خودکار از گیتهاب",
    updSub: "بررسی خودکار Releases در گیتهاب، دانلود و اجرای نصب‌کننده، و نمایش تغییرات نسخه جدید پس از راه‌اندازی.",
    cmpTitle: "یک گام فراتر از ابزارهای قدیمی",
    cmpColCap: "قابلیت",
    c1: "هسته بومی Rust + Tauri 2",
    c2: "اتصال درجا بدون کپی به لاراگون",
    c3: "آیکن رنگی زنده System Tray",
    c4: "ویرایشگر داخلی hosts و VHost آپاچی",
    c5: "سیستم تیکت باگ اختصاصی هر سایت",
    c6: "آپدیت خودکار و نمایش تغییرات نسخه",
    relTitle: "تاریخچه نسخه‌ها",
    tlLatest: "آخرین نسخه",
    footerNote: "متن‌باز تحت لایسنس MIT • ساخته‌شده با Rust، Tauri 2 و موشن دقیق.",
    rel110: [
      "آیکن جدید Server Prism با طرح تیتانیوم/کبالت و حرف N نامحسوس.",
      "تنظیم مسیر پیش‌فرض نصب Setup روی <code>C:\\NeoLocalServer</code>.",
      "آیکن System Tray رنگی هوشمند و منوی کلیک‌راست حرفه‌ای.",
      "بررسی و نصب خودکار آپدیت از گیتهاب + نمایش تغییرات نسخه جدید.",
      "بازطراحی کامل تم‌ها با Obsidian Cobalt و Graphite Amber به‌جای تم سبز.",
      "سایت دو‌زبانه فارسی و انگلیسی با پارالکس و انیمیشن‌های روان.",
    ],
    rel100: [
      "انتشار اولیه با Rust + Tauri 2 و مصرف رم ~38 MB.",
      "مدیریت Apache، Nginx، MariaDB (پیش‌فرض)، Redis، Memcached و Mailpit.",
      "ویزارد مهاجرت از Laragon/WAMP/XAMPP، HTTPS محلی، QR Code و Bug Tracker.",
    ],
  },
};

let lang = localStorage.getItem("nls-lang") || "en";
let theme = localStorage.getItem("nls-theme") || "dark";

function applyLang(next) {
  lang = next;
  localStorage.setItem("nls-lang", lang);
  const html = document.documentElement;
  html.setAttribute("lang", lang);
  html.setAttribute("dir", lang === "fa" ? "rtl" : "ltr");
  const dict = I18N[lang];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (dict[key]) el.innerHTML = dict[key];
  });
  document.querySelectorAll("[data-i18n-list]").forEach((ul) => {
    const key = ul.getAttribute("data-i18n-list");
    if (Array.isArray(dict[key])) {
      ul.innerHTML = dict[key].map((item) => `<li>${item}</li>`).join("");
    }
  });
  updateSimState();
}

function applyTheme(next) {
  theme = next;
  localStorage.setItem("nls-theme", theme);
  document.documentElement.setAttribute("data-theme", theme);
}

document.getElementById("lang-toggle")?.addEventListener("click", () => {
  applyLang(lang === "en" ? "fa" : "en");
});
document.getElementById("theme-toggle")?.addEventListener("click", () => {
  applyTheme(theme === "dark" ? "light" : "dark");
});

// Interactive Live System Tray Status Beacon Simulator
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

// Scroll choreography reveals via IntersectionObserver (no continuous scroll reflow)
const observer = new IntersectionObserver(
  (entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add("in");
        observer.unobserve(e.target);
      }
    });
  },
  { threshold: 0.14 }
);
document.querySelectorAll(".reveal").forEach((el) => observer.observe(el));

// Multi-plane GPU-safe Lerp parallax (transform: translate3d only)
const stage = document.getElementById("parallax-stage");
const planes = document.querySelectorAll(".p-plane");
let targetX = 0, targetY = 0, curX = 0, curY = 0;
let scrollYVal = 0, curScrollY = 0;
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
