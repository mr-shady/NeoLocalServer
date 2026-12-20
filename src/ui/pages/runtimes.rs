use crate::core::config::ServicePortConfig;
use crate::core::{debug, open_in_explorer, open_url, runtime_installer};
use crate::ui::app::{ActiveModal, NeoApp, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_primary_icon, btn_small_icon, btn_surface_icon, card, icon, icon_btn, pill,
    toggle_switch,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use std::path::Path;

const CATEGORIES: &[(&str, &str)] = &[
    ("apache", "Apache"),
    ("php", "PHP"),
    ("mysql", "MariaDB / MySQL"),
    ("phpmyadmin", "phpMyAdmin"),
    ("nginx", "Nginx"),
    ("postgresql", "PostgreSQL"),
    ("mongodb", "MongoDB"),
    ("redis", "Redis"),
    ("memcached", "Memcached"),
    ("mailpit", "Mailpit"),
    ("nodejs", "Node.js"),
    ("python", "Python"),
];

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let profile = app.config.active_profile().clone();
    let cat = app.runtime_category.as_str();

    let mut root = div().flex().flex_col().gap(px(16.));

    // Header
    root = root.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Runtimes & Services"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Install, switch, and configure every engine ready to use."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        btn_surface_icon("rt-wizard-btn", "sparkles", "Setup Wizard", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::StackWizard);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        btn_primary_icon("rt-add-btn", "plus", "Add Runtime / Module", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::AddRuntime);
                                cx.notify();
                            }),
                        ),
                    ),
            ),
    );

    // Category Tabs with Official Brand SVGs
    let mut tabs = div().flex().flex_wrap().gap(px(7.));
    for (cid, label) in CATEGORIES {
        let active = cat == *cid;
        let count = match *cid {
            "apache" => app.discovery.apache.len(),
            "php" => app.discovery.php.len(),
            "mysql" => app.discovery.mysql.len(),
            "phpmyadmin" => app.discovery.phpmyadmin.len(),
            "nginx" => app.discovery.nginx.len(),
            "postgresql" => app.discovery.postgresql.len(),
            "mongodb" => app.discovery.mongodb.len(),
            "redis" => app.discovery.redis.len(),
            "memcached" => app.discovery.memcached.len(),
            "mailpit" => app.discovery.mailpit.len(),
            "nodejs" => app.discovery.nodejs.len(),
            "python" => app.discovery.python.len(),
            _ => 0,
        };
        let cid_owned = (*cid).to_string();
        tabs = tabs.child(
            div()
                .id(SharedString::from(format!("rt-tab-{cid}")))
                .px(px(10.))
                .py(px(6.5))
                .rounded(px(9.))
                .cursor_pointer()
                .bg(if active { p.accent_soft } else { p.card })
                .border_1()
                .border_color(if active { p.accent } else { p.border })
                .flex()
                .items_center()
                .gap(px(7.))
                .hover(move |s| {
                    if active {
                        s.bg(p.accent_soft_hover)
                    } else {
                        s.bg(p.hover).border_color(p.border_strong)
                    }
                })
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.runtime_category = cid_owned.clone();
                    cx.notify();
                }))
                .child(brand_icon(cid, None, 22., p))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if active { p.accent } else { p.text })
                        .child(*label),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(10.5))
                        .text_color(p.muted)
                        .child(SharedString::from(count.to_string())),
                ),
        );
    }
    root = root.child(tabs);

    // Smart System Advisor
    if let Some(guide) = app.recs.guidance.iter().find(|g| g.category == cat) {
        let url = guide.official_url.clone();
        root = root.child(
            card(p)
                .px(px(16.))
                .py(px(12.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(brand_icon(cat, None, 36., p))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(3.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child(SharedString::from(format!(
                                                    "Recommended: {}",
                                                    guide.recommended_build
                                                ))),
                                        )
                                        .child(pill(
                                            SharedString::from(format!(
                                                "{} • {}",
                                                app.recs.os_arch, app.recs.vc_runtime
                                            )),
                                            p.accent_soft,
                                            p.accent,
                                            p.accent,
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.muted)
                                        .child(SharedString::from(guide.reason.clone())),
                                ),
                        ),
                )
                .child(
                    btn_surface_icon(
                        "rt-official-link",
                        "external-link",
                        SharedString::from(format!("Official: {}", guide.official_label)),
                        p,
                    )
                    .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                        open_url(&url);
                    })),
                ),
        );
    }

    // Service Configuration Card for daemon categories
    let is_daemon = matches!(
        cat,
        "apache" | "nginx" | "mysql" | "postgresql" | "mongodb" | "redis" | "memcached" | "mailpit"
    );
    if is_daemon {
        let default_port: u16 = match cat {
            "apache" => 80,
            "nginx" => 8080,
            "mysql" => 3306,
            "postgresql" => 5432,
            "mongodb" => 27017,
            "redis" => 6379,
            "memcached" => 11211,
            "mailpit" => 1025,
            _ => 8080,
        };
        let svc_cfg = profile.services.get(cat).cloned().unwrap_or(ServicePortConfig {
            enabled: false,
            port: default_port,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: if cat == "mailpit" { Some(8025) } else { None },
        });
        let svc_status = app.services.iter().find(|s| s.id == cat);
        let is_running = svc_status.map(|s| s.running).unwrap_or(false);
        let cat_tog_en = cat.to_string();
        let cat_tog_run = cat.to_string();
        let cat_port_dec = cat.to_string();
        let cat_port_inc = cat.to_string();
        let data_hint = match cat {
            "postgresql" => Some(format!("Data dir: {}\\data\\postgresql  (auto initdb on first start)", profile.root_dir)),
            "mongodb" => Some(format!("Data dir: {}\\data\\mongodb  (auto dbpath on first start)", profile.root_dir)),
            "mysql" => Some(format!("Data dir: {}  (MariaDB preferred by default)", profile.data_dir)),
            "apache" => Some(format!("Config dir: {}\\etc\\apache2\\sites-enabled", profile.root_dir)),
            "nginx" => Some(format!("Config dir: {}\\etc\\nginx\\sites-enabled", profile.root_dir)),
            _ => None,
        };

        root = root.child(
            card(p)
                .px(px(16.))
                .py(px(14.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child("Service Configuration"),
                                )
                                .child(if is_running {
                                    pill("Running", p.success_soft, p.success, p.success)
                                } else {
                                    pill("Stopped", p.elevated, p.muted, p.border)
                                }),
                        )
                        .when_some(data_hint, |el, h| {
                            el.child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(11.5))
                                    .text_color(p.muted)
                                    .child(SharedString::from(h)),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(div().text_size(px(12.)).text_color(p.muted).child("Port"))
                                .child(icon_btn("rt-port-dec", "minus", p).on_click(cx.listener(
                                    move |this, _ev, _w, cx| {
                                        let mut cfg = this.core.get_config();
                                        let entry = cfg
                                            .active_profile_mut()
                                            .services
                                            .entry(cat_port_dec.clone())
                                            .or_insert(ServicePortConfig {
                                                enabled: true,
                                                port: default_port,
                                                ssl_port: None,
                                                ssl_enabled: false,
                                                ui_port: None,
                                            });
                                        if entry.port > 1 {
                                            entry.port -= 1;
                                        }
                                        let _ = this.core.save_config(cfg);
                                        this.refresh_all(cx);
                                    },
                                )))
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .px(px(9.))
                                        .py(px(4.))
                                        .rounded(px(6.))
                                        .bg(p.input_bg)
                                        .border_1()
                                        .border_color(p.border)
                                        .text_size(px(12.))
                                        .text_color(p.text)
                                        .child(SharedString::from(svc_cfg.port.to_string())),
                                )
                                .child(icon_btn("rt-port-inc", "plus", p).on_click(cx.listener(
                                    move |this, _ev, _w, cx| {
                                        let mut cfg = this.core.get_config();
                                        let entry = cfg
                                            .active_profile_mut()
                                            .services
                                            .entry(cat_port_inc.clone())
                                            .or_insert(ServicePortConfig {
                                                enabled: true,
                                                port: default_port,
                                                ssl_port: None,
                                                ssl_enabled: false,
                                                ui_port: None,
                                            });
                                        if entry.port < 65534 {
                                            entry.port += 1;
                                        }
                                        let _ = this.core.save_config(cfg);
                                        this.refresh_all(cx);
                                    },
                                ))),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(div().text_size(px(12.)).text_color(p.muted).child("Auto-Start"))
                                .child(
                                    toggle_switch("rt-svc-enable", svc_cfg.enabled, p).on_click(
                                        cx.listener(move |this, _ev, _w, cx| {
                                            let mut cfg = this.core.get_config();
                                            let entry = cfg
                                                .active_profile_mut()
                                                .services
                                                .entry(cat_tog_en.clone())
                                                .or_insert(ServicePortConfig {
                                                    enabled: false,
                                                    port: default_port,
                                                    ssl_port: None,
                                                    ssl_enabled: false,
                                                    ui_port: None,
                                                });
                                            entry.enabled = !entry.enabled;
                                            let _ = this.core.save_config(cfg);
                                            this.refresh_all(cx);
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            btn_primary_icon(
                                "rt-svc-run",
                                if is_running { "square" } else { "play" },
                                if is_running { "Stop" } else { "Start" },
                                p,
                            )
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.toggle_service_async(cat_tog_run.clone(), cx);
                            })),
                        ),
                ),
        );
    }

    // phpMyAdmin special controls
    if cat == "phpmyadmin" {
        let pma_installed = app.is_phpmyadmin_installed();
        let pma_enabled = profile.phpmyadmin_enabled;
        root = root.child(
            card(p)
                .px(px(16.))
                .py(px(14.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(brand_icon("phpmyadmin", None, 36., p))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child("phpMyAdmin Web Alias (/phpmyadmin)"),
                                        )
                                        .child(if !pma_installed {
                                            pill("Not installed", p.warning_soft, p.warning, p.warning)
                                        } else if pma_enabled {
                                            pill("Ready", p.success_soft, p.success, p.success)
                                        } else {
                                            pill("Disabled", p.elevated, p.muted, p.border)
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.muted)
                                        .child(if pma_installed {
                                            "Auto-mounted on Apache & Nginx with PHP 8.4 deprecation guard & local root login."
                                        } else {
                                            "Not installed in this workspace yet. Install phpMyAdmin to enable /phpmyadmin on Apache & Nginx."
                                        }),
                                ),
                        ),
                )
                .child(if !pma_installed {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            btn_primary_icon("pma-install", "download", "Install phpMyAdmin", p)
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    if let Some(pma_cat) =
                                        this.catalog.iter().find(|c| c.category == "phpmyadmin")
                                    {
                                        this.selected_catalog_ids.insert(pma_cat.id.clone());
                                    }
                                    this.add_runtime_tab = "catalog".into();
                                    this.active_modal = Some(ActiveModal::AddRuntime);
                                    cx.notify();
                                })),
                        )
                } else {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            toggle_switch("pma-toggle", pma_enabled, p).on_click(cx.listener(
                                move |this, _ev, _w, cx| {
                                    if let Err(e) = this.core.toggle_phpmyadmin(!pma_enabled) {
                                        this.push_toast(ToastKind::Error, e, cx);
                                    } else {
                                        this.refresh_all(cx);
                                        this.push_toast(
                                            ToastKind::Success,
                                            "Updated phpMyAdmin alias. Reload web server to apply.",
                                            cx,
                                        );
                                    }
                                },
                            )),
                        )
                        .child(
                            btn_surface_icon("pma-regen", "rotate-ccw", "Regenerate Config", p)
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    match this.core.configure_phpmyadmin_now() {
                                        Ok(m) => this.push_toast(ToastKind::Success, m, cx),
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                })),
                        )
                        .child(
                            btn_primary_icon("pma-open", "external-link", "Open phpMyAdmin", p)
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.open_or_prompt_phpmyadmin(None, cx);
                                })),
                        )
                }),
        );
    }

    // Installed versions grid
    let entries = match cat {
        "apache" => &app.discovery.apache,
        "php" => &app.discovery.php,
        "mysql" => &app.discovery.mysql,
        "phpmyadmin" => &app.discovery.phpmyadmin,
        "nginx" => &app.discovery.nginx,
        "postgresql" => &app.discovery.postgresql,
        "mongodb" => &app.discovery.mongodb,
        "redis" => &app.discovery.redis,
        "memcached" => &app.discovery.memcached,
        "mailpit" => &app.discovery.mailpit,
        "nodejs" => &app.discovery.nodejs,
        "python" => &app.discovery.python,
        _ => &app.discovery.apache,
    };

    if entries.is_empty() {
        root = root.child(
            card(p)
                .p(px(28.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.))
                .child(brand_icon(cat, None, 44., p))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(SharedString::from(format!("No {cat} versions installed yet"))),
                )
                .child(
                    btn_primary_icon("rt-empty-add", "download", "Download or Install Local ZIP", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.active_modal = Some(ActiveModal::AddRuntime);
                            cx.notify();
                        })),
                ),
        );
    } else {
        let mut grid = div().flex().flex_wrap().gap(px(12.));
        for entry in entries {
            let fname = entry.folder_name.clone();
            let path = entry.path.clone();
            let path_rec = entry.path.clone();
            let cat_act = cat.to_string();
            let is_active = entry.is_active;

            let c = card(p)
                .w(px(300.))
                .flex_grow()
                .min_w(px(265.))
                .p(px(14.))
                .border_color(if is_active { p.accent } else { p.border })
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(10.))
                                .flex_1()
                                .min_w(px(0.))
                                .child(brand_icon(cat, entry.engine.as_deref(), 36., p))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w(px(0.))
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(SharedString::from(entry.folder_name.clone())),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .flex_wrap()
                                                .gap(px(5.))
                                                .child(
                                                    div()
                                                        .font_family("JetBrains Mono")
                                                        .text_size(px(11.))
                                                        .text_color(p.muted)
                                                        .child(SharedString::from(format!(
                                                            "v{}",
                                                            entry.version
                                                        ))),
                                                )
                                                .when_some(entry.thread_safe, |el, ts| {
                                                    el.child(pill(
                                                        if ts { "TS" } else { "NTS" },
                                                        p.accent_soft,
                                                        p.accent,
                                                        p.accent,
                                                    ))
                                                })
                                                .when_some(entry.engine.clone(), |el, eng| {
                                                    el.child(pill(
                                                        SharedString::from(eng.to_uppercase()),
                                                        p.elevated,
                                                        p.text_secondary,
                                                        p.border,
                                                    ))
                                                }),
                                        ),
                                ),
                        )
                        .when(is_active, |el| {
                            el.child(pill("Active", p.success_soft, p.success, p.success))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.))
                        .when(!is_active, |el| {
                            let f_act = fname.clone();
                            let c_act = cat_act.clone();
                            el.child(
                                btn_primary_icon(
                                    SharedString::from(format!("rt-use-{fname}")),
                                    "check",
                                    "Set Active",
                                    p,
                                )
                                .py(px(4.5))
                                .px(px(9.))
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    let res = if c_act == "phpmyadmin" {
                                        this.core.set_active_phpmyadmin(&f_act)
                                    } else {
                                        this.core.set_active_version(&c_act, &f_act)
                                    };
                                    match res {
                                        Ok(_) => {
                                            this.refresh_all(cx);
                                            this.push_toast(
                                                ToastKind::Success,
                                                format!("Activated {f_act}."),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                })),
                            )
                        })
                        .when(cat == "php", |el| {
                            el.child(
                                btn_small_icon(
                                    SharedString::from(format!("rt-phprec-{fname}")),
                                    "sparkles",
                                    "Apply Recommended",
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    let prof = this.core.active_profile();
                                    match runtime_installer::configure_php_ready(
                                        Path::new(&path_rec),
                                        Path::new(&prof.root_dir),
                                    ) {
                                        Ok(_) => {
                                            this.selected_php_dir = path_rec.clone();
                                            this.reload_php_ini(cx);
                                            this.push_toast(
                                                ToastKind::Success,
                                                "Applied recommended php.ini & extensions.",
                                                cx,
                                            );
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                })),
                            )
                        })
                        .child(
                            btn_small_icon(
                                SharedString::from(format!("rt-dir-{fname}")),
                                "folder-open",
                                "Open Folder",
                                p,
                            )
                            .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                let _ = open_in_explorer(&path);
                            })),
                        ),
                );
            grid = grid.child(c);
        }
        root = root.child(grid);
    }

    // PHP INI & Extensions Editor Panel
    if cat == "php" && !app.discovery.php.is_empty() {
        let ext_q = app
            .ext_search_input
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let php_dir_cur = app.selected_php_dir.clone();

        let mut php_panel = card(p)
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("sliders-horizontal", 15., p.accent))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child("php.ini & Extensions"),
                            )
                            .children(app.discovery.php.iter().map(|r| {
                                let rpath = r.path.clone();
                                let sel = rpath == php_dir_cur;
                                div()
                                    .id(SharedString::from(format!("php-pick-{}", r.folder_name)))
                                    .px(px(8.5))
                                    .py(px(4.))
                                    .rounded(px(6.))
                                    .cursor_pointer()
                                    .bg(if sel { p.accent } else { p.elevated })
                                    .text_color(if sel { p.accent_text } else { p.text })
                                    .text_size(px(11.5))
                                    .font_family("JetBrains Mono")
                                    .hover(move |s| if sel { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.selected_php_dir = rpath.clone();
                                        this.reload_php_ini(cx);
                                        cx.notify();
                                    }))
                                    .child(SharedString::from(format!("v{}", r.version)))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child({
                                let pdir = php_dir_cur.clone();
                                btn_surface_icon(
                                    "php-apply-rec",
                                    "sparkles",
                                    "Apply Recommended Defaults",
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    let prof = this.core.active_profile();
                                    match runtime_installer::configure_php_ready(
                                        Path::new(&pdir),
                                        Path::new(&prof.root_dir),
                                    ) {
                                        Ok(_) => {
                                            this.reload_php_ini(cx);
                                            this.push_toast(
                                                ToastKind::Success,
                                                "Applied recommended PHP directives & extensions.",
                                                cx,
                                            );
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                }))
                            })
                            .child(
                                btn_primary_icon("php-save-ini", "save", "Save Directives", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.save_php_ini_settings(cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().text_size(px(11.)).text_color(p.muted).child("memory_limit"))
                            .child(app.php_mem_input.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.muted)
                                    .child("upload_max_filesize"),
                            )
                            .child(app.php_upload_input.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().text_size(px(11.)).text_color(p.muted).child("post_max_size"))
                            .child(app.php_post_input.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.muted)
                                    .child("max_execution_time"),
                            )
                            .child(app.php_exec_input.clone()),
                    ),
            );

        if let Some(ref ini) = app.php_ini {
            let exts: Vec<_> = ini
                .extensions
                .iter()
                .filter(|e| ext_q.is_empty() || e.name.to_ascii_lowercase().contains(&ext_q))
                .collect();

            php_panel = php_panel
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(div().w(px(280.)).child(app.ext_search_input.clone()))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(p.muted)
                                .child(SharedString::from(format!(
                                    "{} / {} enabled",
                                    ini.extensions.iter().filter(|e| e.enabled).count(),
                                    ini.extensions.len()
                                ))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(7.))
                        .children(exts.into_iter().map(|ext| {
                            let ename = ext.name.clone();
                            let enabled = ext.enabled;
                            let pdir = php_dir_cur.clone();
                            div()
                                .id(SharedString::from(format!("ext-tog-{ename}")))
                                .px(px(10.))
                                .py(px(5.5))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(if enabled { p.success_soft } else { p.elevated })
                                .border_1()
                                .border_color(if enabled { p.success } else { p.border })
                                .text_color(if enabled { p.success } else { p.text })
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .hover(move |s| s.border_color(p.border_strong))
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    match debug::toggle_php_extension(
                                        Path::new(&pdir),
                                        &ename,
                                        !enabled,
                                    ) {
                                        Ok(_) => {
                                            this.reload_php_ini(cx);
                                            cx.notify();
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                }))
                                .when(enabled, |el| el.child(icon("check", 12., p.success)))
                                .child(SharedString::from(ext.name.clone()))
                        })),
                );
        }

        root = root.child(php_panel);
    }

    root
}
