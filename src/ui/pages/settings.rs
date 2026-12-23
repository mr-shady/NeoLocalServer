use crate::core::config::{self, ServicePortConfig};
use crate::core::{mcp, open_url, services};
use crate::ui::app::{ActiveModal, NeoApp, PickTarget, SettingsTab, ToastKind};
use crate::ui::theme::THEMES;
use crate::ui::widgets::{
    brand_icon, btn_danger_icon, btn_loading, btn_primary_icon, btn_small_icon, btn_surface_icon,
    card, icon, icon_btn, pill, render_markdown_notes, toggle_switch,
};
use gpui::{div, prelude::*, px, rgba, Context, FontWeight, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let cfg = app.config.clone();
    let prof = cfg.active_profile().clone();

    let mut root = div().flex().flex_col().gap(px(16.));

    let tabs: &[(SettingsTab, &str)] = &[
        (SettingsTab::General, "General"),
        (SettingsTab::Appearance, "Appearance"),
        (SettingsTab::Services, "Services & Ports"),
        (SettingsTab::SslHosts, "HTTPS & Hosts"),
        (SettingsTab::Apache, "Apache & VHosts"),
        (SettingsTab::Profiles, "Profiles"),
        (SettingsTab::Mcp, "AI & MCP"),
        (SettingsTab::About, "About & Updates"),
    ];

    root = root.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(19.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text)
                    .child("Settings"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(5.))
                    .children(tabs.iter().map(|(t, lbl)| {
                        let active = app.settings_tab == *t;
                        let tv = *t;
                        div()
                            .id(SharedString::from(format!("set-tab-{lbl}")))
                            .px(px(10.5))
                            .py(px(6.))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .bg(if active { p.accent } else { p.card })
                            .border_1()
                            .border_color(if active { p.accent } else { p.border })
                            .text_color(if active { p.accent_text } else { p.text })
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.settings_tab = tv;
                                if tv == SettingsTab::SslHosts {
                                    this.load_hosts_async();
                                } else if tv == SettingsTab::Apache {
                                    this.load_apache_files_async(None);
                                }
                                cx.notify();
                            }))
                            .child(*lbl)
                    })),
            ),
    );

    match app.settings_tab {
        SettingsTab::General => {
            let toggle_row = |id: &'static str, title: &'static str, desc: &'static str, checked: bool, on_toggle: Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)>| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(title),
                            )
                            .child(div().text_size(px(11.5)).text_color(p.muted).child(desc)),
                    )
                    .child(toggle_switch(id, checked, p).on_click(cx.listener(
                        move |this, _ev, _w, cx| {
                            on_toggle(this, cx);
                        },
                    )))
            };

            root = root.child(
                card(p)
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Workspace Paths & Defaults"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().text_size(px(11.5)).text_color(p.muted).child("Environment Root"))
                                    .child(app.set_root_input.clone()),
                            )
                            .child(btn_surface_icon("set-br-root", "folder-open", "Browse", p).on_click(
                                cx.listener(|this, _ev, _w, cx| {
                                    this.pick_path_async(PickTarget::SettingsRoot, false, cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().text_size(px(11.5)).text_color(p.muted).child("Document Root (www/)"))
                                    .child(app.set_www_input.clone()),
                            )
                            .child(btn_surface_icon("set-br-www", "folder-open", "Browse", p).on_click(
                                cx.listener(|this, _ev, _w, cx| {
                                    this.pick_path_async(PickTarget::SettingsWww, false, cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().text_size(px(11.5)).text_color(p.muted).child("Database Data Dir (data/)"))
                                    .child(app.set_data_input.clone()),
                            )
                            .child(btn_surface_icon("set-br-data", "folder-open", "Browse", p).on_click(
                                cx.listener(|this, _ev, _w, cx| {
                                    this.pick_path_async(PickTarget::SettingsData, false, cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().text_size(px(11.5)).text_color(p.muted).child("Hostname Template"))
                                    .child(app.set_tpl_input.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().text_size(px(11.5)).text_color(p.muted).child("DB Root Password"))
                                    .child(app.set_dbpass_input.clone()),
                            ),
                    )
                    .child(toggle_row(
                        "set-tog-autostart",
                        "Start Enabled Services on App Launch",
                        "Automatically launch Apache/Nginx + MariaDB when NeoLocalServer opens.",
                        cfg.start_all_on_launch,
                        Box::new(|this, cx| {
                            let mut c = this.core.get_config();
                            c.start_all_on_launch = !c.start_all_on_launch;
                            if let Ok(u) = this.core.save_config(c) {
                                this.config = u;
                                cx.notify();
                            }
                            this.refresh_all(cx);
                        }),
                    ))
                    .child(toggle_row(
                        "set-tog-tray",
                        "Hide to System Tray on Close",
                        "Clicking Close (X) hides the window to the System Tray (removed from Taskbar) while keeping servers running.",
                        cfg.minimize_to_tray,
                        Box::new(|this, cx| {
                            let mut c = this.core.get_config();
                            c.minimize_to_tray = !c.minimize_to_tray;
                            if let Ok(u) = this.core.save_config(c) {
                                this.config = u;
                                cx.notify();
                            }
                            this.refresh_all(cx);
                        }),
                    ))
                    .child(toggle_row(
                        "set-tog-min-tray",
                        "Minimize to System Tray Only",
                        "Clicking Minimize (_) hides NeoLocalServer from the Taskbar so it only appears in the Taskbar while open.",
                        cfg.hide_on_minimize,
                        Box::new(|this, cx| {
                            let mut c = this.core.get_config();
                            c.hide_on_minimize = !c.hide_on_minimize;
                            if let Ok(u) = this.core.save_config(c) {
                                this.config = u;
                                cx.notify();
                            }
                        }),
                    ))
                    .child(toggle_row(
                        "set-tog-winstart",
                        "Run at Windows Startup",
                        "Launch NeoLocalServer automatically when you sign in to Windows.",
                        cfg.run_at_startup,
                        Box::new(|this, cx| {
                            let mut c = this.core.get_config();
                            c.run_at_startup = !c.run_at_startup;
                            if let Ok(u) = this.core.save_config(c) {
                                this.config = u;
                                cx.notify();
                            }
                            this.refresh_all(cx);
                        }),
                    ))
                    .child(toggle_row(
                        "set-tog-autosync",
                        "Auto-Watch www/ & Sync Virtual Hosts",
                        "Detect new or removed site folders automatically and regenerate vhosts & SAN certs.",
                        prof.auto_sync_sites,
                        Box::new(|this, cx| {
                            let mut c = this.core.get_config();
                            let pr = c.active_profile_mut();
                            pr.auto_sync_sites = !pr.auto_sync_sites;
                            if let Ok(u) = this.core.save_config(c) {
                                this.config = u;
                                cx.notify();
                            }
                            this.refresh_all(cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pt(px(6.))
                            .child(
                                btn_surface_icon("set-regen-idx", "sparkles", "Regenerate www/index.php", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        let prof = this.core.active_profile();
                                        match config::write_default_index_php(&prof, true) {
                                            Ok(_) => this.push_toast(
                                                ToastKind::Success,
                                                "Regenerated www/index.php localhost portal.",
                                                cx,
                                            ),
                                            Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                        }
                                    })),
                            )
                            .child(
                                btn_primary_icon("set-save-gen", "save", "Save General Settings", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        let mut c = this.core.get_config();
                                        let pr = c.active_profile_mut();
                                        pr.root_dir = this.set_root_input.read(cx).value().trim().to_string();
                                        pr.document_root = this.set_www_input.read(cx).value().trim().to_string();
                                        pr.data_dir = this.set_data_input.read(cx).value().trim().to_string();
                                        pr.hostname_template = this.set_tpl_input.read(cx).value().trim().to_string();
                                        pr.db_root_password = this.set_dbpass_input.read(cx).value().to_string();
                                        match this.core.save_config(c) {
                                            Ok(_) => {
                                                this.refresh_all(cx);
                                                this.push_toast(ToastKind::Success, "General settings saved.", cx);
                                            }
                                            Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                        }
                                    })),
                            ),
                    ),
            );
        }
        SettingsTab::Appearance => {
            let mut grid = div().flex().flex_wrap().gap(px(12.));
            for th in THEMES {
                let active = cfg.theme == th.id;
                let tid = th.id.to_string();
                grid = grid.child(
                    card(p)
                        .id(SharedString::from(format!("theme-card-{}", th.id)))
                        .w(px(280.))
                        .flex_grow()
                        .p(px(14.))
                        .cursor_pointer()
                        .border_color(if active { p.accent } else { p.border })
                        .hover(move |s| s.border_color(p.border_strong))
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            if let Ok(updated) = this.core.set_theme(&tid) {
                                this.config = updated;
                                crate::ui::theme::apply_windows_titlebar_theme(&this.config.theme);
                                this.sync_input_palettes(cx);
                                cx.notify();
                            }
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .h(px(62.))
                                .w_full()
                                .rounded(px(8.))
                                .bg(rgba(th.preview_canvas))
                                .p(px(8.))
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .w(px(46.))
                                        .h_full()
                                        .rounded(px(5.))
                                        .bg(rgba(th.preview_card)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h_full()
                                        .rounded(px(5.))
                                        .bg(rgba(th.preview_card))
                                        .p(px(7.))
                                        .flex()
                                        .items_center()
                                        .child(
                                            div()
                                                .w(px(48.))
                                                .h(px(14.))
                                                .rounded(px(4.))
                                                .bg(rgba(th.preview_accent)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(th.label),
                                )
                                .when(active, |el| {
                                    el.child(pill("Active", p.accent_soft, p.accent, p.accent))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(p.muted)
                                .child(th.description),
                        ),
                );
            }
            root = root.child(grid);
        }
        SettingsTab::Services => {
            let mut list = card(p).overflow_hidden().flex().flex_col().child(
                div()
                    .px(px(16.))
                    .py(px(9.5))
                    .bg(p.elevated)
                    .border_b_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.muted)
                    .child("SERVICE")
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(28.))
                            .child(div().w(px(116.)).child("PORT"))
                            .child(div().w(px(82.)).flex().justify_end().child("AUTO-START")),
                    ),
            );
            for (sid, sname) in services::SERVICE_ORDER {
                let scfg = prof.services.get(*sid).cloned().unwrap_or(ServicePortConfig {
                    enabled: false,
                    port: 8080,
                    ssl_port: None,
                    ssl_enabled: false,
                    ui_port: None,
                });
                let is_running = app
                    .services
                    .iter()
                    .find(|s| s.id == *sid)
                    .map(|s| s.running)
                    .unwrap_or(false);
                let sid_en = (*sid).to_string();
                let sid_dec = (*sid).to_string();
                let sid_inc = (*sid).to_string();
                list = list.child(
                    div()
                        .px(px(16.))
                        .py(px(11.))
                        .border_b_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(brand_icon(sid, None, 28., p))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(*sname),
                                )
                                .when(is_running, |el| {
                                    el.child(pill("Running", p.success_soft, p.success, p.success))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    icon_btn(SharedString::from(format!("sp-dec-{sid}")), "minus", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            let mut c = this.core.get_config();
                                            if let Some(e) =
                                                c.active_profile_mut().services.get_mut(&sid_dec)
                                            {
                                                if e.port > 1 {
                                                    e.port -= 1;
                                                }
                                            }
                                            let _ = this.core.save_config(c);
                                            this.refresh_all(cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(12.5))
                                        .text_color(p.text)
                                        .w(px(58.))
                                        .child(SharedString::from(format!(":{}", scfg.port))),
                                )
                                .child(
                                    icon_btn(SharedString::from(format!("sp-inc-{sid}")), "plus", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            let mut c = this.core.get_config();
                                            if let Some(e) =
                                                c.active_profile_mut().services.get_mut(&sid_inc)
                                            {
                                                if e.port < 65534 {
                                                    e.port += 1;
                                                }
                                            }
                                            let _ = this.core.save_config(c);
                                            this.refresh_all(cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .w(px(82.))
                                        .flex()
                                        .justify_end()
                                        .child(
                                            toggle_switch(SharedString::from(format!("sp-en-{sid}")), scfg.enabled, p)
                                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                    let mut c = this.core.get_config();
                                                    let e = c
                                                        .active_profile_mut()
                                                        .services
                                                        .entry(sid_en.clone())
                                                        .or_insert(ServicePortConfig {
                                                            enabled: false,
                                                            port: 8080,
                                                            ssl_port: None,
                                                            ssl_enabled: false,
                                                            ui_port: None,
                                                        });
                                                    e.enabled = !e.enabled;
                                                    let _ = this.core.save_config(c);
                                                    this.refresh_all(cx);
                                                })),
                                        ),
                                ),
                        ),
                );
            }
            root = root.child(list);
        }
        SettingsTab::SslHosts => {
            root = root.child(
                card(p)
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text)
                                            .child("Shared Local Root CA & HTTPS"),
                                    )
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.5))
                                            .text_color(p.muted)
                                            .child(SharedString::from(app.ssl_status.ca_cert_path.clone())),
                                    ),
                            )
                            .child(if app.ssl_status.ca_trusted {
                                pill("Trusted in Windows Root Store", p.success_soft, p.success, p.success)
                            } else {
                                pill("Not Trusted Yet", p.warning_soft, p.warning, p.warning)
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(if app.busy_actions.contains("trust_ca") {
                                btn_loading("set-ssl-trust", "Trusting…", app.anim_phase, true, p)
                                    .into_any_element()
                            } else {
                                btn_primary_icon(
                                    "set-ssl-trust",
                                    "shield-check",
                                    "Trust Root CA & Reload Web",
                                    p,
                                )
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.trust_root_ca_async(cx);
                                }))
                                .into_any_element()
                            })
                            .child(if app.busy_actions.contains("sync_sites") {
                                btn_loading("set-ssl-sync", "Syncing…", app.anim_phase, false, p)
                                    .into_any_element()
                            } else {
                                btn_surface_icon(
                                    "set-ssl-sync",
                                    "refresh-cw",
                                    "Sync Hosts, VHosts & SAN Cert",
                                    p,
                                )
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.sync_sites_ssl_hosts_async(cx);
                                }))
                                .into_any_element()
                            })
                            .child(
                                btn_surface_icon("set-hosts-edit", "file-text", "Open Hosts Editor", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::Hosts);
                                        this.load_hosts_async();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        SettingsTab::Apache => {
            root = root.child(
                card(p)
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child("Apache httpd.conf & sites-enabled"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(8.))
                                    .child(if app.busy_actions.contains("reset_vhosts") {
                                        btn_loading(
                                            "set-ap-reset",
                                            "Resetting…",
                                            app.anim_phase,
                                            false,
                                            p,
                                        )
                                        .into_any_element()
                                    } else {
                                        btn_surface_icon(
                                            "set-ap-reset",
                                            "rotate-ccw",
                                            "Reset Auto VHosts",
                                            p,
                                        )
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.reset_auto_vhosts_async(cx);
                                        }))
                                        .into_any_element()
                                    })
                                    .child(
                                        btn_primary_icon("set-ap-open", "file-code", "Open VHost Editor", p)
                                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                                this.active_modal = Some(ActiveModal::Vhost);
                                                this.load_apache_files_async(None);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .children(app.apache_files.iter().map(|f| {
                                let fp = f.path.clone();
                                div()
                                    .id(SharedString::from(format!("set-ap-f-{}", f.name)))
                                    .px(px(12.))
                                    .py(px(8.))
                                    .rounded(px(8.))
                                    .bg(p.elevated)
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .hover(move |s| s.bg(p.hover))
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::Vhost);
                                        if let Ok(content) = std::fs::read_to_string(&fp) {
                                            this.vhost_selected_path = Some(fp.clone());
                                            this.vhost_editor_input
                                                .update(cx, |i, cx| i.set_value(content, cx));
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(icon("file-code", 14., p.accent))
                                            .child(
                                                div()
                                                    .font_family("JetBrains Mono")
                                                    .text_size(px(12.))
                                                    .text_color(p.text)
                                                    .child(SharedString::from(f.name.clone())),
                                            ),
                                    )
                                    .child(pill(
                                        if f.is_auto { "Auto" } else { "Custom" },
                                        p.accent_soft,
                                        p.accent,
                                        p.accent,
                                    ))
                            })),
                    ),
            );
        }
        SettingsTab::Profiles => {
            let mut pr_card = card(p).p(px(16.)).flex().flex_col().gap(px(10.)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Workspace Profiles"),
                    )
                    .child(
                        btn_primary_icon("set-new-prof", "plus", "New Profile", p).on_click(
                            cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = Some(ActiveModal::NewProfile);
                                cx.notify();
                            }),
                        ),
                    ),
            );
            for pr in &cfg.profiles {
                let active = pr.id == cfg.active_profile_id;
                let pid_sw = pr.id.clone();
                let pid_ren = pr.id.clone();
                let pname_ren = pr.name.clone();
                let pid_del = pr.id.clone();
                let pname_del = pr.name.clone();
                let proot_del = pr.root_dir.clone();
                pr_card = pr_card.child(
                    div()
                        .px(px(13.))
                        .py(px(10.))
                        .rounded(px(9.))
                        .bg(p.elevated)
                        .border_1()
                        .border_color(if active { p.accent } else { p.border })
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(pr.name.clone())),
                                )
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(11.5))
                                        .text_color(p.muted)
                                        .child(SharedString::from(pr.root_dir.clone())),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .when(!active, |el| {
                                    el.child(if app.busy_actions.contains("switch_profile") {
                                        btn_loading(
                                            SharedString::from(format!("pr-sw-{}", pr.id)),
                                            "Switching…",
                                            app.anim_phase,
                                            false,
                                            p,
                                        )
                                        .py(px(4.))
                                        .px(px(8.))
                                        .into_any_element()
                                    } else {
                                        btn_small_icon(
                                            SharedString::from(format!("pr-sw-{}", pr.id)),
                                            "arrow-left-right",
                                            "Switch",
                                            p,
                                        )
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.switch_profile_async(pid_sw.clone(), cx);
                                        }))
                                        .into_any_element()
                                    })
                                })
                                .when(active, |el| {
                                    el.child(pill("Active", p.success_soft, p.success, p.success))
                                })
                                .child(
                                    btn_small_icon(
                                        SharedString::from(format!("pr-ren-{}", pr.id)),
                                        "file-text",
                                        "Rename",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.new_profile_name_input
                                            .update(cx, |i, cx| i.set_value(pname_ren.clone(), cx));
                                        this.active_modal =
                                            Some(ActiveModal::RenameProfile { id: pid_ren.clone() });
                                        cx.notify();
                                    })),
                                )
                                .when(cfg.profiles.len() > 1, |el| {
                                    el.child(
                                        btn_danger_icon(
                                            SharedString::from(format!("pr-del-{}", pr.id)),
                                            "trash-2",
                                            "Delete",
                                            p,
                                        )
                                        .py(px(4.))
                                        .px(px(8.))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.active_modal = Some(ActiveModal::ConfirmDeleteProfile {
                                                id: pid_del.clone(),
                                                name: pname_del.clone(),
                                                root_dir: proot_del.clone(),
                                            });
                                            cx.notify();
                                        })),
                                    )
                                }),
                        ),
                );
            }
            root = root.child(pr_card);
        }
        SettingsTab::Mcp => {
            let cfg_json = mcp::mcp_client_config_json();
            let cli_cmd = format!("\"{}\" --mcp", mcp::current_binary_path());
            let cfg_copy = cfg_json.clone();
            let cli_copy = cli_cmd.clone();

            let mut intro = card(p)
                .p(px(18.))
                .flex()
                .flex_col()
                .gap(px(12.))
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
                                .gap(px(11.))
                                .child(
                                    div()
                                        .w(px(36.))
                                        .h(px(36.))
                                        .rounded(px(9.))
                                        .bg(p.accent_soft)
                                        .border_1()
                                        .border_color(p.accent)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon("sparkles", 18., p.accent)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .text_size(px(15.))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(p.text)
                                                        .child("Built-in MCP Server for AI Agents"),
                                                )
                                                .child(pill(
                                                    SharedString::from(format!(
                                                        "stdio • {} tools",
                                                        mcp::tool_catalog_summary().len()
                                                    )),
                                                    p.success_soft,
                                                    p.success,
                                                    p.success,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(p.muted)
                                                .child("Let Antigravity, Claude Desktop, Claude Code, Cursor, or VS Code inspect services, switch PHP, query MariaDB, read error logs, and manage .test sites directly."),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(if app.busy_actions.contains("mcp_test") {
                                    btn_loading(
                                        "mcp-test-btn",
                                        "Testing…",
                                        app.anim_phase,
                                        false,
                                        p,
                                    )
                                    .into_any_element()
                                } else {
                                    btn_surface_icon("mcp-test-btn", "play", "Test Handshake", p)
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.test_mcp_async(cx);
                                        }))
                                        .into_any_element()
                                })
                                .child(
                                    btn_primary_icon("mcp-copy-json", "copy", "Copy MCP JSON", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.copy_text(cfg_copy.clone(), "MCP JSON config", cx);
                                        })),
                                ),
                        ),
                );

            if let Some((ok, ref msg)) = app.mcp_test_status {
                intro = intro.child(
                    div()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(if ok { p.success_soft } else { p.danger_soft })
                        .border_1()
                        .border_color(if ok { p.success } else { p.danger })
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(icon(
                            if ok { "circle-check" } else { "triangle-alert" },
                            14.,
                            if ok { p.success } else { p.danger },
                        ))
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .text_color(if ok { p.success } else { p.danger })
                                .child(SharedString::from(msg.clone())),
                        ),
                );
            }

            intro = intro
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.muted)
                                        .child("CLIENT CONFIGURATION (MCP.JSON / CLAUDE_DESKTOP_CONFIG.JSON)"),
                                )
                                .child(
                                    btn_small_icon("mcp-copy-cli", "terminal", "Copy CLI Command", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.copy_text(cli_copy.clone(), "MCP CLI command", cx);
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .p(px(12.))
                                .rounded(px(9.))
                                .bg(p.input_bg)
                                .border_1()
                                .border_color(p.border)
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .line_height(px(17.5))
                                .text_color(p.text)
                                .child(SharedString::from(cfg_json)),
                        ),
                );

            let mut tools_card = card(p)
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(
                    div()
                        .px(px(16.))
                        .py(px(9.))
                        .bg(p.elevated)
                        .border_b_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.muted)
                        .child(SharedString::from(format!(
                            "EXPOSED MCP TOOLS ({})",
                            mcp::tool_catalog_summary().len()
                        )))
                        .child("PROTOCOL 2024-11-05 (STDIO)"),
                );

            for (t_name, t_desc) in mcp::tool_catalog_summary() {
                tools_card = tools_card.child(
                    div()
                        .px(px(16.))
                        .py(px(8.))
                        .border_b_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(14.))
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .flex_shrink_0()
                                .child(*t_name),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(12.))
                                .text_color(p.text_secondary)
                                .child(*t_desc),
                        ),
                );
            }

            root = root.child(intro).child(tools_card);
        }
        SettingsTab::About => {
            root = root.child(
                card(p)
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(14.))
                                    .child(brand_icon("neolocalserver", None, 48., p))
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
                                                            .text_size(px(18.))
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(p.text)
                                                            .child("NeoLocalServer"),
                                                    )
                                                    .child(pill(
                                                        SharedString::from(format!(
                                                            "v{} • Pure Rust + GPUI",
                                                            env!("CARGO_PKG_VERSION")
                                                        )),
                                                        p.accent_soft,
                                                        p.accent,
                                                        p.accent,
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .text_color(p.muted)
                                                    .child("GPU-accelerated, zero-WebView, single-process local development stack for Windows."),
                                            ),
                                    ),
                            )
                            .child(if app.busy_actions.contains("check_updates") {
                                btn_loading(
                                    "about-check-upd",
                                    "Checking…",
                                    app.anim_phase,
                                    true,
                                    p,
                                )
                                .into_any_element()
                            } else {
                                btn_primary_icon(
                                    "about-check-upd",
                                    "refresh-cw",
                                    "Check for Updates",
                                    p,
                                )
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.active_modal = Some(ActiveModal::Updates);
                                    this.check_updates_async(true);
                                    cx.notify();
                                }))
                                .into_any_element()
                            }),
                    )
                    .child(
                        div()
                            .px(px(14.))
                            .py(px(10.))
                            .rounded(px(9.))
                            .bg(p.elevated)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_size(px(12.5))
                                    .child(div().text_color(p.muted).child("Developed by"))
                                    .child(
                                        div()
                                            .id("about-author-link")
                                            .px(px(6.))
                                            .py(px(2.))
                                            .rounded(px(5.))
                                            .flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.accent)
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(p.accent_soft))
                                            .on_click(cx.listener(|_this, _ev, _w, _cx| {
                                                open_url("https://reza-nemati.ir");
                                            }))
                                            .child("Reza Nemati (reza-nemati.ir)")
                                            .child(icon("external-link", 12., p.accent)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        btn_small_icon("about-site-link", "globe", "Official Website", p)
                                            .on_click(cx.listener(|_this, _ev, _w, _cx| {
                                                open_url("https://mr-shady.github.io/NeoLocalServer/");
                                            })),
                                    )
                                    .child(
                                        btn_small_icon("about-gh-link", "external-link", "GitHub Repo", p)
                                            .on_click(cx.listener(|_this, _ev, _w, _cx| {
                                                open_url("https://github.com/mr-shady/NeoLocalServer");
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.muted)
                            .child("RELEASE HISTORY"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .children(app.changelog.iter().take(5).map(|rel| {
                                div()
                                    .p(px(14.))
                                    .rounded(px(10.))
                                    .bg(p.input_bg)
                                    .border_1()
                                    .border_color(p.border)
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(8.))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(8.))
                                                    .child(pill(
                                                        SharedString::from(format!("v{}", rel.version)),
                                                        p.accent_soft,
                                                        p.accent,
                                                        p.accent,
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_size(px(13.))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(p.text)
                                                            .child(SharedString::from(rel.name.clone())),
                                                    ),
                                            )
                                            .when_some(
                                                rel.published_at.clone().filter(|s| !s.is_empty()),
                                                |el, dt| {
                                                    el.child(
                                                        div()
                                                            .font_family("JetBrains Mono")
                                                            .text_size(px(11.))
                                                            .text_color(p.muted)
                                                            .child(SharedString::from(dt)),
                                                    )
                                                },
                                            ),
                                    )
                                    .child(render_markdown_notes(&rel.notes, p))
                            })),
                    ),
            );
        }
    }

    root
}
