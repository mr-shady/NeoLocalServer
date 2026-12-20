use crate::core::{open_in_explorer, open_url, services};
use crate::ui::app::{ActiveModal, NeoApp, Page, ToastKind, TopDropdown};
use crate::ui::widgets::{
    brand_icon, btn_primary_icon, btn_small_icon, btn_surface, btn_surface_icon, card, icon,
    icon_btn, pill, status_dot, toggle_switch,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let profile = app.config.active_profile();
    let running_count = app.services.iter().filter(|s| s.running).count();
    let php_ver = app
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
                format!("PHP {}", r.version)
            } else {
                format!("PHP {} ({mode})", r.version)
            }
        })
        .unwrap_or_else(|| "PHP not installed".into());
    let active_tunnels = app.tunnel_status.active_tunnels.len();

    let mut root = div().flex().flex_col().gap(px(14.));

    // 1. Untrusted Local Root CA banner
    if !app.ssl_status.ca_trusted {
        root = root.child(
            div()
                .px(px(16.))
                .py(px(12.))
                .rounded(px(11.))
                .bg(p.warning_soft)
                .border_1()
                .border_color(p.warning)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().pt(px(2.)).child(icon("shield-alert", 18., p.warning)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child("Local HTTPS Root CA is not trusted yet"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.text_secondary)
                                        .child("Trust NeoLocalServer's shared Root CA once so https://localhost and *.test work without browser warnings."),
                                ),
                        ),
                )
                .child(
                    btn_primary_icon("dash-trust-ca", "shield-check", "Trust Root CA & Reload", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.trust_root_ca_async(cx);
                        })),
                ),
        );
    }

    // 2. Laragon Zero-Copy Link banner
    if let Some(ref laragon_path) = app.laragon_detected {
        if profile.linked_from.is_none()
            && !profile.root_dir.eq_ignore_ascii_case(laragon_path)
        {
            let lpath = laragon_path.clone();
            root = root.child(
                div()
                    .px(px(16.))
                    .py(px(11.))
                    .rounded(px(11.))
                    .bg(p.accent_soft)
                    .border_1()
                    .border_color(p.accent)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(11.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(icon("link", 17., p.accent))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child(SharedString::from(format!(
                                                "Laragon workspace detected at {laragon_path}"
                                            ))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(p.text_secondary)
                                            .child("Link directly in zero-copy mode or open the Migration Wizard to copy sites, runtimes & databases safely."),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_shrink_0()
                            .child(
                                btn_surface("dash-mig-wiz", "Migration Wizard", p).on_click(
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.navigate(Page::Migration, cx);
                                    }),
                                ),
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
                            ),
                    ),
            );
        }
    }

    // 3. Hero Control Bar
    let summary_text = if active_tunnels > 0 {
        format!(
            "{}  •  {} running  •  {} site(s)  •  {}  •  {} tunnel(s)",
            profile.root_dir,
            running_count,
            app.sites.len(),
            php_ver,
            active_tunnels
        )
    } else {
        format!(
            "{}  •  {} running  •  {} site(s)  •  {}",
            profile.root_dir,
            running_count,
            app.sites.len(),
            php_ver
        )
    };

    root = root.child(
        card(p)
            .px(px(20.))
            .py(px(16.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .child(status_dot(
                                if running_count > 0 { p.success } else { p.muted },
                                10.,
                            ))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(SharedString::from(profile.name.clone())),
                            )
                            .when_some(profile.linked_from.clone(), |el, lf| {
                                el.child(pill(
                                    SharedString::from(format!("Linked: {}", lf.to_uppercase())),
                                    p.accent_soft,
                                    p.accent,
                                    p.accent,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child(SharedString::from(summary_text)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        btn_primary_icon("hero-start-all", "play", "Start All", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.start_all_async(cx);
                            }),
                        ),
                    )
                    .child(
                        btn_surface_icon("hero-stop-all", "square", "Stop All", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.stop_all_async(cx);
                            }),
                        ),
                    )
                    .child(
                        btn_surface_icon("hero-reload", "refresh-cw", "Reload", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.reload_web_async(cx);
                            }),
                        ),
                    ),
            ),
    );

    // 4. Services & Stack Section Header
    let primary_ids = ["apache", "mysql", "nginx", "redis", "memcached", "mailpit"];
    let (primary_svcs, optional_svcs): (Vec<_>, Vec<_>) = app
        .services
        .iter()
        .partition(|s| primary_ids.contains(&s.id.as_str()) || s.running || s.installed);

    root = root.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.muted)
                    .child("SERVICES & STACK"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .id("dash-vhosts-link")
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.accent)
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.accent_soft))
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::Vhost);
                                this.load_apache_files_async(None);
                                cx.notify();
                            }))
                            .child(icon("file-code", 13., p.accent))
                            .child("Apache sites-enabled"),
                    )
                    .child(
                        div()
                            .id("dash-add-rt-link")
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::AddRuntime);
                                cx.notify();
                            }))
                            .child(icon("plus", 13., p.text_secondary))
                            .child("Add Runtime"),
                    ),
            ),
    );

    let visible_svcs: Vec<_> = if app.show_optional_services {
        app.services.iter().collect()
    } else {
        primary_svcs
    };

    // Services Grid: strictly top-aligned icons (items_start) so EVERY card icon aligns cleanly!
    let mut grid = div().flex().flex_wrap().gap(px(12.));
    for svc in visible_svcs {
        let svc_id = svc.id.clone();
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
            "Active".into()
        };

        let port_label = if let Some(sp) = svc.ssl_port {
            format!(":{}/{sp}", svc.port)
        } else if let Some(ui) = svc.ui_port {
            format!(":{}/{ui}", svc.port)
        } else {
            format!(":{}", svc.port)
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

        let mut footer_actions = div().flex().items_center().gap(px(5.));
        if svc.id == "apache" {
            footer_actions = footer_actions.child(
                btn_small_icon("svc-vhost-ap", "file-code", "VHosts", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = Some(ActiveModal::Vhost);
                        this.load_apache_files_async(None);
                        cx.notify();
                    },
                )),
            );
        }
        if svc.id == "mailpit" {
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

        // Top section (Brand icon strictly pinned to top-left with items_start!)
        let header_row = div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(11.))
                    .flex_1()
                    .min_w(px(0.))
                    .child(brand_icon(&svc.id, svc.engine.as_deref(), 40., p))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(status_dot(
                                        if svc.running { p.success } else { p.muted },
                                        7.5,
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
                                    .flex()
                                    .items_center()
                                    .flex_wrap()
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.))
                                            .text_color(p.muted)
                                            .child(SharedString::from(port_label)),
                                    )
                                    .when_some(svc.php_mode.clone(), |el, mode| {
                                        el.child(pill(
                                            SharedString::from(mode),
                                            p.accent_soft,
                                            p.accent,
                                            p.accent,
                                        ))
                                    })
                                    .when(svc.external, |el| {
                                        el.child(pill(
                                            "External",
                                            p.warning_soft,
                                            p.warning,
                                            p.warning,
                                        ))
                                    }),
                            ),
                    ),
            )
            .child(
                toggle_switch(
                    SharedString::from(format!("svc-tog-{svc_id}")),
                    svc.running,
                    p,
                )
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.toggle_service_async(sid_toggle.clone(), cx);
                })),
            );

        let mut bottom_group = div().flex().flex_col().gap(px(9.));
        if let Some(ref ver) = svc.active_version {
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
                    .hover(move |s| s.border_color(p.border_strong).bg(p.elevated))
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        if versions_count > 1 {
                            this.open_dropdown = Some(TopDropdown::ServiceVersion(sid_ver.clone()));
                        } else {
                            this.runtime_category = sid_ver.clone();
                            this.navigate(Page::Runtimes, cx);
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(11.5))
                            .text_color(p.text_secondary)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(SharedString::from(ver.clone())),
                    )
                    .child(icon("chevron-down", 13., p.muted)),
            );
        }
        bottom_group = bottom_group.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.))
                        .text_color(p.muted)
                        .child(SharedString::from(ram_cpu)),
                )
                .child(footer_actions),
        );

        let svc_card = card(p)
            .w(px(302.))
            .flex_grow()
            .min_w(px(270.))
            .p(px(14.))
            .border_color(if svc.running { p.success } else { p.border })
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(12.))
            .child(header_row)
            .child(bottom_group);

        grid = grid.child(svc_card);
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

    // 5. Quick Tools Bar (all Lucide & official brand icons!)
    let mailpit_ui = profile
        .services
        .get("mailpit")
        .and_then(|s| s.ui_port)
        .unwrap_or(8025);

    root = root
        .child(
            div()
                .mt(px(4.))
                .text_size(px(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted)
                .child("QUICK TOOLS"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(9.))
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
                        .child(brand_icon("phpmyadmin", None, 20., p))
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
                                    "Mailpit is not installed in this profile. Install it from Runtimes → Mailpit.",
                                    cx,
                                );
                            } else {
                                open_url(&format!("http://localhost:{mailpit_ui}"));
                            }
                        }))
                        .child(brand_icon("mailpit", None, 20., p))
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
                }),
        );

    root
}
