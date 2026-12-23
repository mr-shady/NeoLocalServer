use crate::core::{open_in_explorer, open_url, services};
use crate::ui::app::{ActiveModal, NeoApp, Page, SettingsTab, ToastKind, TopDropdown};
use crate::ui::widgets::{
    animated_icon, brand_icon, btn_loading, btn_primary_icon, btn_small_icon, btn_surface,
    btn_surface_icon, card, icon, icon_btn, pill, set_icon_hovered, spinner_canvas, status_dot,
    toggle_switch,
};
use gpui::{div, prelude::*, px, Context, FontWeight, MouseButton, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let profile = app.config.active_profile();
    let cw = app.content_width();
    let running_count = app.services.iter().filter(|s| s.running).count();
    let installed_count = app.services.iter().filter(|s| s.installed).count();
    let web_up = app
        .services
        .iter()
        .any(|s| (s.id == "apache" || s.id == "nginx") && s.running);
    let db_up = app.services.iter().any(|s| s.id == "mysql" && s.running);
    let has_php = !app.discovery.php.is_empty();
    let stack_ready = web_up && db_up && has_php;

    let php_short = app
        .discovery
        .php
        .iter()
        .find(|r| r.is_active)
        .or_else(|| app.discovery.php.last())
        .map(|r| {
            let mode = match r.thread_safe {
                Some(true) => "TS",
                Some(false) => "NTS",
                None => "",
            };
            if mode.is_empty() {
                format!("v{}", r.version)
            } else {
                format!("v{} ({mode})", r.version)
            }
        })
        .unwrap_or_else(|| "Not installed".into());

    let total_stack_mb: f64 = app
        .metrics
        .as_ref()
        .map(|m| m.service_metrics.iter().map(|s| s.memory_mb).sum())
        .unwrap_or(0.0);
    let active_tunnels = app.tunnel_status.active_tunnels.len();

    let mut root = div().flex().flex_col().gap(px(14.));

    // 1. Untrusted Local Root CA banner (only shown when action needed)
    if !app.ssl_status.ca_trusted {
        root = root.child(
            div()
                .px(px(15.))
                .py(px(11.))
                .rounded(px(11.))
                .bg(p.warning_soft)
                .border_1()
                .border_color(p.warning)
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .flex_1()
                        .min_w(px(220.))
                        .child(icon("shield-alert", 17., p.warning))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.5))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child("Local HTTPS Root CA is not trusted yet"),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(p.text_secondary)
                                        .child("Trust once so https://localhost and *.test load with zero browser warnings."),
                                ),
                        ),
                )
                .child(if app.busy_actions.contains("trust_ca") {
                    btn_loading("dash-trust-ca", "Trusting…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_primary_icon("dash-trust-ca", "shield-check", "Trust Root CA", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.trust_root_ca_async(cx);
                        }))
                        .into_any_element()
                }),
        );
    }

    // 2. Laragon Zero-Copy Link banner (only when unlinked Laragon exists and not dismissed)
    if let Some(ref laragon_path) = app.laragon_detected {
        if !app.config.dismiss_laragon_banner
            && profile.linked_from.is_none()
            && !profile.root_dir.eq_ignore_ascii_case(laragon_path)
        {
            let lpath = laragon_path.clone();
            root = root.child(
                div()
                    .px(px(15.))
                    .py(px(11.))
                    .rounded(px(11.))
                    .bg(p.accent_soft)
                    .border_1()
                    .border_color(p.accent)
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_1()
                            .min_w(px(220.))
                            .child(icon("link", 16., p.accent))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.5))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child(SharedString::from(format!(
                                                "Laragon detected at {laragon_path}"
                                            ))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(p.text_secondary)
                                            .child("Link directly in zero-copy mode or migrate sites, runtimes & databases."),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .flex_shrink_0()
                            .child(
                                btn_surface("dash-mig-wiz", "Migrate", p).on_click(cx.listener(
                                    |this, _ev, _w, cx| {
                                        this.navigate(Page::Migration, cx);
                                    },
                                )),
                            )
                            .child(
                                btn_primary_icon("dash-link-laragon", "link", "Link Zero-Copy", p)
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        match this.core.link_laragon_folder(&lpath) {
                                            Ok(_) => {
                                                this.refresh_all(cx);
                                                this.push_toast(
                                                    ToastKind::Success,
                                                    "Linked Laragon folder in-place (zero-copy).",
                                                    cx,
                                                );
                                            }
                                            Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                        }
                                    })),
                            )
                            .child(
                                icon_btn("dash-dismiss-laragon", "x", p).on_click(cx.listener(
                                    |this, _ev, _w, cx| {
                                        let mut c = this.core.get_config();
                                        c.dismiss_laragon_banner = true;
                                        if let Ok(saved) = this.core.save_config(c) {
                                            this.config = saved;
                                        }
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            );
        }
    }

    // 3. Sleek Workspace Command Hero (wraps cleanly at any window width)
    let hero_status_pill = if stack_ready {
        pill("Stack Ready", p.success_soft, p.success, p.success)
    } else if running_count > 0 {
        pill(
            SharedString::from(format!("{running_count} Running")),
            p.warning_soft,
            p.warning,
            p.warning,
        )
    } else {
        pill("Stopped", p.elevated, p.muted, p.border)
    };

    root = root.child(
        card(p)
            .px(px(18.))
            .py(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .min_w(px(200.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(status_dot(
                                if stack_ready {
                                    p.success
                                } else if running_count > 0 {
                                    p.warning
                                } else {
                                    p.muted
                                },
                                9.,
                            ))
                            .child(
                                div()
                                    .text_size(px(17.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(SharedString::from(profile.name.clone())),
                            )
                            .child(hero_status_pill)
                            .when_some(profile.linked_from.clone(), |el, lf| {
                                el.child(pill(
                                    SharedString::from(lf.to_uppercase()),
                                    p.accent_soft,
                                    p.accent,
                                    p.accent,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(8.))
                            .font_family("JetBrains Mono")
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .child(SharedString::from(profile.root_dir.clone()))
                            .when(app.config.start_all_on_launch, |el| {
                                el.child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(px(11.))
                                        .text_color(p.muted)
                                        .child("• Auto-starts on launch"),
                                )
                            })
                            .when(active_tunnels > 0, |el| {
                                el.child(pill(
                                    SharedString::from(format!("{active_tunnels} Live Tunnel")),
                                    p.success_soft,
                                    p.success,
                                    p.success,
                                ))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .flex_shrink_0()
                    .child(if app.busy_actions.contains("start_all") {
                        btn_loading("hero-start-all", "Starting…", app.anim_phase, false, p)
                            .into_any_element()
                    } else {
                        let idle = running_count == 0;
                        div()
                            .id("hero-start-all")
                            .on_hover(move |hovered, window, _cx| {
                                if set_icon_hovered("hero-start-all", *hovered) {
                                    window.refresh();
                                }
                            })
                            .px(px(9.5))
                            .py(px(5.5))
                            .rounded(px(7.5))
                            .bg(if idle { p.success_soft } else { p.canvas })
                            .border_1()
                            .border_color(if idle { p.success } else { p.border })
                            .text_color(if idle { p.success } else { p.text_secondary })
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.5))
                            .whitespace_nowrap()
                            .hover(move |s| {
                                if idle {
                                    s.bg(p.success_soft).border_color(p.success)
                                } else {
                                    s.bg(p.hover).border_color(p.border_strong)
                                }
                            })
                            .active(|s| s.opacity(0.84))
                            .child(animated_icon(
                                "hero-start-all",
                                "play",
                                12.5,
                                if idle { p.success } else { p.muted },
                            ))
                            .child("Start All")
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.start_all_async(cx);
                            }))
                            .into_any_element()
                    })
                    .child(if app.busy_actions.contains("stop_all") {
                        btn_loading("hero-stop-all", "Stopping…", app.anim_phase, false, p)
                            .into_any_element()
                    } else {
                        div()
                            .id("hero-stop-all")
                            .on_hover(move |hovered, window, _cx| {
                                if set_icon_hovered("hero-stop-all", *hovered) {
                                    window.refresh();
                                }
                            })
                            .px(px(9.5))
                            .py(px(5.5))
                            .rounded(px(7.5))
                            .bg(p.danger_soft)
                            .border_1()
                            .border_color(p.danger)
                            .text_color(p.danger)
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.5))
                            .whitespace_nowrap()
                            .hover(move |s| s.bg(p.danger_soft_hover))
                            .active(|s| s.opacity(0.84))
                            .child(animated_icon("hero-stop-all", "square", 12., p.danger))
                            .child("Stop All")
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.stop_all_async(cx);
                            }))
                            .into_any_element()
                    })
                    .child(if app.busy_actions.contains("reload_web") {
                        btn_loading("hero-reload", "Reloading…", app.anim_phase, false, p)
                            .into_any_element()
                    } else {
                        div()
                            .id("hero-reload")
                            .on_hover(move |hovered, window, _cx| {
                                if set_icon_hovered("hero-reload", *hovered) {
                                    window.refresh();
                                }
                            })
                            .px(px(9.5))
                            .py(px(5.5))
                            .rounded(px(7.5))
                            .bg(p.canvas)
                            .border_1()
                            .border_color(p.border)
                            .text_color(p.text_secondary)
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.5))
                            .whitespace_nowrap()
                            .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
                            .active(|s| s.opacity(0.84))
                            .child(animated_icon("hero-reload", "refresh-cw", 12.5, p.muted))
                            .child("Reload")
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.reload_web_async(cx);
                            }))
                            .into_any_element()
                    }),
            ),
    );

    // 4. Compact Responsive Overview KPI Strip (4 equal cards on wide, 2x2 on narrow)
    let kpi_cols = if cw >= 740.0 { 4 } else { 2 };
    let kpi_cards: Vec<_> = vec![
        (
            "kpi-services",
            "activity",
            if stack_ready { p.success } else { p.accent },
            "SERVICES",
            format!("{running_count} / {installed_count}"),
            if total_stack_mb > 0.1 {
                format!("{total_stack_mb:.0} MB RAM")
            } else {
                "Idle".into()
            },
            Page::Monitor,
            None::<SettingsTab>,
        ),
        (
            "kpi-sites",
            "globe",
            p.accent,
            "LOCAL SITES",
            app.sites.len().to_string(),
            profile.hostname_template.replace("{name}", "*"),
            Page::Sites,
            None,
        ),
        (
            "kpi-php",
            "layers",
            p.accent,
            "ACTIVE PHP",
            php_short,
            format!("{} build(s)", app.discovery.php.len()),
            Page::Runtimes,
            None,
        ),
        (
            "kpi-mcp",
            "sparkles",
            p.success,
            "AI MCP SERVER",
            "Ready".into(),
            "17 stdio tools".into(),
            Page::Settings,
            Some(SettingsTab::Mcp),
        ),
    ];

    let mut kpi_grid = div().flex().flex_col().gap(px(10.));
    for row in kpi_cards.chunks(kpi_cols) {
        let mut r = div().w_full().flex().gap(px(10.));
        for (id, ico, accent_col, label, value, sub, target_page, target_set_tab) in row {
            let pg = *target_page;
            let st = *target_set_tab;
            let is_php = *id == "kpi-php";
            r = r.child(
                card(p)
                    .id(*id)
                    .flex_1()
                    .min_w(px(0.))
                    .px(px(13.))
                    .py(px(10.))
                    .cursor_pointer()
                    .hover(move |s| s.border_color(p.border_strong).bg(p.elevated))
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        if is_php {
                            this.runtime_category = "php".into();
                        }
                        if let Some(tab) = st {
                            this.settings_tab = tab;
                        }
                        this.navigate(pg, cx);
                    }))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.muted)
                                    .child(*label),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(SharedString::from(value.clone())),
                                    )
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(10.5))
                                            .text_color(p.muted)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(SharedString::from(sub.clone())),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(30.))
                            .h(px(30.))
                            .rounded(px(8.))
                            .bg(p.elevated)
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(ico, 14.5, *accent_col)),
                    ),
            );
        }
        kpi_grid = kpi_grid.child(r);
    }
    root = root.child(kpi_grid);

    // 5. Services & Stack Section
    let primary_ids = ["apache", "mysql", "nginx", "redis", "memcached", "mailpit"];
    let (primary_svcs, optional_svcs): (Vec<_>, Vec<_>) = app
        .services
        .iter()
        .partition(|s| primary_ids.contains(&s.id.as_str()) || s.running || s.installed);

    root = root.child(
        div()
            .mt(px(2.))
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.muted)
                            .child("SERVICES & STACK"),
                    )
                    .child(pill(
                        SharedString::from(format!("{running_count} active")),
                        if running_count > 0 { p.success_soft } else { p.elevated },
                        if running_count > 0 { p.success } else { p.muted },
                        if running_count > 0 { p.success } else { p.border },
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        btn_small_icon("dash-vhosts-link", "file-code", "VHosts", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::Vhost);
                                this.load_apache_files_async(None);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        btn_small_icon("dash-add-rt-link", "plus", "Add Runtime", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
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

    let visible_svcs: Vec<_> = if app.show_optional_services {
        app.services.iter().collect()
    } else {
        primary_svcs
    };

    // Balanced equal-column responsive grid (3 cols wide -> 2 cols medium -> 1 col narrow)
    let svc_cols = if cw >= 900.0 {
        3
    } else if cw >= 580.0 {
        2
    } else {
        1
    };

    let mut grid = div().flex().flex_col().gap(px(12.));
    for chunk in visible_svcs.chunks(svc_cols) {
        let mut row = div().w_full().flex().gap(px(12.));
        for svc in chunk {
            let svc_id = svc.id.clone();
            let svc_busy = app.busy_services.contains(&svc.id);
            let metric = app
                .metrics
                .as_ref()
                .and_then(|m| m.service_metrics.iter().find(|sm| sm.id == svc.id));
            let ram_cpu = if !svc.installed && !svc.running {
                "Not installed".into()
            } else if !svc.running {
                "Stopped".into()
            } else if let Some(sm) = metric {
                format!("{:.1} MB • {:.1}%", sm.memory_mb, sm.cpu_percent)
            } else {
                "Running".into()
            };

            let port_label = if let Some(sp) = svc.ssl_port {
                format!(":{}/{sp}", svc.port)
            } else if let Some(ui) = svc.ui_port {
                format!(":{}/{ui}", svc.port)
            } else {
                format!(":{}", svc.port)
            };

            let short_mode = svc.php_mode.as_deref().map(|m| {
                m.replace("mod_fcgid", "fcgid")
                    .replace("FastCGI (:9000)", "FastCGI")
            });
            let meta_line = match (short_mode, svc.external) {
                (Some(mode), true) => format!("{port_label} • {mode} • Ext"),
                (Some(mode), false) => format!("{port_label} • {mode}"),
                (None, true) => format!("{port_label} • External"),
                (None, false) => port_label,
            };

            let versions_count = match svc.id.as_str() {
                "apache" => app.discovery.apache.len(),
                "nginx" => app.discovery.nginx.len(),
                "mysql" => app.discovery.mysql.len(),
                "redis" => app.discovery.redis.len(),
                "memcached" => app.discovery.memcached.len(),
                "mailpit" => app.discovery.mailpit.len(),
                "postgresql" => app.discovery.postgresql.len(),
                "mongodb" => app.discovery.mongodb.len(),
                _ => 0,
            };

            let mut footer_actions = div().flex().items_center().gap(px(5.)).flex_shrink_0();
            if svc.id == "apache" {
                footer_actions = footer_actions.child(
                    btn_small_icon("svc-vhost-ap", "file-code", "VHosts", p).on_click(
                        cx.listener(|this, _ev, _w, cx| {
                            this.active_modal = Some(ActiveModal::Vhost);
                            this.load_apache_files_async(None);
                            cx.notify();
                        }),
                    ),
                );
            }
            if svc.id == "mailpit" && svc.installed {
                let ui_port = svc.ui_port.unwrap_or(8025);
                footer_actions = footer_actions.child(
                    btn_small_icon("svc-mailpit-ui", "external-link", "Inbox", p).on_click(
                        cx.listener(move |_this, _ev, _w, _cx| {
                            open_url(&format!("http://localhost:{ui_port}"));
                        }),
                    ),
                );
            }
            if svc.running {
                let sid_rel = svc_id.clone();
                footer_actions = footer_actions.child(
                    icon_btn(SharedString::from(format!("svc-rel-{svc_id}")), "refresh-cw", p)
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.reload_service_async(sid_rel.clone(), cx);
                        })),
                );
            }
            let sid_cfg = svc_id.clone();
            footer_actions = footer_actions.child(
                icon_btn(
                    SharedString::from(format!("svc-cfg-{svc_id}")),
                    "sliders-horizontal",
                    p,
                )
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.runtime_category = sid_cfg.clone();
                    this.navigate(Page::Runtimes, cx);
                })),
            );

            let sid_toggle = svc_id.clone();
            let sid_ver = svc_id.clone();
            let sid_inst = svc_id.clone();

            let header_row = div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(brand_icon(&svc.id, svc.engine.as_deref(), 36., p))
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
                                        .gap(px(6.))
                                        .child(status_dot(
                                            if svc.running { p.success } else { p.muted },
                                            7.,
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(SharedString::from(svc.name.clone())),
                                        ),
                                )
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(11.))
                                        .text_color(if svc.external { p.warning } else { p.muted })
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(SharedString::from(meta_line)),
                                ),
                        ),
                )
                .child(
                    toggle_switch(
                        SharedString::from(format!("svc-tog-{svc_id}")),
                        svc.running,
                        p,
                    )
                    .when(svc_busy, |el| el.opacity(0.6))
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        if !this.busy_services.contains(&sid_toggle) {
                            this.toggle_service_async(sid_toggle.clone(), cx);
                        }
                    })),
                );

            let mut bottom_group = div().flex().flex_col().gap(px(9.));
            if let Some(ref ver) = svc.active_version {
                // Uses on_mouse_down to capture exact cursor position so dropdown anchors directly below this box!
                bottom_group = bottom_group.child(
                    div()
                        .id(SharedString::from(format!("svc-ver-{svc_id}")))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(7.))
                        .bg(p.input_bg)
                        .border_1()
                        .border_color(p.border)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .hover(move |s| s.border_color(p.border_strong).bg(p.elevated))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &gpui::MouseDownEvent, _w, cx| {
                                cx.stop_propagation();
                                if versions_count > 1 {
                                    let already_open = matches!(
                                        &this.open_dropdown,
                                        Some(TopDropdown::ServiceVersion { service_id, .. })
                                            if service_id == &sid_ver
                                    );
                                    if already_open {
                                        this.open_dropdown = None;
                                    } else {
                                        this.open_dropdown = Some(TopDropdown::ServiceVersion {
                                            service_id: sid_ver.clone(),
                                            x: ev.position.x.into(),
                                            y: ev.position.y.into(),
                                        });
                                    }
                                } else {
                                    this.runtime_category = sid_ver.clone();
                                    this.navigate(Page::Runtimes, cx);
                                }
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .text_color(p.text_secondary)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(SharedString::from(ver.clone())),
                        )
                        .child(icon(
                            if versions_count > 1 { "chevron-down" } else { "sliders-horizontal" },
                            12.5,
                            p.muted,
                        )),
                );
            } else {
                bottom_group = bottom_group.child(
                    div()
                        .id(SharedString::from(format!("svc-inst-{svc_id}")))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(7.))
                        .bg(p.elevated)
                        .border_1()
                        .border_color(p.border)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .hover(move |s| s.border_color(p.accent).bg(p.accent_soft))
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.runtime_category = sid_inst.clone();
                            this.navigate(Page::Runtimes, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(p.muted)
                                .child("Not installed — Manage in Runtimes"),
                        )
                        .child(icon("plus", 12.5, p.accent)),
                );
            }

            bottom_group = bottom_group.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(if svc_busy {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(spinner_canvas(app.anim_phase, 12.5, p.accent))
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.accent)
                                    .child("Updating…"),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(11.))
                            .text_color(if svc.running { p.text_secondary } else { p.muted })
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(SharedString::from(ram_cpu))
                            .into_any_element()
                    })
                    .child(footer_actions),
            );

            let svc_card = card(p)
                .flex_1()
                .min_w(px(0.))
                .p(px(14.))
                .border_color(if svc_busy {
                    p.accent
                } else if svc.running {
                    p.success
                } else {
                    p.border
                })
                .hover(move |s| {
                    if !svc_busy && !svc.running {
                        s.border_color(p.border_strong)
                    } else {
                        s
                    }
                })
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(11.))
                .child(header_row)
                .child(bottom_group);

            row = row.child(svc_card);
        }
        // Pad incomplete final row with invisible equal spacers so cards never stretch unevenly
        for _ in chunk.len()..svc_cols {
            row = row.child(div().flex_1().min_w(px(0.)));
        }
        grid = grid.child(row);
    }
    root = root.child(grid);

    if !optional_svcs.is_empty() {
        let count = optional_svcs.len();
        let expanded = app.show_optional_services;
        root = root.child(
            div()
                .id("dash-toggle-opt")
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .text_color(p.muted)
                .cursor_pointer()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.show_optional_services = !this.show_optional_services;
                    cx.notify();
                }))
                .child(icon(
                    if expanded { "chevron-up" } else { "chevron-down" },
                    14.,
                    p.muted,
                ))
                .child(SharedString::from(if expanded {
                    "Hide optional services".to_string()
                } else {
                    format!("Show {count} more optional service(s) (PostgreSQL, MongoDB…)")
                })),
        );
    }

    // 6. Clean Quick Tools Dock
    let mailpit_ui = profile
        .services
        .get("mailpit")
        .and_then(|s| s.ui_port)
        .unwrap_or(8025);

    root = root
        .child(
            div()
                .mt(px(2.))
                .text_size(px(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted)
                .child("QUICK TOOLS"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(
                    btn_surface_icon("qt-localhost", "globe", "Localhost", p).on_click(cx.listener(
                        |this, _ev, _w, _cx| {
                            open_url(&this.core.localhost_url());
                        },
                    )),
                )
                .child({
                    let pma_installed = app.is_phpmyadmin_installed();
                    let pma_enabled = app.config.active_profile().phpmyadmin_enabled;
                    div()
                        .id("qt-pma")
                        .px(px(11.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .bg(p.elevated)
                        .border_1()
                        .border_color(if !pma_installed { p.warning } else { p.border })
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.open_or_prompt_phpmyadmin(None, cx);
                        }))
                        .child(brand_icon("phpmyadmin", None, 18., p))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if pma_installed { p.text } else { p.muted })
                                .child("phpMyAdmin"),
                        )
                        .when(!pma_installed, |el| {
                            el.child(pill("Not installed", p.warning_soft, p.warning, p.warning))
                        })
                        .when(pma_installed && !pma_enabled, |el| {
                            el.child(pill("Disabled", p.elevated, p.muted, p.border))
                        })
                })
                .child(
                    btn_surface_icon("qt-term", "terminal", "Terminal", p).on_click(cx.listener(
                        |this, _ev, _w, cx| {
                            let prof = this.core.active_profile();
                            if let Err(e) = services::open_terminal_with_env(&prof, None) {
                                this.push_toast(ToastKind::Error, e, cx);
                            }
                        },
                    )),
                )
                .child(
                    btn_surface_icon("qt-www", "folder-open", "WWW Root", p).on_click(cx.listener(
                        |this, _ev, _w, cx| {
                            let prof = this.core.active_profile();
                            if let Err(e) = open_in_explorer(&prof.document_root) {
                                this.push_toast(ToastKind::Error, e, cx);
                            }
                        },
                    )),
                )
                .child(
                    btn_surface_icon("qt-hosts", "file-text", "Edit Hosts", p).on_click(
                        cx.listener(|this, _ev, _w, cx| {
                            this.active_modal = Some(ActiveModal::Hosts);
                            this.load_hosts_async();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    btn_surface_icon("qt-vhosts", "file-code", "VHosts", p).on_click(cx.listener(
                        |this, _ev, _w, cx| {
                            this.active_modal = Some(ActiveModal::Vhost);
                            this.load_apache_files_async(None);
                            cx.notify();
                        },
                    )),
                )
                .child({
                    let mailpit_installed = !app.discovery.mailpit.is_empty();
                    div()
                        .id("qt-mailpit")
                        .px(px(11.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .bg(p.elevated)
                        .border_1()
                        .border_color(if !mailpit_installed { p.warning } else { p.border })
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            if !mailpit_installed {
                                this.runtime_category = "mailpit".into();
                                this.navigate(Page::Runtimes, cx);
                                this.push_toast(
                                    ToastKind::Error,
                                    "Mailpit is not installed. Install it from Runtimes → Mailpit.",
                                    cx,
                                );
                            } else {
                                open_url(&format!("http://localhost:{mailpit_ui}"));
                            }
                        }))
                        .child(brand_icon("mailpit", None, 18., p))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if mailpit_installed { p.text } else { p.muted })
                                .child("Mailpit"),
                        )
                        .when(!mailpit_installed, |el| {
                            el.child(pill("Not installed", p.warning_soft, p.warning, p.warning))
                        })
                })
                .child(
                    btn_surface_icon("qt-mcp", "sparkles", "AI MCP", p).on_click(cx.listener(
                        |this, _ev, _w, cx| {
                            this.settings_tab = SettingsTab::Mcp;
                            this.navigate(Page::Settings, cx);
                        },
                    )),
                ),
        );

    root
}
