use crate::core::config::ServicePortConfig;
use crate::core::{debug, open_in_explorer, open_url, runtime_installer};
use crate::ui::app::{ActiveModal, NeoApp, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_accent_soft, btn_loading, btn_primary_icon, btn_small_icon, btn_surface_icon,
    card, icon, icon_btn, pill, status_dot, toggle_switch,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use std::path::Path;

const ENGINE_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "CORE STACK",
        &[
            ("apache", "Apache"),
            ("php", "PHP"),
            ("mysql", "MariaDB / MySQL"),
            ("phpmyadmin", "phpMyAdmin"),
        ],
    ),
    (
        "SERVICES",
        &[
            ("nginx", "Nginx"),
            ("mailpit", "Mailpit"),
            ("redis", "Redis"),
            ("memcached", "Memcached"),
            ("postgresql", "PostgreSQL"),
            ("mongodb", "MongoDB"),
        ],
    ),
    ("LANGUAGES", &[("nodejs", "Node.js"), ("python", "Python")]),
];

fn engine_display_name(cat: &str) -> &'static str {
    for (_, items) in ENGINE_GROUPS {
        for (id, label) in *items {
            if *id == cat {
                return label;
            }
        }
    }
    "Runtime"
}

fn catalog_group_for_category(cat: &str) -> &'static str {
    match cat {
        "apache" => "apache",
        "php" => "php",
        "mysql" => "mysql",
        "phpmyadmin" => "phpmyadmin",
        "nginx" => "nginx",
        "mailpit" => "mailpit",
        "redis" => "redis",
        "memcached" => "memcached",
        "postgresql" => "postgresql",
        "mongodb" => "mongodb",
        "nodejs" => "nodejs",
        "python" => "python",
        _ => "all",
    }
}

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let profile = app.config.active_profile().clone();
    let cat = app.runtime_category.as_str();

    let mut root = div().flex().flex_col().gap(px(14.));

    // Clean Top Header
    let cat_for_add = cat.to_string();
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
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Runtimes & Engines"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Select an engine on the left to switch versions, adjust ports, or fetch new releases online."),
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
                        btn_primary_icon("rt-add-btn", "plus", "Add / Fetch Online", p).on_click(
                            cx.listener(move |this, _ev, _w, cx| {
                                this.catalog_filter =
                                    catalog_group_for_category(&cat_for_add).into();
                                this.add_runtime_tab = "catalog".into();
                                this.active_modal = Some(ActiveModal::AddRuntime);
                                if this.catalog_live_sources.is_none() {
                                    this.fetch_live_catalog_async(cx);
                                }
                                cx.notify();
                            }),
                        ),
                    ),
            ),
    );

    let rail_w = if app.viewport_w < 1040.0 { 184.0 } else { 222.0 };
    // Left Master Rail (grouped cleanly into Core Stack / Services / Languages)
    let mut rail = card(p)
        .w(px(rail_w))
        .flex_shrink_0()
        .p(px(10.))
        .flex()
        .flex_col()
        .gap(px(10.));

    for (group_title, items) in ENGINE_GROUPS {
        let mut grp = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .px(px(8.))
                    .pb(px(3.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.muted)
                    .child(*group_title),
            );

        for (cid, label) in *items {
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
            let is_running = app
                .services
                .iter()
                .find(|s| s.id == *cid)
                .map(|s| s.running)
                .unwrap_or(false);
            let cid_owned = (*cid).to_string();

            grp = grp.child(
                div()
                    .id(SharedString::from(format!("rt-tab-{cid}")))
                    .px(px(8.5))
                    .py(px(6.5))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .bg(if active { p.accent_soft } else { gpui::rgba(0x00000000).into() })
                    .border_1()
                    .border_color(if active { p.accent } else { gpui::rgba(0x00000000).into() })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .hover(move |s| {
                        if active {
                            s.bg(p.accent_soft_hover)
                        } else {
                            s.bg(p.hover)
                        }
                    })
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.runtime_category = cid_owned.clone();
                        this.php_subtab = "versions".into();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .min_w(px(0.))
                            .child(brand_icon(cid, None, 22., p))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if active { p.accent } else { p.text })
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(*label),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .flex_shrink_0()
                            .when(is_running, |el| el.child(status_dot(p.success, 6.5)))
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(10.5))
                                    .text_color(if count > 0 { p.text_secondary } else { p.muted })
                                    .child(SharedString::from(if count > 0 {
                                        count.to_string()
                                    } else {
                                        "—".into()
                                    })),
                            ),
                    ),
            );
        }
        rail = rail.child(grp);
    }

    // Right Detail Workspace
    let mut detail = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(12.));

    let is_daemon = matches!(
        cat,
        "apache" | "nginx" | "mysql" | "postgresql" | "mongodb" | "redis" | "memcached" | "mailpit"
    );
    let svc_status = app.services.iter().find(|s| s.id == cat);
    let is_running = svc_status.map(|s| s.running).unwrap_or(false);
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

    // Unified Engine Control Header Card
    let mut engine_card = card(p)
        .p(px(15.))
        .flex()
        .flex_col()
        .gap(px(11.));

    let mut top_row = div()
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .child(brand_icon(cat, None, 36., p))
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
                                        .text_size(px(15.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(engine_display_name(cat)),
                                )
                                .when(is_daemon, |el| {
                                    el.child(if is_running {
                                        pill("Running", p.success_soft, p.success, p.success)
                                    } else {
                                        pill("Stopped", p.elevated, p.muted, p.border)
                                    })
                                })
                                .when(cat == "phpmyadmin", |el| {
                                    let pma_inst = app.is_phpmyadmin_installed();
                                    let pma_en = profile.phpmyadmin_enabled;
                                    el.child(if !pma_inst {
                                        pill("Not installed", p.warning_soft, p.warning, p.warning)
                                    } else if pma_en {
                                        pill("Ready", p.success_soft, p.success, p.success)
                                    } else {
                                        pill("Disabled", p.elevated, p.muted, p.border)
                                    })
                                }),
                        )
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.))
                                .text_color(p.muted)
                                .child(SharedString::from(match cat {
                                    "apache" => format!(
                                        "{}\\apache2\\sites-enabled",
                                        profile.resolved_etc_dir().display()
                                    ),
                                    "nginx" => format!(
                                        "{}\\nginx\\sites-enabled",
                                        profile.resolved_etc_dir().display()
                                    ),
                                    "mysql" => format!("Data: {}", profile.data_dir),
                                    "postgresql" => format!("Data: {}\\data\\postgresql", profile.root_dir),
                                    "mongodb" => format!("Data: {}\\data\\mongodb", profile.root_dir),
                                    "phpmyadmin" => "Web Alias: /phpmyadmin (Apache & Nginx)".into(),
                                    _ => format!("{}\\bin\\{cat}", profile.root_dir),
                                })),
                        ),
                ),
        );

    // Right controls inside Unified Engine Card
    if is_daemon {
        let cat_port_dec = cat.to_string();
        let cat_port_inc = cat.to_string();
        let cat_tog_en = cat.to_string();
        let cat_tog_run = cat.to_string();
        top_row = top_row.child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(div().text_size(px(11.5)).text_color(p.muted).child("Port"))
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
                                if let Ok(updated) = this.core.save_config(cfg) {
                                    this.config = updated;
                                    cx.notify();
                                }
                                this.refresh_all(cx);
                            },
                        )))
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .px(px(8.))
                                .py(px(3.5))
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
                                if let Ok(updated) = this.core.save_config(cfg) {
                                    this.config = updated;
                                    cx.notify();
                                }
                                this.refresh_all(cx);
                            },
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(div().text_size(px(11.5)).text_color(p.muted).child("Auto-Start"))
                        .child(toggle_switch("rt-svc-enable", svc_cfg.enabled, p).on_click(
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
                                if let Ok(updated) = this.core.save_config(cfg) {
                                    this.config = updated;
                                    cx.notify();
                                }
                                this.refresh_all(cx);
                            }),
                        )),
                )
                .when(cat == "mysql" && app.discovery.mysql.len() >= 2, |el| {
                    el.child(
                        btn_accent_soft("rt-db-transfer", "arrow-left-right", "Transfer DBs", p)
                            .py(px(5.5))
                            .px(px(10.))
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.open_db_transfer_modal(None, cx);
                            })),
                    )
                })
                .child(if app.busy_services.contains(cat) {
                    btn_loading("rt-svc-run", "Updating…", app.anim_phase, true, p)
                        .py(px(5.5))
                        .px(px(11.))
                        .into_any_element()
                } else {
                    btn_primary_icon(
                        "rt-svc-run",
                        if is_running { "square" } else { "play" },
                        if is_running { "Stop" } else { "Start" },
                        p,
                    )
                    .py(px(5.5))
                    .px(px(11.))
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.toggle_service_async(cat_tog_run.clone(), cx);
                    }))
                    .into_any_element()
                }),
        );
    } else if cat == "phpmyadmin" {
        let pma_installed = app.is_phpmyadmin_installed();
        let pma_enabled = profile.phpmyadmin_enabled;
        top_row = top_row.child(if !pma_installed {
            div().child(
                btn_primary_icon("pma-install", "download", "Install phpMyAdmin", p)
                    .py(px(5.5))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        if let Some(pma_cat) =
                            this.catalog.iter().find(|c| c.category == "phpmyadmin")
                        {
                            this.selected_catalog_ids.insert(pma_cat.id.clone());
                        }
                        this.catalog_filter = "db".into();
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
                .child(toggle_switch("pma-toggle", pma_enabled, p).on_click(cx.listener(
                    move |this, _ev, _w, cx| {
                        if let Err(e) = this.core.toggle_phpmyadmin(!pma_enabled) {
                            this.push_toast(ToastKind::Error, e, cx);
                        } else {
                            this.config = this.core.get_config();
                            this.reload_web_async(cx);
                            this.refresh_all(cx);
                            this.push_toast(
                                ToastKind::Success,
                                "Updated phpMyAdmin alias & reloading web server.",
                                cx,
                            );
                        }
                    },
                )))
                .child(
                    btn_surface_icon("pma-regen", "rotate-ccw", "Regenerate Config", p)
                        .py(px(5.5))
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            match this.core.configure_phpmyadmin_now() {
                                Ok(m) => this.push_toast(ToastKind::Success, m, cx),
                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                            }
                        })),
                )
                .child(
                    btn_primary_icon("pma-open", "external-link", "Open", p)
                        .py(px(5.5))
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.open_or_prompt_phpmyadmin(None, cx);
                        })),
                )
        });
    } else {
        let cat_add = cat.to_string();
        top_row = top_row.child(
            btn_accent_soft("rt-cat-fetch", "download", "Fetch New Versions", p)
                .py(px(5.5))
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.catalog_filter = catalog_group_for_category(&cat_add).into();
                    this.add_runtime_tab = "catalog".into();
                    this.active_modal = Some(ActiveModal::AddRuntime);
                    this.fetch_live_catalog_async(cx);
                    cx.notify();
                })),
        );
    }

    engine_card = engine_card.child(top_row);

    // Compact 1-line System Advisor footer inside the unified engine card
    if let Some(guide) = app.recs.guidance.iter().find(|g| g.category == cat) {
        let url = guide.official_url.clone();
        engine_card = engine_card.child(
            div()
                .pt(px(9.))
                .border_t_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(icon("info", 13., p.accent))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(11.5))
                                .text_color(p.muted)
                                .child(SharedString::from(format!(
                                    "Recommended: {} ({} • {})",
                                    guide.recommended_build, app.recs.os_arch, app.recs.vc_runtime
                                ))),
                        ),
                )
                .child(
                    btn_small_icon(
                        "rt-official-link",
                        "external-link",
                        SharedString::from(guide.official_label.clone()),
                        p,
                    )
                    .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                        open_url(&url);
                    })),
                ),
        );
    }

    detail = detail.child(engine_card);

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

    // Clean 2-tab switcher for PHP so Versions & php.ini/Extensions never crowd each other
    let show_php_config = cat == "php" && app.php_subtab == "config" && !entries.is_empty();
    if cat == "php" && !entries.is_empty() {
        detail = detail.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .id("php-sub-versions")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .bg(if !show_php_config { p.accent } else { p.card })
                        .border_1()
                        .border_color(if !show_php_config { p.accent } else { p.border })
                        .text_color(if !show_php_config { p.accent_text } else { p.text })
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .hover(move |s| {
                            if !show_php_config {
                                s.bg(p.accent_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.php_subtab = "versions".into();
                            cx.notify();
                        }))
                        .child(icon(
                            "layers",
                            13.,
                            if !show_php_config { p.accent_text } else { p.muted },
                        ))
                        .child(SharedString::from(format!(
                            "Installed Versions ({})",
                            entries.len()
                        ))),
                )
                .child(
                    div()
                        .id("php-sub-config")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .bg(if show_php_config { p.accent } else { p.card })
                        .border_1()
                        .border_color(if show_php_config { p.accent } else { p.border })
                        .text_color(if show_php_config { p.accent_text } else { p.text })
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .hover(move |s| {
                            if show_php_config {
                                s.bg(p.accent_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.php_subtab = "config".into();
                            cx.notify();
                        }))
                        .child(icon(
                            "sliders-horizontal",
                            13.,
                            if show_php_config { p.accent_text } else { p.muted },
                        ))
                        .child("php.ini & Extensions"),
                ),
        );
    }

    if show_php_config {
        // Focused PHP INI & Extensions panel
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
                            .flex_wrap()
                            .gap(px(6.))
                            .child(div().text_size(px(12.)).text_color(p.muted).child("Editing:"))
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
                                    .hover(move |s| {
                                        if sel {
                                            s.bg(p.accent_hover)
                                        } else {
                                            s.bg(p.hover)
                                        }
                                    })
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.selected_php_dir = rpath.clone();
                                        this.reload_php_ini(cx);
                                        cx.notify();
                                    }))
                                    .child(SharedString::from(format!(
                                        "v{} {}",
                                        r.version,
                                        if r.thread_safe == Some(true) { "TS" } else { "NTS" }
                                    )))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child({
                                let ic_busy = app.busy_actions.contains("ioncube");
                                let ic_installed = app.php_ini.as_ref().map(|i| i.ioncube_installed).unwrap_or(false);
                                let ic_enabled = app.php_ini.as_ref().map(|i| i.ioncube_enabled).unwrap_or(false);
                                let ic_dll = app.php_ini.as_ref().and_then(|i| i.ioncube_dll.clone());
                                let pdir_ic = php_dir_cur.clone();
                                let sel_rt = app.discovery.php.iter().find(|r| r.path == php_dir_cur);
                                let ic_ver = sel_rt.map(|r| r.version.clone()).unwrap_or_default();
                                let ic_ts = sel_rt.and_then(|r| r.thread_safe).unwrap_or(false);
                                if ic_busy {
                                    btn_loading("php-ioncube-btn", "Installing ionCube…", app.anim_phase, false, p)
                                        .py(px(5.5))
                                        .into_any_element()
                                } else if ic_installed && ic_enabled {
                                    let dll = ic_dll.unwrap_or_default();
                                    div()
                                        .id("php-ioncube-btn")
                                        .px(px(10.))
                                        .py(px(5.5))
                                        .rounded(px(8.))
                                        .cursor_pointer()
                                        .bg(p.success_soft)
                                        .border_1()
                                        .border_color(p.success)
                                        .text_color(p.success)
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .hover(move |s| s.opacity(0.88))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            match debug::set_ioncube_enabled(Path::new(&pdir_ic), &dll, false) {
                                                Ok(_) => {
                                                    this.reload_php_ini(cx);
                                                    if this.services.iter().any(|s| (s.id == "apache" || s.id == "nginx") && s.running) {
                                                        this.reload_web_async(cx);
                                                    }
                                                    this.push_toast(ToastKind::Info, "Disabled ionCube Loader.", cx);
                                                }
                                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                            }
                                        }))
                                        .child(icon("check", 13., p.success))
                                        .child("ionCube")
                                        .into_any_element()
                                } else if ic_installed {
                                    let dll = ic_dll.unwrap_or_default();
                                    btn_surface_icon("php-ioncube-btn", "shield-check", "Enable ionCube", p)
                                        .py(px(5.5))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            match debug::set_ioncube_enabled(Path::new(&pdir_ic), &dll, true) {
                                                Ok(_) => {
                                                    this.reload_php_ini(cx);
                                                    if this.services.iter().any(|s| (s.id == "apache" || s.id == "nginx") && s.running) {
                                                        this.reload_web_async(cx);
                                                    }
                                                    this.push_toast(ToastKind::Success, "Enabled ionCube Loader.", cx);
                                                }
                                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                            }
                                        }))
                                        .into_any_element()
                                } else {
                                    btn_surface_icon("php-ioncube-btn", "download", "Install ionCube", p)
                                        .py(px(5.5))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.install_ioncube_async(pdir_ic.clone(), ic_ver.clone(), ic_ts, cx);
                                        }))
                                        .into_any_element()
                                }
                            })
                            .child({
                                let xd_busy = app.busy_actions.contains("xdebug");
                                let xd_installed = app.php_ini.as_ref().map(|i| i.xdebug.installed).unwrap_or(false);
                                let xd_enabled = app.php_ini.as_ref().map(|i| i.xdebug.enabled).unwrap_or(false);
                                let xd_cfg_cur = app.php_ini.as_ref().map(|i| i.xdebug.clone());
                                let pdir_xd = php_dir_cur.clone();
                                let sel_rt = app.discovery.php.iter().find(|r| r.path == php_dir_cur);
                                let xd_ver = sel_rt.map(|r| r.version.clone()).unwrap_or_default();
                                let xd_ts = sel_rt.and_then(|r| r.thread_safe).unwrap_or(false);
                                if xd_busy {
                                    btn_loading("php-xdebug-btn", "Installing Xdebug…", app.anim_phase, false, p)
                                        .py(px(5.5))
                                        .into_any_element()
                                } else if xd_installed && xd_enabled {
                                    let cfg = xd_cfg_cur.unwrap();
                                    div()
                                        .id("php-xdebug-btn")
                                        .px(px(10.))
                                        .py(px(5.5))
                                        .rounded(px(8.))
                                        .cursor_pointer()
                                        .bg(p.success_soft)
                                        .border_1()
                                        .border_color(p.success)
                                        .text_color(p.success)
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .hover(move |s| s.opacity(0.88))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            let mut next = cfg.clone();
                                            next.enabled = false;
                                            match debug::update_xdebug_config(Path::new(&pdir_xd), &next) {
                                                Ok(_) => {
                                                    this.reload_php_ini(cx);
                                                    if this.services.iter().any(|s| (s.id == "apache" || s.id == "nginx") && s.running) {
                                                        this.reload_web_async(cx);
                                                    }
                                                    this.push_toast(ToastKind::Info, "Disabled Xdebug.", cx);
                                                }
                                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                            }
                                        }))
                                        .child(icon("check", 13., p.success))
                                        .child("Xdebug")
                                        .into_any_element()
                                } else if xd_installed {
                                    let cfg = xd_cfg_cur.unwrap();
                                    btn_surface_icon("php-xdebug-btn", "bug", "Enable Xdebug", p)
                                        .py(px(5.5))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            let mut next = cfg.clone();
                                            next.enabled = true;
                                            if next.mode.trim().is_empty() {
                                                next.mode = "debug,develop".into();
                                            }
                                            match debug::update_xdebug_config(Path::new(&pdir_xd), &next) {
                                                Ok(_) => {
                                                    this.reload_php_ini(cx);
                                                    if this.services.iter().any(|s| (s.id == "apache" || s.id == "nginx") && s.running) {
                                                        this.reload_web_async(cx);
                                                    }
                                                    this.push_toast(ToastKind::Success, "Enabled Xdebug (port 9003).", cx);
                                                }
                                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                            }
                                        }))
                                        .into_any_element()
                                } else {
                                    btn_surface_icon("php-xdebug-btn", "download", "Install Xdebug", p)
                                        .py(px(5.5))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.install_xdebug_async(pdir_xd.clone(), xd_ver.clone(), xd_ts, cx);
                                        }))
                                        .into_any_element()
                                }
                            })
                            .child({
                                let pdir = php_dir_cur.clone();
                                btn_surface_icon("php-apply-rec", "sparkles", "Recommended", p)
                                    .py(px(5.5))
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
                                    .py(px(5.5))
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
                        .child(div().w(px(260.)).child(app.ext_search_input.clone()))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(p.muted)
                                .child(SharedString::from(format!(
                                    "{} / {} extensions enabled",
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
                                            let web_up = this
                                                .services
                                                .iter()
                                                .any(|s| (s.id == "apache" || s.id == "nginx") && s.running);
                                            if web_up {
                                                this.reload_web_async(cx);
                                            }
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

        detail = detail.child(php_panel);
    } else if entries.is_empty() {
        let cat_empty = cat.to_string();
        detail = detail.child(
            card(p)
                .p(px(28.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.))
                .child(brand_icon(cat, None, 40., p))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(SharedString::from(format!(
                            "No {} versions installed yet",
                            engine_display_name(cat)
                        ))),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child("Fetch the latest official build online or install from a local ZIP archive."),
                )
                .child(
                    btn_primary_icon("rt-empty-add", "download", "Browse & Fetch Online", p)
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.catalog_filter = catalog_group_for_category(&cat_empty).into();
                            this.add_runtime_tab = "catalog".into();
                            this.active_modal = Some(ActiveModal::AddRuntime);
                            if this.catalog_live_sources.is_none() {
                                this.fetch_live_catalog_async(cx);
                            }
                            cx.notify();
                        })),
                ),
        );
    } else {
        // Clean Compact Version List (1 calm row per installed build!)
        let mut list = card(p).overflow_hidden().flex().flex_col().child(
            div()
                .px(px(15.))
                .py(px(8.5))
                .bg(p.elevated)
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted)
                .child(SharedString::from(format!(
                    "INSTALLED VERSIONS ({})",
                    entries.len()
                )))
                .child("ACTIONS"),
        );

        let total_versions = entries.len();
        for (idx, entry) in entries.iter().enumerate() {
            let fname = entry.folder_name.clone();
            let path = entry.path.clone();
            let path_rec = entry.path.clone();
            let path_act = entry.path.clone();
            let path_del = entry.path.clone();
            let cat_act = cat.to_string();
            let cat_del = cat.to_string();
            let fname_del = fname.clone();
            let is_active = entry.is_active;
            let can_delete = !is_active || (total_versions == 1 && !is_running);

            // Show a concise relative path hint (e.g. `etc\apps\phpmyadmin` vs `bin\phpmyadmin`)
            // so duplicate folder names are instantly distinguishable.
            let rel_hint = Path::new(&entry.path)
                .strip_prefix(&profile.root_dir)
                .ok()
                .map(|r| r.to_string_lossy().into_owned())
                .unwrap_or_else(|| entry.path.clone());

            list = list.child(
                div()
                    .px(px(15.))
                    .py(px(10.5))
                    .border_b_1()
                    .border_color(p.border)
                    .bg(if is_active { p.accent_soft } else { gpui::rgba(0x00000000).into() })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(brand_icon(cat, entry.engine.as_deref(), 28., p))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w(px(0.))
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(7.))
                                            .child(
                                                div()
                                                    .text_size(px(13.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.text)
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child(SharedString::from(entry.folder_name.clone())),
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
                                            .child(
                                                div()
                                                    .font_family("JetBrains Mono")
                                                    .text_size(px(11.))
                                                    .text_color(p.muted)
                                                    .child(SharedString::from(format!("v{}", entry.version))),
                                            )
                                            .when_some(entry.thread_safe, |el, ts| {
                                                el.child(pill(
                                                    if ts { "TS" } else { "NTS" },
                                                    p.accent_soft,
                                                    p.accent,
                                                    p.accent,
                                                ))
                                            })
                                            .when_some(entry.engine.clone().filter(|_| cat != "php"), |el, eng| {
                                                el.child(pill(
                                                    SharedString::from(eng.to_uppercase()),
                                                    p.elevated,
                                                    p.text_secondary,
                                                    p.border,
                                                ))
                                            })
                                            .when(cat == "phpmyadmin", |el| {
                                                el.child(
                                                    div()
                                                        .font_family("JetBrains Mono")
                                                        .text_size(px(10.5))
                                                        .text_color(p.muted)
                                                        .child(SharedString::from(rel_hint)),
                                                )
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .flex_shrink_0()
                            .when(!is_active && cat == "mysql" && total_versions >= 2, |el| {
                                let f_xfer = fname.clone();
                                el.child(
                                    btn_small_icon(
                                        SharedString::from(format!("rt-xfer-{cat}-{idx}")),
                                        "arrow-left-right",
                                        "Transfer DBs",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.open_db_transfer_modal(Some(f_xfer.clone()), cx);
                                    })),
                                )
                            })
                            .when(!is_active, |el| {
                                let f_act = fname.clone();
                                let c_act = cat_act.clone();
                                el.child(
                                    btn_primary_icon(
                                        SharedString::from(format!("rt-use-{cat}-{idx}")),
                                        "check",
                                        "Set Active",
                                        p,
                                    )
                                    .py(px(4.5))
                                    .px(px(9.5))
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        let target_ver = if c_act == "phpmyadmin" {
                                            path_act.clone()
                                        } else {
                                            f_act.clone()
                                        };
                                        this.switch_runtime_version_async(
                                            c_act.clone(),
                                            target_ver,
                                            cx,
                                        );
                                    })),
                                )
                            })
                            .when(cat == "php", |el| {
                                el.child(
                                    btn_small_icon(
                                        SharedString::from(format!("rt-phprec-{cat}-{idx}")),
                                        "sparkles",
                                        "Recommended",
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
                                icon_btn(SharedString::from(format!("rt-dir-{cat}-{idx}")), "folder-open", p)
                                    .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                        let _ = open_in_explorer(&path);
                                    })),
                            )
                            .when(can_delete, |el| {
                                el.child(
                                    div()
                                        .id(SharedString::from(format!("rt-del-{cat}-{idx}")))
                                        .w(px(28.))
                                        .h(px(28.))
                                        .rounded(px(7.))
                                        .cursor_pointer()
                                        .bg(p.elevated)
                                        .border_1()
                                        .border_color(p.border)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(move |s| s.bg(p.danger_soft).border_color(p.danger))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.active_modal = Some(ActiveModal::ConfirmDeleteRuntime {
                                                category: cat_del.clone(),
                                                folder_name: fname_del.clone(),
                                                path: path_del.clone(),
                                            });
                                            cx.notify();
                                        }))
                                        .child(icon("trash-2", 13.5, p.danger)),
                                )
                            }),
                    ),
            );
        }

        detail = detail.child(list);
    }

    root.child(
        div()
            .flex()
            .items_start()
            .gap(px(14.))
            .child(rail)
            .child(detail),
    )
}
