use crate::core::{config, open_in_explorer, open_url, services};
use crate::ui::app::{ActiveModal, DebugTab, NeoApp, Page, ToastKind, TopDropdown};
use crate::ui::widgets::{
    brand_icon, btn_loading, btn_primary_icon, btn_small_icon, btn_surface_icon, card, icon,
    icon_btn, icon_btn_danger, pill, site_avatar, stack_badge,
};
use gpui::{div, prelude::*, px, Context, FontWeight, MouseButton, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let profile = app.config.active_profile();
    let query = app
        .site_search_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();

    let filtered: Vec<_> = app
        .sites
        .iter()
        .filter(|s| {
            query.is_empty()
                || s.name.to_ascii_lowercase().contains(&query)
                || s.domain.to_ascii_lowercase().contains(&query)
                || s.framework.to_ascii_lowercase().contains(&query)
        })
        .collect();

    let active_php = app
        .discovery
        .php
        .iter()
        .find(|r| r.is_active)
        .or_else(|| app.discovery.php.last());
    let php_ver = active_php
        .map(|r| r.version.clone())
        .unwrap_or_else(|| "None".into());
    let php_mode = active_php
        .map(|r| match r.thread_safe {
            Some(true) => "TS • 64-bit",
            Some(false) => "NTS • 64-bit",
            None => "64-bit",
        })
        .unwrap_or("Not installed");

    let ws_is_apache = profile
        .services
        .get("apache")
        .map(|s| s.enabled)
        .unwrap_or(true);
    let ws_id = if ws_is_apache { "apache" } else { "nginx" };
    let ws_name = if ws_is_apache { "Apache" } else { "Nginx" };

    let mut root = div().flex().flex_col().gap(px(16.));

    // Header bar (wraps cleanly on narrow windows so buttons never clip off the right edge)
    root = root.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .min_w(px(220.))
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Local Projects"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Watches www/ automatically — share any project temporarily online with Cloudflare Quick Tunnel."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(
                        btn_surface_icon("sites-update-idx", "sparkles", "Update localhost Page", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                let prof = this.core.active_profile();
                                match config::write_default_index_php(&prof, true) {
                                    Ok(_) => this.push_toast(
                                        ToastKind::Success,
                                        "Updated www/index.php localhost dashboard.",
                                        cx,
                                    ),
                                    Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                }
                            })),
                    )
                    .child(if app.busy_actions.contains("sync_sites") {
                        btn_loading("sites-sync-all", "Syncing…", app.anim_phase, false, p)
                            .into_any_element()
                    } else {
                        btn_surface_icon("sites-sync-all", "refresh-cw", "Sync Hosts & SSL", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.sync_sites_ssl_hosts_async(cx);
                            }))
                            .into_any_element()
                    })
                    .child(
                        btn_primary_icon("sites-new-btn", "plus", "New Site", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::NewSite);
                                cx.notify();
                            }),
                        ),
                    ),
            ),
    );

    // 4 KPI Cards (cleanly wraps to 2x2 on narrow windows)
    root = root.child(
        div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .child(
                card(p)
                    .flex_1()
                    .min_w(px(170.))
                    .px(px(15.))
                    .py(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(brand_icon("php", None, 38., p))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(11.)).text_color(p.muted).child("PHP Version"))
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(SharedString::from(php_ver)),
                            ),
                    ),
            )
            .child(
                card(p)
                    .flex_1()
                    .min_w(px(170.))
                    .px(px(15.))
                    .py(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .w(px(38.))
                            .h(px(38.))
                            .rounded(px(9.))
                            .bg(p.success_soft)
                            .border_1()
                            .border_color(p.success)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("globe", 18., p.success)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(11.)).text_color(p.muted).child("Projects"))
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(SharedString::from(app.sites.len().to_string())),
                            ),
                    ),
            )
            .child(
                card(p)
                    .flex_1()
                    .px(px(15.))
                    .py(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(brand_icon(ws_id, None, 38., p))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(11.)).text_color(p.muted).child("Web Server"))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(ws_name),
                            ),
                    ),
            )
            .child(
                card(p)
                    .flex_1()
                    .px(px(15.))
                    .py(px(13.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .w(px(38.))
                            .h(px(38.))
                            .rounded(px(9.))
                            .bg(p.accent_soft)
                            .border_1()
                            .border_color(p.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("cpu", 18., p.accent)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(11.)).text_color(p.muted).child("PHP Mode"))
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(php_mode),
                            ),
                    ),
            ),
    );

    // Search + Grid / List Toggle Bar
    root = root.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .w(px(360.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(app.site_search_input.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .p(px(3.))
                    .rounded(px(9.))
                    .bg(p.elevated)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .id("sites-view-grid")
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(7.))
                            .cursor_pointer()
                            .bg(if app.sites_view_grid { p.accent } else { p.elevated })
                            .text_color(if app.sites_view_grid { p.accent_text } else { p.muted })
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.sites_view_grid = true;
                                cx.notify();
                            }))
                            .child(icon(
                                "layout-grid",
                                13.5,
                                if app.sites_view_grid { p.accent_text } else { p.muted },
                            ))
                            .child("Grid"),
                    )
                    .child(
                        div()
                            .id("sites-view-list")
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(7.))
                            .cursor_pointer()
                            .bg(if !app.sites_view_grid { p.accent } else { p.elevated })
                            .text_color(if !app.sites_view_grid { p.accent_text } else { p.muted })
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.sites_view_grid = false;
                                cx.notify();
                            }))
                            .child(icon(
                                "list",
                                13.5,
                                if !app.sites_view_grid { p.accent_text } else { p.muted },
                            ))
                            .child("List"),
                    ),
            ),
    );

    if filtered.is_empty() {
        return root.child(
            card(p)
                .p(px(32.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.))
                .child(icon("folder", 28., p.muted))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child("No projects found in www/"),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.muted)
                        .child(SharedString::from(format!(
                            "Create a folder inside {} or click New Site to scaffold one instantly.",
                            profile.document_root
                        ))),
                ),
        );
    }

    if app.sites_view_grid {
        let cw = app.content_width();
        let cols = if cw >= 1260.0 {
            4
        } else if cw >= 880.0 {
            3
        } else if cw >= 560.0 {
            2
        } else {
            1
        };
        let mut grid = div().flex().flex_col().gap(px(12.));
        for chunk in filtered.chunks(cols) {
            let mut row = div().w_full().flex().gap(px(12.));
            for site in chunk {
                let live_tunnel = app
                    .tunnel_status
                    .active_tunnels
                    .iter()
                    .find(|t| t.site_name == site.name);
                let open_target = if site.ssl_enabled {
                    site.url_https.clone()
                } else {
                    site.url_http.clone()
                };
                let s_name_t = site.name.clone();
                let s_dom_t = site.domain.clone();
                let s_name_vh = site.name.clone();
                let s_name_qr = site.name.clone();
                let s_dom_qr = site.domain.clone();
                let s_http_qr = site.url_http.clone();
                let s_https_qr = site.url_https.clone();
                let s_path_dir = site.path.clone();
                let s_path_term = site.path.clone();
                let s_name_compat = site.name.clone();
                let s_name_del = site.name.clone();

                let mut c = card(p)
                    .flex_1()
                    .min_w(px(0.))
                    .p(px(14.))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(9.))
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
                                        .min_w(px(0.))
                                        .flex_1()
                                        .child(site_avatar(&site.name, 36., p.is_dark))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .min_w(px(0.))
                                                .child(
                                                    div()
                                                        .text_size(px(13.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(p.text)
                                                        .overflow_hidden()
                                                        .whitespace_nowrap()
                                                        .child(SharedString::from(site.name.clone())),
                                                )
                                                .child(
                                                    div()
                                                        .id(SharedString::from(format!(
                                                            "sg-open-{}",
                                                            site.name
                                                        )))
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(4.))
                                                        .font_family("JetBrains Mono")
                                                        .text_size(px(11.5))
                                                        .text_color(p.accent)
                                                        .cursor_pointer()
                                                        .overflow_hidden()
                                                        .whitespace_nowrap()
                                                        .on_click(cx.listener(
                                                            move |_this, _ev, _w, _cx| {
                                                                open_url(&open_target);
                                                            },
                                                        ))
                                                        .child(SharedString::from(
                                                            site.domain.clone(),
                                                        ))
                                                        .child(icon("external-link", 11.5, p.accent)),
                                                ),
                                        ),
                                )
                                .child(if site.ssl_enabled {
                                    pill("HTTPS", p.success_soft, p.success, p.success)
                                } else {
                                    pill("HTTP", p.elevated, p.muted, p.border)
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(6.))
                                .child(stack_badge(&site.framework, p.is_dark))
                                .when_some(site.git_branch.clone(), |el, br| {
                                    el.child(
                                        div()
                                            .px(px(7.))
                                            .py(px(2.5))
                                            .rounded(px(6.))
                                            .bg(p.elevated)
                                            .border_1()
                                            .border_color(p.border)
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .text_size(px(10.5))
                                            .text_color(p.muted)
                                            .child(icon("git-branch", 11., p.muted))
                                            .child(SharedString::from(br)),
                                    )
                                })
                                .when(live_tunnel.is_some(), |el| {
                                    el.child(pill(
                                        "LIVE TUNNEL",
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
                        .justify_between()
                        .gap(px(6.))
                        .pt(px(8.))
                        .border_t_1()
                        .border_color(p.border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(5.))
                                .child(
                                    btn_small_icon(
                                        SharedString::from(format!("sg-tun-{}", site.name)),
                                        "radio",
                                        if live_tunnel.is_some() { "Live" } else { "Share" },
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::Tunnel {
                                            site_name: s_name_t.clone(),
                                            domain: s_dom_t.clone(),
                                        });
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    icon_btn(
                                        SharedString::from(format!("sg-vh-{}", site.name)),
                                        "file-code",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::Vhost);
                                        this.load_apache_files_async(Some(s_name_vh.clone()));
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    icon_btn(
                                        SharedString::from(format!("sg-qr-{}", site.name)),
                                        "qr-code",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::Qr {
                                            site_name: s_name_qr.clone(),
                                            domain: s_dom_qr.clone(),
                                            url_http: s_http_qr.clone(),
                                            url_https: s_https_qr.clone(),
                                        });
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    icon_btn(
                                        SharedString::from(format!("sg-dir-{}", site.name)),
                                        "folder-open",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        if let Err(e) = open_in_explorer(&s_path_dir) {
                                            this.push_toast(ToastKind::Error, e, cx);
                                        }
                                    })),
                                )
                                .child(
                                    icon_btn(
                                        SharedString::from(format!("sg-trm-{}", site.name)),
                                        "terminal",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        let prof = this.core.active_profile();
                                        if let Err(e) = services::open_terminal_with_env(
                                            &prof,
                                            Some(&s_path_term),
                                        ) {
                                            this.push_toast(ToastKind::Error, e, cx);
                                        }
                                    })),
                                )
                                .child(
                                    icon_btn(
                                        SharedString::from(format!("sg-cmp-{}", site.name)),
                                        "wrench",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.compat_site = s_name_compat.clone();
                                        this.debug_tab = DebugTab::Compat;
                                        this.navigate(Page::Debug, cx);
                                        if !this.compat_php.is_empty() {
                                            let php = this.compat_php.clone();
                                            this.scan_compat_async(s_name_compat.clone(), php, cx);
                                        }
                                    })),
                                ),
                        )
                        .child(
                            icon_btn_danger(
                                SharedString::from(format!("sg-del-{}", site.name)),
                                "trash-2",
                                p,
                            )
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.active_modal =
                                    Some(ActiveModal::ConfirmDeleteSite(s_name_del.clone()));
                                cx.notify();
                            })),
                        ),
                );
            if live_tunnel.is_some() {
                c = c.border_color(p.success);
            }
            row = row.child(c);
            }
            for _ in chunk.len()..cols {
                row = row.child(div().flex_1().min_w(px(0.)));
            }
            grid = grid.child(row);
        }
        root = root.child(grid);
    } else {
        // List / Table View (responsive column widths so nothing clips at 860px)
        let cw = app.content_width();
        let show_ssl_col = cw >= 820.0;
        let show_php_col = cw >= 720.0;
        let stack_w = if cw < 760.0 { 104.0 } else { 125.0 };
        let acts_w = if cw < 760.0 { 188.0 } else { 210.0 };
        let mut table = card(p).overflow_hidden().flex().flex_col();
        table = table.child(
            div()
                .px(px(14.))
                .py(px(10.))
                .bg(p.elevated)
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(10.))
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted)
                .child(div().flex_1().min_w(px(120.)).child("SITE / DOMAIN"))
                .child(div().w(px(stack_w)).flex_shrink_0().child("STACK"))
                .when(show_php_col, |el| {
                    el.child(div().w(px(136.)).flex_shrink_0().child("PHP VERSION"))
                })
                .when(show_ssl_col, |el| {
                    el.child(div().w(px(68.)).flex_shrink_0().child("SSL"))
                })
                .child(
                    div()
                        .w(px(acts_w))
                        .flex_shrink_0()
                        .flex()
                        .justify_end()
                        .child("ACTIONS"),
                ),
        );

        for site in filtered {
            let live_tunnel = app
                .tunnel_status
                .active_tunnels
                .iter()
                .find(|t| t.site_name == site.name);
            let open_target = if site.ssl_enabled {
                site.url_https.clone()
            } else {
                site.url_http.clone()
            };
            let s_name_php = site.name.clone();
            let s_name_t = site.name.clone();
            let s_dom_t = site.domain.clone();
            let s_name_vh = site.name.clone();
            let s_name_qr = site.name.clone();
            let s_dom_qr = site.domain.clone();
            let s_http_qr = site.url_http.clone();
            let s_https_qr = site.url_https.clone();
            let s_path_dir = site.path.clone();
            let s_name_del = site.name.clone();
            let php_label = site
                .php_version
                .clone()
                .unwrap_or_else(|| "Default PHP".into());

            table = table.child(
                div()
                    .px(px(14.))
                    .py(px(10.))
                    .border_b_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .hover(move |s| s.bg(p.elevated))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(120.))
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(site_avatar(&site.name, 32., p.is_dark))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(SharedString::from(site.name.clone())),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("sl-open-{}", site.name)))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.5))
                                            .text_color(p.accent)
                                            .cursor_pointer()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                                open_url(&open_target);
                                            }))
                                            .child(SharedString::from(site.domain.clone()))
                                            .child(icon("external-link", 11., p.accent)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(stack_w))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .child(stack_badge(&site.framework, p.is_dark)),
                    )
                    .when(show_php_col, |el| {
                        el.child(
                            div()
                                .w(px(136.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .child(
                                    btn_small_icon(
                                        SharedString::from(format!("sl-php-{}", site.name)),
                                        "chevron-down",
                                        SharedString::from(php_label),
                                        p,
                                    )
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, ev: &gpui::MouseDownEvent, _w, cx| {
                                            cx.stop_propagation();
                                            let already_open = matches!(
                                                &this.open_dropdown,
                                                Some(TopDropdown::SitePhp { site_name, .. })
                                                    if site_name == &s_name_php
                                            );
                                            if already_open {
                                                this.open_dropdown = None;
                                            } else {
                                                this.open_dropdown = Some(TopDropdown::SitePhp {
                                                    site_name: s_name_php.clone(),
                                                    x: ev.position.x.into(),
                                                    y: ev.position.y.into(),
                                                });
                                            }
                                            cx.notify();
                                        }),
                                    ),
                                ),
                        )
                    })
                    .when(show_ssl_col, |el| {
                        el.child(
                            div()
                                .w(px(68.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .child(if site.ssl_enabled {
                                    pill("HTTPS", p.success_soft, p.success, p.success)
                                } else {
                                    pill("HTTP", p.elevated, p.muted, p.border)
                                }),
                        )
                    })
                    .child(
                        div()
                            .w(px(acts_w))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(5.))
                            .child(
                                btn_small_icon(
                                    SharedString::from(format!("sl-tun-{}", site.name)),
                                    "radio",
                                    if live_tunnel.is_some() { "Live" } else { "Share" },
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.active_modal = Some(ActiveModal::Tunnel {
                                        site_name: s_name_t.clone(),
                                        domain: s_dom_t.clone(),
                                    });
                                    cx.notify();
                                })),
                            )
                            .child(
                                icon_btn(
                                    SharedString::from(format!("sl-vh-{}", site.name)),
                                    "file-code",
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.active_modal = Some(ActiveModal::Vhost);
                                    this.load_apache_files_async(Some(s_name_vh.clone()));
                                    cx.notify();
                                })),
                            )
                            .child(
                                icon_btn(
                                    SharedString::from(format!("sl-qr-{}", site.name)),
                                    "qr-code",
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.active_modal = Some(ActiveModal::Qr {
                                        site_name: s_name_qr.clone(),
                                        domain: s_dom_qr.clone(),
                                        url_http: s_http_qr.clone(),
                                        url_https: s_https_qr.clone(),
                                    });
                                    cx.notify();
                                })),
                            )
                            .child(
                                icon_btn(
                                    SharedString::from(format!("sl-dir-{}", site.name)),
                                    "folder-open",
                                    p,
                                )
                                .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                    let _ = open_in_explorer(&s_path_dir);
                                })),
                            )
                            .child(
                                icon_btn_danger(
                                    SharedString::from(format!("sl-del-{}", site.name)),
                                    "trash-2",
                                    p,
                                )
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.active_modal =
                                        Some(ActiveModal::ConfirmDeleteSite(s_name_del.clone()));
                                    cx.notify();
                                })),
                            ),
                    ),
            );
        }
        root = root.child(table);
    }

    root
}
