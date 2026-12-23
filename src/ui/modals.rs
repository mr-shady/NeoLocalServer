use crate::core::bugs::{self, CreateBugInput};
use crate::core::{hosts, open_in_explorer, open_url, services, sites};
use crate::ui::app::{ActiveModal, NeoApp, PickTarget, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_accent_soft, btn_danger_icon, btn_loading, btn_primary_icon, btn_small_icon,
    btn_surface, btn_surface_icon, icon, indeterminate_bar, pill, progress_bar, qr_canvas,
    render_markdown_notes, spinner_canvas,
};
use gpui::{
    div, prelude::*, px, AnyElement, Context, ExternalPaths, FontWeight, MouseButton, SharedString,
};
use std::path::Path;

struct ModalSpec {
    icon_name: &'static str,
    title: String,
    width_px: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
}

pub fn render_active_modal(app: &NeoApp, cx: &mut Context<NeoApp>) -> Option<AnyElement> {
    let modal = app.active_modal.clone()?;
    let p = app.palette();

    let spec: ModalSpec = match modal {
        ActiveModal::StackWizard => render_stack_wizard(app, cx),
        ActiveModal::AddRuntime => render_add_runtime(app, cx),
        ActiveModal::NewSite => render_new_site(app, cx),
        ActiveModal::Tunnel { site_name, domain } => {
            render_tunnel_modal(app, &site_name, &domain, cx)
        }
        ActiveModal::Qr {
            site_name,
            domain,
            url_http,
            url_https,
        } => render_qr_modal(app, &site_name, &domain, &url_http, &url_https, cx),
        ActiveModal::Hosts => render_hosts_modal(app, cx),
        ActiveModal::Vhost => render_vhost_modal(app, cx),
        ActiveModal::Updates => render_updates_modal(app, cx),
        ActiveModal::ConfirmDeleteSite(name) => render_confirm_delete_site(app, &name, cx),
        ActiveModal::ConfirmDeleteDb(db) => render_confirm_delete_db(app, &db, cx),
        ActiveModal::ConfirmDeleteRuntime {
            category,
            folder_name,
            path,
        } => render_confirm_delete_runtime(app, &category, &folder_name, &path, cx),
        ActiveModal::ConfirmDeleteProfile { id, name, root_dir } => {
            render_confirm_delete_profile(app, &id, &name, &root_dir, cx)
        }
        ActiveModal::ConfirmShutdown => render_confirm_shutdown(app, cx),
        ActiveModal::NewProfile => render_new_profile(app, cx),
        ActiveModal::RenameProfile { id } => render_rename_profile(app, &id, cx),
        ActiveModal::NewBug => render_new_bug(app, cx),
        ActiveModal::TransferDatabases => render_transfer_databases(app, cx),
    };

    let modal_w = (app.viewport_w - 40.0).max(320.0).min(spec.width_px);
    let modal_max_h = (app.viewport_h - 44.0).clamp(320.0, 680.0);

    Some(
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .bg(p.backdrop)
            .flex()
            .items_center()
            .justify_center()
            .p(px(20.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.busy_label.is_none() && !this.db_transfer_running {
                        this.active_modal = None;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .id("modal-panel")
                    .w(px(modal_w))
                    .max_h(px(modal_max_h))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border_strong)
                    .rounded(px(14.))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_ev, _w, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        // Sticky Modal Header
                        div()
                            .flex_shrink_0()
                            .px(px(18.))
                            .py(px(13.))
                            .bg(p.sidebar)
                            .border_b_1()
                            .border_color(p.border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(9.))
                                    .child(icon(spec.icon_name, 16., p.accent))
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text)
                                            .child(SharedString::from(spec.title)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("modal-close-x")
                                    .p(px(5.))
                                    .rounded(px(6.))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(p.hover))
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        if matches!(
                                            this.active_modal,
                                            Some(ActiveModal::StackWizard) | Some(ActiveModal::AddRuntime)
                                        ) {
                                            this.core.cancel_install();
                                        }
                                        this.active_modal = None;
                                        cx.notify();
                                    }))
                                    .child(icon("x", 15., p.muted)),
                            ),
                    )
                    .child(
                        // Scrollable Middle Body
                        div()
                            .id("modal-body-scroll")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .p(px(18.))
                            .child(spec.body),
                    )
                    .when_some(spec.footer, |el, footer| {
                        // Sticky Fixed Footer (always visible without scrolling!)
                        el.child(
                            div()
                                .flex_shrink_0()
                                .px(px(18.))
                                .py(px(12.))
                                .bg(p.sidebar)
                                .border_t_1()
                                .border_color(p.border)
                                .child(footer),
                        )
                    }),
            )
            .into_any_element(),
    )
}

fn render_stack_wizard(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let has_laragon = app.laragon_detected.is_some();
    let is_laragon_tab = app.wizard_tab == "laragon" && has_laragon;
    let is_busy = app.busy_label.is_some();

    let mut body = div().flex().flex_col().gap(px(13.)).child(
        div()
            .text_size(px(12.5))
            .text_color(p.text_secondary)
            .child("Install and auto-configure Apache, PHP, MariaDB & phpMyAdmin ready to use in C:\\NeoLocalServer."),
    );

    if has_laragon {
        let lp = app.laragon_detected.clone().unwrap_or_default();
        body = body.child(
            div()
                .flex()
                .gap(px(8.))
                .child(
                    div()
                        .id("wiz-tab-lar")
                        .flex_1()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(9.))
                        .cursor_pointer()
                        .bg(if is_laragon_tab { p.accent } else { p.elevated })
                        .text_color(if is_laragon_tab { p.accent_text } else { p.text })
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(7.))
                        .hover(move |s| {
                            if is_laragon_tab {
                                s.bg(p.accent_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.wizard_tab = "laragon".into();
                            cx.notify();
                        }))
                        .child(icon(
                            "zap",
                            14.,
                            if is_laragon_tab { p.accent_text } else { p.accent },
                        ))
                        .child(SharedString::from(format!("Offline Import ({lp})"))),
                )
                .child(
                    div()
                        .id("wiz-tab-onl")
                        .flex_1()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(9.))
                        .cursor_pointer()
                        .bg(if !is_laragon_tab { p.accent } else { p.elevated })
                        .text_color(if !is_laragon_tab { p.accent_text } else { p.text })
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(7.))
                        .hover(move |s| {
                            if !is_laragon_tab {
                                s.bg(p.accent_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.wizard_tab = "online".into();
                            cx.notify();
                        }))
                        .child(icon(
                            "download",
                            14.,
                            if !is_laragon_tab { p.accent_text } else { p.accent },
                        ))
                        .child("Download Latest Online"),
                ),
        );
    }

    if is_laragon_tab {
        let cats = [
            ("apache", "Apache 2.4 + mod_fcgid", "HTTPS + auto virtual hosts"),
            ("php", "PHP (2 latest versions)", "Auto-enables extensions & php.ini"),
            ("mysql", "MariaDB (Latest)", "Default database engine + my.ini"),
            ("phpmyadmin", "phpMyAdmin", "Web DB UI at /phpmyadmin"),
            ("mailpit", "Mailpit", "Local SMTP catcher (:1025 / :8025)"),
            ("memcached", "Memcached", "Memory cache (:11211)"),
            ("nginx", "Nginx", "Lightweight FastCGI web server"),
        ];
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .children(cats.into_iter().map(|(cid, title, sub)| {
                    let sel = app.wizard_laragon_cats.contains(cid);
                    let key = cid.to_string();
                    div()
                        .id(SharedString::from(format!("wiz-lcat-{cid}")))
                        .px(px(12.))
                        .py(px(9.))
                        .rounded(px(9.))
                        .cursor_pointer()
                        .bg(if sel { p.accent_soft } else { p.elevated })
                        .border_1()
                        .border_color(if sel { p.accent } else { p.border })
                        .flex()
                        .items_center()
                        .justify_between()
                        .hover(move |s| {
                            if sel {
                                s.bg(p.accent_soft_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            if this.wizard_laragon_cats.contains(&key) {
                                this.wizard_laragon_cats.remove(&key);
                            } else {
                                this.wizard_laragon_cats.insert(key.clone());
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(brand_icon(cid, None, 28., p))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child(title),
                                        )
                                        .child(div().text_size(px(11.)).text_color(p.muted).child(sub)),
                                ),
                        )
                        .child(pill(
                            if sel { "Selected" } else { "Select" },
                            if sel { p.accent } else { p.card },
                            if sel { p.accent_text } else { p.muted },
                            p.border,
                        ))
                })),
        );
    } else {
        body = body.child(render_catalog_selector(app, false, cx));
    }

    let mut footer_col = div().flex().flex_col().gap(px(10.));
    if let Some(ref prog) = app.install_progress {
        footer_col = footer_col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(SharedString::from(prog.task.clone())),
                        )
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .child(SharedString::from(format!("{}%", prog.percent))),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(p.accent)
                        .child(SharedString::from(prog.message.clone())),
                )
                .child(progress_bar(prog.percent, p.accent, p)),
        );
    }

    footer_col = footer_col.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(if is_busy {
                btn_danger_icon("wiz-skip", "x", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.core.cancel_install();
                        this.push_toast(ToastKind::Info, "Cancelling installation…", cx);
                    },
                ))
            } else {
                btn_surface("wiz-skip", "Skip for Now", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        let mut cfg = this.core.get_config();
                        cfg.setup_wizard_completed = true;
                        let _ = this.core.save_config(cfg);
                        this.active_modal = None;
                        this.refresh_all(cx);
                    },
                ))
            })
            .child(if is_laragon_tab {
                btn_primary_icon("wiz-go-lar", "zap", "Import Selected Stack", p).on_click(
                    cx.listener(|this, _ev, _w, cx| {
                        this.import_laragon_stack_async(cx);
                    }),
                )
            } else {
                btn_primary_icon(
                    "wiz-go-onl",
                    "download",
                    SharedString::from(format!(
                        "Download & Configure ({})",
                        app.selected_catalog_ids.len()
                    )),
                    p,
                )
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    let chosen: Vec<_> = this
                        .catalog
                        .iter()
                        .filter(|c| this.selected_catalog_ids.contains(&c.id))
                        .cloned()
                        .collect();
                    this.download_selected_catalog_async(chosen, true, cx);
                }))
            }),
    );

    ModalSpec {
        icon_name: "sparkles",
        title: "Stack Setup Wizard".into(),
        width_px: 680.0,
        body: body.into_any_element(),
        footer: Some(footer_col.into_any_element()),
    }
}

fn catalog_matches_filter(cat: &str, filter: &str) -> bool {
    match filter {
        "all" => true,
        "web" => matches!(cat, "apache" | "nginx"),
        "db" => matches!(cat, "mysql" | "postgresql" | "mongodb" | "phpmyadmin"),
        "tools" => matches!(cat, "mailpit" | "redis" | "memcached" | "nodejs" | "python"),
        exact => cat == exact,
    }
}

const INSTALLER_GROUPS: &[(&str, &[(&str, &str)])] = &[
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
            ("postgresql", "PostgreSQL"),
            ("mongodb", "MongoDB"),
        ],
    ),
    ("LANGUAGES", &[("nodejs", "Node.js"), ("python", "Python")]),
];

fn installer_engine_label(cat: &str) -> &'static str {
    for (_, items) in INSTALLER_GROUPS {
        for (id, label) in *items {
            if *id == cat {
                return label;
            }
        }
    }
    "Runtime"
}

fn installed_list_for_cat<'a>(
    disc: &'a crate::core::discovery::DiscoveryResult,
    cat: &str,
) -> &'a [crate::core::discovery::RuntimeEntry] {
    match cat {
        "apache" => &disc.apache,
        "nginx" => &disc.nginx,
        "php" => &disc.php,
        "mysql" => &disc.mysql,
        "redis" => &disc.redis,
        "memcached" => &disc.memcached,
        "mailpit" => &disc.mailpit,
        "postgresql" => &disc.postgresql,
        "mongodb" => &disc.mongodb,
        "nodejs" => &disc.nodejs,
        "python" => &disc.python,
        "phpmyadmin" => &disc.phpmyadmin,
        _ => &[],
    }
}

fn render_catalog_item_row(
    app: &NeoApp,
    item: &crate::core::runtime_installer::CatalogItem,
    cx: &mut Context<NeoApp>,
) -> gpui::Stateful<gpui::Div> {
    let p = app.palette();
    let installed = app.is_catalog_item_installed(item);
    let selected = app.selected_catalog_ids.contains(&item.id);
    let id_owned = item.id.clone();
    let lbl_low = item.label.to_ascii_lowercase();
    let is_lts = lbl_low.contains(" lts");
    let is_rolling = lbl_low.contains("rolling");
    let is_snapshot = lbl_low.contains("snapshot") || lbl_low.contains("-dev");
    let is_nts = item.category == "php" && item.folder_name.to_ascii_lowercase().contains("-nts-");
    let is_ts = item.category == "php" && !is_nts;

    div()
        .id(SharedString::from(format!("cat-item-{}", item.id)))
        .px(px(11.))
        .py(px(8.5))
        .rounded(px(9.))
        .cursor_pointer()
        .bg(if selected { p.accent_soft } else { p.elevated })
        .border_1()
        .border_color(if selected {
            p.accent
        } else if installed {
            p.border
        } else {
            p.border_strong
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .hover(move |s| {
            if selected {
                s.bg(p.accent_soft_hover)
            } else {
                s.bg(p.hover)
            }
        })
        .on_click(cx.listener(move |this, _ev, _w, cx| {
            if this.selected_catalog_ids.contains(&id_owned) {
                this.selected_catalog_ids.remove(&id_owned);
            } else {
                this.selected_catalog_ids.insert(id_owned.clone());
            }
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .flex_1()
                .min_w(px(0.))
                // Crisp checkbox indicator
                .child(
                    div()
                        .w(px(17.))
                        .h(px(17.))
                        .rounded(px(5.))
                        .flex_shrink_0()
                        .bg(if selected { p.accent } else { p.input_bg })
                        .border_1()
                        .border_color(if selected { p.accent } else { p.border_strong })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected, |el| el.child(icon("check", 11., p.accent_text))),
                )
                .child(brand_icon(&item.category, None, 26., p))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(5.))
                                .child(
                                    div()
                                        .text_size(px(12.2))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(item.label.clone())),
                                )
                                .when(is_lts, |el| {
                                    el.child(pill("LTS", p.success_soft, p.success, p.success))
                                })
                                .when(is_rolling, |el| {
                                    el.child(pill("Rolling", p.accent_soft, p.accent, p.accent))
                                })
                                .when(is_snapshot, |el| {
                                    el.child(pill("Snapshot", p.warning_soft, p.warning, p.warning))
                                })
                                .when(is_ts, |el| {
                                    el.child(pill("TS", p.accent_soft, p.accent, p.accent))
                                })
                                .when(is_nts, |el| {
                                    el.child(pill("NTS", p.card, p.text_secondary, p.border))
                                })
                                .when(item.recommended && !is_lts && !installed, |el| {
                                    el.child(pill("Recommended", p.accent_soft, p.accent, p.accent))
                                })
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(10.5))
                                        .text_color(p.muted)
                                        .child(SharedString::from(item.size_hint.clone())),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.8))
                                .text_color(p.muted)
                                .child(SharedString::from(item.note.clone())),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .flex_shrink_0()
                .when(installed, |el| {
                    el.child(pill("Installed", p.success_soft, p.success, p.success))
                })
                .child(pill(
                    if selected {
                        if installed { "Reinstall" } else { "Queued" }
                    } else if installed {
                        "Reinstall"
                    } else {
                        "Available"
                    },
                    if selected {
                        p.accent
                    } else if installed {
                        p.card
                    } else {
                        p.accent_soft
                    },
                    if selected {
                        p.accent_text
                    } else if installed {
                        p.muted
                    } else {
                        p.accent
                    },
                    if selected { p.accent } else { p.border },
                )),
        )
}

fn render_installed_chips(
    installed: &[crate::core::discovery::RuntimeEntry],
    cat: &str,
    compact: bool,
    p: crate::ui::theme::Palette,
) -> gpui::Div {
    let mut row = div().flex().items_center().flex_wrap().gap(px(6.));
    if installed.is_empty() {
        return row.child(
            div()
                .text_size(px(11.))
                .text_color(p.muted)
                .child(if compact {
                    "Not installed"
                } else {
                    "No versions installed yet — select a build below to install & auto-configure."
                }),
        );
    }
    let limit = if compact { 3 } else { installed.len() };
    for entry in installed.iter().take(limit) {
        let mut label = format!("v{}", entry.version);
        if cat == "php" {
            if let Some(ts) = entry.thread_safe {
                label.push_str(if ts { " TS" } else { " NTS" });
            }
        }
        if entry.is_active {
            label.push_str(" • Active");
        }
        row = row.child(
            div()
                .px(px(if compact { 6.5 } else { 8.5 }))
                .py(px(if compact { 2. } else { 3.5 }))
                .rounded(px(6.))
                .bg(if entry.is_active { p.success_soft } else { p.elevated })
                .border_1()
                .border_color(if entry.is_active { p.success } else { p.border })
                .flex()
                .items_center()
                .gap(px(4.))
                .when(entry.is_active, |el| el.child(icon("check", 10.5, p.success)))
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(if compact { 10. } else { 11. }))
                        .font_weight(if entry.is_active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if entry.is_active { p.success } else { p.text_secondary })
                        .child(SharedString::from(label)),
                ),
        );
    }
    if compact && installed.len() > limit {
        row = row.child(
            div()
                .text_size(px(10.))
                .text_color(p.muted)
                .child(SharedString::from(format!("+{} more", installed.len() - limit))),
        );
    }
    row
}

fn render_catalog_selector(
    app: &NeoApp,
    use_sidebar: bool,
    cx: &mut Context<NeoApp>,
) -> impl IntoElement {
    let p = app.palette();
    let cur_filter = app.catalog_filter.clone();
    let fetching = app.catalog_fetching;

    let status_bar = div()
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(SharedString::from(if cur_filter == "all" {
                            "All Runtime Categories".to_string()
                        } else if matches!(cur_filter.as_str(), "web" | "db" | "tools") {
                            format!("Category: {}", cur_filter.to_uppercase())
                        } else {
                            installer_engine_label(&cur_filter).to_string()
                        })),
                )
                .when_some(app.catalog_live_sources, |el, n| {
                    el.child(pill(
                        SharedString::from(format!("Live • {n} sources")),
                        p.success_soft,
                        p.success,
                        p.success,
                    ))
                }),
        )
        .child(if fetching {
            btn_loading("cat-fetch-live", "Fetching…", app.anim_phase, false, p)
                .py(px(4.5))
                .px(px(9.5))
                .into_any_element()
        } else {
            btn_accent_soft("cat-fetch-live", "refresh-cw", "Fetch Latest Online", p)
                .py(px(4.5))
                .px(px(9.5))
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.fetch_live_catalog_async(cx);
                }))
                .into_any_element()
        });

    if !use_sidebar {
        // Compact pill toolbar mode for Stack Setup Wizard
        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(5.))
                    .children(
                        [
                            ("all", "All"),
                            ("php", "PHP"),
                            ("web", "Web"),
                            ("db", "Database"),
                            ("tools", "Tools & Lang"),
                        ]
                        .into_iter()
                        .map(|(fid, label)| {
                            let active = cur_filter == fid;
                            let fid_owned = fid.to_string();
                            div()
                                .id(SharedString::from(format!("cat-flt-{fid}")))
                                .px(px(9.))
                                .py(px(4.5))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(if active { p.accent } else { p.elevated })
                                .border_1()
                                .border_color(if active { p.accent } else { p.border })
                                .text_color(if active { p.accent_text } else { p.text })
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .hover(move |s| {
                                    if active {
                                        s.bg(p.accent_hover)
                                    } else {
                                        s.bg(p.hover)
                                    }
                                })
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.catalog_filter = fid_owned.clone();
                                    cx.notify();
                                }))
                                .child(label)
                        }),
                    ),
            )
            .child(if fetching {
                btn_loading("wiz-fetch-live", "Fetching…", app.anim_phase, false, p)
                    .py(px(4.5))
                    .px(px(9.5))
                    .into_any_element()
            } else {
                btn_accent_soft("wiz-fetch-live", "refresh-cw", "Fetch Latest", p)
                    .py(px(4.5))
                    .px(px(9.5))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.fetch_live_catalog_async(cx);
                    }))
                    .into_any_element()
            });

        let filtered: Vec<_> = app
            .catalog
            .iter()
            .filter(|item| catalog_matches_filter(&item.category, &cur_filter))
            .collect();

        return div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(toolbar)
            .children(filtered.into_iter().map(|item| render_catalog_item_row(app, item, cx)))
            .into_any_element();
    }

    // Pro Categorized Two-Pane Installer for AddRuntime modal
    let mut sidebar = div()
        .w(px(196.))
        .flex_shrink_0()
        .pr(px(8.))
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(4.));

    let total_installed_all = app.discovery.apache.len()
        + app.discovery.php.len()
        + app.discovery.mysql.len()
        + app.discovery.phpmyadmin.len()
        + app.discovery.nginx.len()
        + app.discovery.mailpit.len()
        + app.discovery.redis.len()
        + app.discovery.postgresql.len()
        + app.discovery.mongodb.len()
        + app.discovery.nodejs.len()
        + app.discovery.python.len();
    let total_queued = app.selected_catalog_ids.len();
    let all_active = cur_filter == "all";
    sidebar = sidebar.child(
        div()
            .id("inst-cat-all")
            .px(px(9.))
            .py(px(6.5))
            .rounded(px(8.))
            .cursor_pointer()
            .bg(if all_active { p.accent_soft } else { gpui::rgba(0x00000000).into() })
            .border_1()
            .border_color(if all_active { p.accent } else { gpui::rgba(0x00000000).into() })
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .hover(move |s| if all_active { s.bg(p.accent_soft_hover) } else { s.bg(p.hover) })
            .on_click(cx.listener(|this, _ev, _w, cx| {
                this.catalog_filter = "all".into();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(icon("layers", 14., if all_active { p.accent } else { p.muted }))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if all_active { p.accent } else { p.text })
                            .child("All Runtimes"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .when(total_queued > 0, |el| {
                        el.child(pill(
                            SharedString::from(format!("+{total_queued}")),
                            p.accent,
                            p.accent_text,
                            p.accent,
                        ))
                    })
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(10.5))
                            .text_color(p.muted)
                            .child(SharedString::from(total_installed_all.to_string())),
                    ),
            ),
    );

    for (group_title, items) in INSTALLER_GROUPS {
        let mut grp = div().flex().flex_col().gap(px(1.)).child(
            div()
                .px(px(8.))
                .pt(px(3.))
                .pb(px(1.))
                .text_size(px(9.2))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted)
                .child(*group_title),
        );
        for (id, label) in *items {
            let active = cur_filter == *id;
            let inst_cnt = installed_list_for_cat(&app.discovery, id).len();
            let q_cnt = app
                .catalog
                .iter()
                .filter(|c| c.category == *id && app.selected_catalog_ids.contains(&c.id))
                .count();
            let id_owned = (*id).to_string();
            grp = grp.child(
                div()
                    .id(SharedString::from(format!("inst-cat-{id}")))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .bg(if active { p.accent_soft } else { gpui::rgba(0x00000000).into() })
                    .border_1()
                    .border_color(if active { p.accent } else { gpui::rgba(0x00000000).into() })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .hover(move |s| if active { s.bg(p.accent_soft_hover) } else { s.bg(p.hover) })
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.catalog_filter = id_owned.clone();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .min_w(px(0.))
                            .child(brand_icon(id, None, 18., p))
                            .child(
                                div()
                                    .text_size(px(11.8))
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
                            .gap(px(4.))
                            .flex_shrink_0()
                            .when(q_cnt > 0, |el| {
                                el.child(pill(
                                    SharedString::from(format!("+{q_cnt}")),
                                    p.accent,
                                    p.accent_text,
                                    p.accent,
                                ))
                            })
                            .child(if inst_cnt > 0 {
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded(px(5.))
                                    .bg(p.success_soft)
                                    .font_family("JetBrains Mono")
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.success)
                                    .child(SharedString::from(inst_cnt.to_string()))
                                    .into_any_element()
                            } else {
                                div()
                                    .text_size(px(10.5))
                                    .text_color(p.muted)
                                    .child("—")
                                    .into_any_element()
                            }),
                    ),
            );
        }
        sidebar = sidebar.child(grp);
    }

    let mut right = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(status_bar);

    let is_single_engine = cur_filter != "all"
        && !matches!(cur_filter.as_str(), "web" | "db" | "tools");

    if is_single_engine {
        let installed = installed_list_for_cat(&app.discovery, &cur_filter);
        // 1. Installed Versions Summary Card
        right = right.child(
            div()
                .p(px(11.))
                .rounded(px(10.))
                .bg(p.input_bg)
                .border_1()
                .border_color(if installed.is_empty() { p.border } else { p.success })
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(brand_icon(&cur_filter, None, 20., p))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(if installed.is_empty() {
                                            p.muted
                                        } else {
                                            p.success
                                        })
                                        .child(SharedString::from(format!(
                                            "INSTALLED ON THIS PC ({})",
                                            installed.len()
                                        ))),
                                ),
                        ),
                )
                .child(render_installed_chips(installed, &cur_filter, false, p)),
        );

        // 2. Available Releases (uninstalled first, then already installed)
        let mut items: Vec<_> = app
            .catalog
            .iter()
            .filter(|c| c.category == cur_filter)
            .collect();
        items.sort_by_key(|c| app.is_catalog_item_installed(c));
        let avail_count = items.iter().filter(|c| !app.is_catalog_item_installed(c)).count();

        right = right.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.muted)
                        .child(SharedString::from(format!(
                            "AVAILABLE TO INSTALL ({avail_count} NEW • {} TOTAL)",
                            items.len()
                        ))),
                ),
        );

        if items.is_empty() {
            right = right.child(
                div()
                    .p(px(18.))
                    .rounded(px(9.))
                    .bg(p.elevated)
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(12.))
                    .text_color(p.muted)
                    .child("No online packages listed for this engine yet. Click 'Fetch Latest Online' or use 'Install Local ZIP / Folder'."),
            );
        } else {
            right = right.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(items.into_iter().map(|it| render_catalog_item_row(app, it, cx))),
            );
        }
    } else {
        // Grouped view for "All Runtimes" or group keys
        for (_, group_items) in INSTALLER_GROUPS {
            for (cat_id, cat_label) in *group_items {
                if !catalog_matches_filter(cat_id, &cur_filter) {
                    continue;
                }
                let mut items: Vec<_> = app
                    .catalog
                    .iter()
                    .filter(|c| c.category == *cat_id)
                    .collect();
                if items.is_empty() {
                    continue;
                }
                items.sort_by_key(|c| app.is_catalog_item_installed(c));
                let installed = installed_list_for_cat(&app.discovery, cat_id);
                let avail_new = items.iter().filter(|c| !app.is_catalog_item_installed(c)).count();

                right = right.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .pt(px(4.))
                                .pb(px(2.))
                                .flex()
                                .items_center()
                                .justify_between()
                                .flex_wrap()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .flex_wrap()
                                        .gap(px(7.))
                                        .child(brand_icon(cat_id, None, 19., p))
                                        .child(
                                            div()
                                                .text_size(px(12.2))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(p.text)
                                                .child(*cat_label),
                                        )
                                        .child(render_installed_chips(installed, cat_id, true, p)),
                                )
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(10.5))
                                        .text_color(p.muted)
                                        .child(SharedString::from(format!(
                                            "{avail_new} new / {} total",
                                            items.len()
                                        ))),
                                ),
                        )
                        .children(items.into_iter().map(|it| render_catalog_item_row(app, it, cx))),
                );
            }
        }
    }

    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(sidebar)
        .child(right)
        .into_any_element()
}

fn render_add_runtime(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let is_cat = app.add_runtime_tab == "catalog";
    let is_busy = app.busy_label.is_some();

    let mut body = div().flex().flex_col().gap(px(14.)).child(
        div()
            .flex()
            .gap(px(8.))
            .child(
                div()
                    .id("ar-tab-cat")
                    .flex_1()
                    .px(px(12.))
                    .py(px(7.5))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .bg(if is_cat { p.accent } else { p.elevated })
                    .text_color(if is_cat { p.accent_text } else { p.text })
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(7.))
                    .hover(move |s| if is_cat { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.add_runtime_tab = "catalog".into();
                        cx.notify();
                    }))
                    .child(icon("download", 14., if is_cat { p.accent_text } else { p.accent }))
                    .child("Online Multi-Select Catalog"),
            )
            .child(
                div()
                    .id("ar-tab-loc")
                    .flex_1()
                    .px(px(12.))
                    .py(px(7.5))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .bg(if !is_cat { p.accent } else { p.elevated })
                    .text_color(if !is_cat { p.accent_text } else { p.text })
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(7.))
                    .hover(move |s| if !is_cat { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.add_runtime_tab = "local".into();
                        cx.notify();
                    }))
                    .child(icon("package", 14., if !is_cat { p.accent_text } else { p.accent }))
                    .child("Install Local ZIP / Folder"),
            ),
    );

    if is_cat {
        body = body.child(render_catalog_selector(app, true, cx));
    } else {
        let cur_cat = app.local_install_category.clone();
        body = body
            .child(
                // Drag & Drop .ZIP dropzone (also works anywhere on the main window!)
                div()
                    .id("loc-zip-dropzone")
                    .p(px(18.))
                    .rounded(px(10.))
                    .bg(p.input_bg)
                    .border_2()
                    .border_color(p.border_strong)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .drag_over::<ExternalPaths>(move |s, _, _, _| {
                        s.bg(p.accent_soft).border_color(p.accent)
                    })
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, _w, cx| {
                        cx.stop_propagation();
                        this.handle_dropped_paths(paths.paths(), true, cx);
                    }))
                    .child(icon("package", 24., p.accent))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Drag & drop any runtime .ZIP file here"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .child("Auto-detects PHP, Apache, Nginx, MariaDB, phpMyAdmin, Redis, Mailpit, Node.js, or Python — or drop anywhere on the app window."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(
                        [
                            "apache", "php", "mysql", "phpmyadmin", "nginx", "postgresql",
                            "mongodb", "redis", "memcached", "mailpit", "nodejs", "python",
                        ]
                        .iter()
                        .map(|c| {
                            let active = cur_cat == *c;
                            let co = (*c).to_string();
                            div()
                                .id(SharedString::from(format!("loc-cat-{c}")))
                                .px(px(9.))
                                .py(px(5.5))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(if active { p.accent } else { p.elevated })
                                .text_color(if active { p.accent_text } else { p.text })
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .hover(move |s| {
                                    if active {
                                        s.bg(p.accent_hover)
                                    } else {
                                        s.bg(p.hover)
                                    }
                                })
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.local_install_category = co.clone();
                                    cx.notify();
                                }))
                                .child(brand_icon(c, None, 18., p))
                                .child(*c)
                        }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .child("Target Folder Name (optional — defaults to archive/folder name)"),
                    )
                    .child(app.local_folder_name_input.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        btn_primary_icon("loc-pick-zip", "package", "Pick Local .ZIP Archive…", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.pick_path_async(PickTarget::LocalZip, true, cx);
                            })),
                    )
                    .child(
                        btn_surface_icon("loc-pick-dir", "folder-open", "Pick Extracted Folder…", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.pick_path_async(PickTarget::LocalFolder, false, cx);
                            })),
                    ),
            );
    }

    // Sticky Footer (always visible without scrolling!)
    let mut footer_col = div().flex().flex_col().gap(px(10.));
    if let Some(ref prog) = app.install_progress {
        footer_col = footer_col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(SharedString::from(prog.task.clone())),
                        )
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .child(SharedString::from(format!("{}%", prog.percent))),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(p.accent)
                        .child(SharedString::from(prog.message.clone())),
                )
                .child(progress_bar(prog.percent, p.accent, p)),
        );
    }

    let footer_row = if is_cat {
        let sel_count = app.selected_catalog_ids.len();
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
                    .child(if is_busy {
                        btn_danger_icon("ar-cancel", "x", "Cancel Download", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.core.cancel_install();
                                this.push_toast(ToastKind::Info, "Cancelling active download…", cx);
                            }))
                            .into_any_element()
                    } else {
                        btn_surface("ar-cancel", "Close", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.active_modal = None;
                                cx.notify();
                            }))
                            .into_any_element()
                    })
                    .when(!is_busy && sel_count > 0, |el| {
                        el.child(
                            btn_small_icon("ar-clear-sel", "x", "Clear Selection", p).on_click(
                                cx.listener(|this, _ev, _w, cx| {
                                    this.selected_catalog_ids.clear();
                                    cx.notify();
                                }),
                            ),
                        )
                    }),
            )
            .child(
                btn_primary_icon(
                    "ar-install-sel",
                    "download",
                    SharedString::from(format!("Install Selected ({sel_count})")),
                    p,
                )
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    let chosen: Vec<_> = this
                        .catalog
                        .iter()
                        .filter(|c| this.selected_catalog_ids.contains(&c.id))
                        .cloned()
                        .collect();
                    this.download_selected_catalog_async(chosen, false, cx);
                })),
            )
    } else {
        div().flex().justify_end().child(
            btn_surface("ar-close-loc", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            })),
        )
    };

    ModalSpec {
        icon_name: "layers",
        title: "Runtime & Module Installer".into(),
        width_px: if is_cat { 880.0 } else { 700.0 },
        body: body.into_any_element(),
        footer: Some(footer_col.child(footer_row).into_any_element()),
    }
}

fn render_new_site(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let templates = [
        ("php", "PHP Starter"),
        ("html", "Static HTML"),
        ("wordpress", "WordPress Scaffold"),
        ("laravel", "Laravel Scaffold"),
    ];
    let body = div()
        .flex()
        .flex_col()
        .gap(px(13.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(11.5)).text_color(p.muted).child("Project Folder Name"))
                .child(app.new_site_name_input.clone()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(7.))
                .children(templates.into_iter().map(|(tid, lbl)| {
                    let active = app.new_site_template == tid;
                    let to = tid.to_string();
                    div()
                        .id(SharedString::from(format!("ns-tpl-{tid}")))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .bg(if active { p.accent } else { p.elevated })
                        .text_color(if active { p.accent_text } else { p.text })
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.new_site_template = to.clone();
                            cx.notify();
                        }))
                        .child(lbl)
                })),
        );

    let footer = div()
        .flex()
        .justify_end()
        .gap(px(8.))
        .child(btn_surface("ns-cancel", "Cancel", p).on_click(cx.listener(
            |this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            },
        )))
        .child(
            btn_primary_icon("ns-create", "plus", "Create Project", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    let name = this.new_site_name_input.read(cx).value().trim().to_string();
                    let tpl = this.new_site_template.clone();
                    let prof = this.core.active_profile();
                    match sites::create_quick_app(&prof, &name, &tpl) {
                        Ok(site) => {
                            this.new_site_name_input.update(cx, |i, cx| i.set_value("", cx));
                            this.active_modal = None;
                            this.refresh_all(cx);
                            this.sync_sites_ssl_hosts_async(cx);
                            this.push_toast(
                                ToastKind::Success,
                                format!("Created {} ({})", site.name, site.domain),
                                cx,
                            );
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                },
            )),
        );

    ModalSpec {
        icon_name: "globe",
        title: "Create New Local Site".into(),
        width_px: 480.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_tunnel_modal(
    app: &NeoApp,
    site_name: &str,
    domain: &str,
    cx: &mut Context<NeoApp>,
) -> ModalSpec {
    let p = app.palette();
    let installed = app.tunnel_status.cloudflared_installed;
    let live = app
        .tunnel_status
        .active_tunnels
        .iter()
        .find(|t| t.site_name == site_name)
        .cloned();
    let sn = site_name.to_string();
    let dom = domain.to_string();

    let mut body = div().flex().flex_col().gap(px(14.)).child(
        div()
            .flex()
            .items_center()
            .gap(px(11.))
            .child(brand_icon("cloudflare", None, 38., p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Cloudflare Quick Tunnel (Zero-Account Temporary HTTPS)"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Exposes your local site to any client or mobile device on the internet until you stop it."),
                    ),
            ),
    );

    let footer: AnyElement = if !installed {
        body = body.child(
            div()
                .p(px(14.))
                .rounded(px(10.))
                .bg(p.elevated)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_secondary)
                        .child("cloudflared.exe is not installed yet. Click below for a 1-click official GitHub install into bin/cloudflared."),
                )
                .when_some(app.tunnel_progress.clone(), |el, tp| {
                    el.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(div().text_size(px(12.)).text_color(p.accent).child(SharedString::from(tp.message)))
                            .child(progress_bar(tp.percent, p.accent, p)),
                    )
                }),
        );
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(btn_surface("tun-close", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            })))
            .child(
                btn_primary_icon("tun-install-cf", "download", "Install Cloudflare Tunnel (1-Click)", p)
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.install_cloudflared_async(cx);
                    })),
            )
            .into_any_element()
    } else if let Some(info) = live {
        let pub_url_open = info.public_url.clone();
        let pub_url_copy = info.public_url.clone();
        let sn_stop = sn.clone();
        body = body
            .child(
                div()
                    .p(px(14.))
                    .rounded(px(10.))
                    .bg(p.success_soft)
                    .border_1()
                    .border_color(p.success)
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(div().flex().child(pill("PUBLIC TUNNEL LIVE", p.success, p.accent_text, p.success)))
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(SharedString::from(info.public_url.clone())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .child(qr_canvas(info.public_url, 176.)),
            );
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                btn_danger_icon("tun-stop-btn", "square", "Stop Tunnel", p).on_click(cx.listener(
                    move |this, _ev, _w, cx| {
                        this.stop_tunnel_action(&sn_stop, cx);
                    },
                )),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        btn_surface_icon("tun-copy-pub", "copy", "Copy Link", p).on_click(
                            cx.listener(move |this, _ev, _w, cx| {
                                this.copy_text(pub_url_copy.clone(), "Public Tunnel URL", cx);
                            }),
                        ),
                    )
                    .child(
                        btn_primary_icon("tun-open-pub", "external-link", "Open Public URL", p)
                            .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                open_url(&pub_url_open);
                            })),
                    ),
            )
            .into_any_element()
    } else {
        let is_connecting = app
            .busy_label
            .as_deref()
            .map(|b| b.starts_with("Opening public tunnel"))
            .unwrap_or(false);
        if is_connecting {
            body = body.child(
                div()
                    .p(px(13.))
                    .rounded(px(10.))
                    .bg(p.accent_soft)
                    .border_1()
                    .border_color(p.accent)
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(spinner_canvas(app.anim_phase, 14., p.accent))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.accent)
                                    .child(SharedString::from(format!(
                                        "Connecting {domain} to Cloudflare Quick Tunnel…"
                                    ))),
                            ),
                    )
                    .child(indeterminate_bar(app.anim_phase, p.accent, 3.5, p))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_secondary)
                            .child("Usually takes 3–6 seconds. The public HTTPS URL & QR code will appear automatically."),
                    ),
            );
        }
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(btn_surface("tun-close", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            })))
            .child(if is_connecting {
                btn_loading("tun-connecting", "Connecting…", app.anim_phase, false, p)
                    .into_any_element()
            } else {
                btn_primary_icon("tun-start-btn", "radio", "Start Public Quick Tunnel", p)
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.start_tunnel_async(sn.clone(), dom.clone(), cx);
                    }))
                    .into_any_element()
            })
            .into_any_element()
    };

    ModalSpec {
        icon_name: "radio",
        title: format!("Public Tunnel — {domain}"),
        width_px: 560.0,
        body: body.into_any_element(),
        footer: Some(footer),
    }
}

fn render_qr_modal(
    app: &NeoApp,
    site_name: &str,
    domain: &str,
    url_http: &str,
    url_https: &str,
    cx: &mut Context<NeoApp>,
) -> ModalSpec {
    let p = app.palette();
    let lan_ip = app
        .metrics
        .as_ref()
        .map(|m| m.lan_ip.clone())
        .unwrap_or_else(|| "127.0.0.1".into());
    let lan_url = format!("http://{lan_ip}");
    let u_https = url_https.to_string();
    let u_http = url_http.to_string();

    let body = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .child(qr_canvas(u_https.clone(), 196.))
        .child(
            div()
                .font_family("JetBrains Mono")
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.accent)
                .child(SharedString::from(domain.to_string())),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(11.))
                        .py(px(7.))
                        .rounded(px(8.))
                        .bg(p.elevated)
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .text_color(p.text)
                                .flex_1()
                                .min_w(px(0.))
                                .child(SharedString::from(u_https.clone())),
                        )
                        .child(btn_small_icon("qr-cp-https", "copy", "Copy", p).on_click(
                            cx.listener(move |this, _ev, _w, cx| {
                                this.copy_text(u_https.clone(), "HTTPS URL", cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(11.))
                        .py(px(7.))
                        .rounded(px(8.))
                        .bg(p.elevated)
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .text_color(p.text_secondary)
                                .flex_1()
                                .min_w(px(0.))
                                .child(SharedString::from(format!("LAN: {lan_url}  ({u_http})"))),
                        )
                        .child(btn_small_icon("qr-cp-lan", "copy", "Copy LAN", p).on_click(
                            cx.listener(move |this, _ev, _w, cx| {
                                this.copy_text(lan_url.clone(), "LAN URL", cx);
                            }),
                        )),
                ),
        );

    ModalSpec {
        icon_name: "qr-code",
        title: format!("QR & LAN Share — {site_name}"),
        width_px: 470.0,
        body: body.into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .child(btn_surface("qr-close", "Close", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = None;
                        cx.notify();
                    },
                )))
                .into_any_element(),
        ),
    }
}

fn render_hosts_modal(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.muted)
                .child(if app.hosts_info.is_none() {
                    r"Loading C:\Windows\System32\drivers\etc\hosts…"
                } else {
                    r"C:\Windows\System32\drivers\etc\hosts — prompts for UAC elevation automatically if needed."
                }),
        )
        .child(app.hosts_editor_input.clone());

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            btn_surface_icon("hosts-open-ext", "external-link", "Open External Editor", p)
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    let prof = this.core.active_profile();
                    match hosts::open_hosts_in_editor(Path::new(&prof.root_dir)) {
                        Ok(m) => this.push_toast(ToastKind::Info, m, cx),
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                })),
        )
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(if app.busy_actions.contains("sync_sites") {
                    btn_loading("hosts-sync-btn", "Syncing…", app.anim_phase, false, p)
                        .into_any_element()
                } else {
                    btn_surface_icon("hosts-sync-btn", "refresh-cw", "Auto-Sync Sites", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.sync_sites_ssl_hosts_async(cx);
                            this.load_hosts_async();
                        }))
                        .into_any_element()
                })
                .child(if app.busy_actions.contains("save_hosts") {
                    btn_loading("hosts-save-btn", "Saving…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_primary_icon("hosts-save-btn", "save", "Save Hosts File", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            let content = this.hosts_editor_input.read(cx).value().to_string();
                            this.save_hosts_async(content, cx);
                        }))
                        .into_any_element()
                }),
        );

    ModalSpec {
        icon_name: "file-text",
        title: "Windows Hosts File Editor".into(),
        width_px: 740.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_apache_syntax_line(
    line_no: usize,
    raw: &str,
    p: crate::ui::theme::Palette,
) -> gpui::Div {
    let trimmed = raw.trim_start();
    let indent_len = raw.len().saturating_sub(trimmed.len());
    let indent = &raw[..indent_len];

    let mut content = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_wrap()
        .items_baseline()
        .font_family("JetBrains Mono")
        .text_size(px(12.))
        .line_height(px(19.));

    if !indent.is_empty() {
        content = content.child(div().whitespace_nowrap().child(SharedString::from(indent.to_string())));
    }

    if trimmed.is_empty() {
        content = content.child(" ");
    } else if trimmed.starts_with('#') {
        content = content.child(
            div()
                .text_color(p.muted)
                .child(SharedString::from(trimmed.to_string())),
        );
    } else if trimmed.starts_with('<') && trimmed.ends_with('>') {
        // Highlight <VirtualHost *:80>, <Directory "...">, </VirtualHost>, <IfModule ...>
        content = content.child(
            div()
                .text_color(p.accent)
                .font_weight(FontWeight::SEMIBOLD)
                .child(SharedString::from(trimmed.to_string())),
        );
    } else {
        // Split directive keyword from arguments & colorize quoted strings / ${VARS}
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let kw = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim_start();

        content = content.child(
            div()
                .text_color(p.warning)
                .font_weight(FontWeight::MEDIUM)
                .mr(px(6.))
                .child(SharedString::from(kw.to_string())),
        );

        if !rest.is_empty() {
            let mut in_quote = false;
            let mut buf = String::new();
            let mut segments: Vec<(bool, String)> = Vec::new();
            for ch in rest.chars() {
                if ch == '"' {
                    if in_quote {
                        buf.push('"');
                        segments.push((true, std::mem::take(&mut buf)));
                        in_quote = false;
                    } else {
                        if !buf.is_empty() {
                            segments.push((false, std::mem::take(&mut buf)));
                        }
                        buf.push('"');
                        in_quote = true;
                    }
                } else {
                    buf.push(ch);
                }
            }
            if !buf.is_empty() {
                segments.push((in_quote, buf));
            }
            for (is_str, seg) in segments {
                let color = if is_str || seg.contains("${") {
                    p.success
                } else {
                    p.text
                };
                content = content.child(div().text_color(color).child(SharedString::from(seg)));
            }
        }
    }

    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .px(px(10.))
        .py(px(1.))
        .hover(move |s| s.bg(p.elevated))
        .child(
            div()
                .w(px(30.))
                .flex_shrink_0()
                .font_family("JetBrains Mono")
                .text_size(px(11.))
                .line_height(px(19.))
                .text_color(p.muted)
                .child(SharedString::from(format!("{line_no:>3}"))),
        )
        .child(content)
}

fn render_vhost_modal(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let sel_path = app.vhost_selected_path.clone();
    let query = app
        .vhost_search_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let filtered_files: Vec<_> = app
        .apache_files
        .iter()
        .filter(|f| query.is_empty() || f.name.to_ascii_lowercase().contains(&query))
        .collect();
    let total_files = app.apache_files.len();
    let shown_files = filtered_files.len();
    let sel_name = app
        .apache_files
        .iter()
        .find(|f| sel_path.as_deref() == Some(f.path.as_str()))
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "Select a config file".into());
    let syntax_mode = app.vhost_syntax_view;

    let left_w = if app.viewport_w < 1020.0 { 205.0 } else { 262.0 };
    let split_h = (app.viewport_h - 210.0).clamp(280.0, 500.0);

    // Fixed-height split-pane so left file list scrolls independently while right editor stays strictly pinned!
    let left_pane = div()
        .w(px(left_w))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .flex_shrink_0()
                .child(app.vhost_search_input.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(2.))
                        .text_size(px(11.))
                        .text_color(p.muted)
                        .child(SharedString::from(if query.is_empty() {
                            format!("{total_files} config file(s)")
                        } else {
                            format!("Showing {shown_files} of {total_files}")
                        }))
                        .when(!query.is_empty(), |el| {
                            el.child(
                                div()
                                    .id("vh-clear-search")
                                    .text_color(p.accent)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.vhost_search_input
                                            .update(cx, |i, cx| i.set_value(String::new(), cx));
                                        cx.notify();
                                    }))
                                    .child("Clear"),
                            )
                        }),
                ),
        )
        .child(
            div()
                .id("vh-file-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .pr(px(3.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(filtered_files.into_iter().map(|f| {
                    let active = sel_path.as_deref() == Some(f.path.as_str());
                    let fpath = f.path.clone();
                    let ico = if f.kind == "main" { "settings" } else { "file-code" };
                    div()
                        .id(SharedString::from(format!("vh-f-{}", f.name)))
                        .px(px(9.))
                        .py(px(6.5))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .bg(if active { p.accent_soft } else { p.elevated })
                        .border_1()
                        .border_color(if active { p.accent } else { p.border })
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .hover(move |s| {
                            if active {
                                s.bg(p.accent_soft_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            if let Ok(text) = std::fs::read_to_string(&fpath) {
                                this.vhost_selected_path = Some(fpath.clone());
                                this.vhost_syntax_status = None;
                                this.vhost_editor_input
                                    .update(cx, |i, cx| i.set_value(text, cx));
                                cx.notify();
                            }
                        }))
                        .child(icon(ico, 13., if active { p.accent } else { p.muted }))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .font_family("JetBrains Mono")
                                .text_size(px(11.5))
                                .text_color(if active { p.accent } else { p.text })
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(SharedString::from(f.name.clone())),
                        )
                })),
        );

    let editor_content = app.vhost_editor_input.read(cx).value().to_string();
    let right_pane = div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            // Editor Toolbar (filename + Edit/Syntax toggle + live httpd -t status)
            div()
                .flex_shrink_0()
                .px(px(11.))
                .py(px(7.))
                .rounded(px(8.))
                .bg(p.elevated)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(icon("file-code", 13.5, p.accent))
                        .child(
                            div()
                                .font_family("JetBrains Mono")
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(SharedString::from(sel_name)),
                        )
                        .when_some(app.vhost_syntax_status.clone(), |el, (ok, msg)| {
                            let short = if ok {
                                "Syntax OK".to_string()
                            } else {
                                msg.lines().next().unwrap_or("Syntax Error").chars().take(34).collect()
                            };
                            el.child(pill(
                                SharedString::from(short),
                                if ok { p.success_soft } else { p.danger_soft },
                                if ok { p.success } else { p.danger },
                                if ok { p.success } else { p.danger },
                            ))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex()
                                .rounded(px(7.))
                                .p(px(2.))
                                .bg(p.input_bg)
                                .border_1()
                                .border_color(p.border)
                                .child(
                                    div()
                                        .id("vh-mode-edit")
                                        .px(px(8.))
                                        .py(px(3.5))
                                        .rounded(px(5.5))
                                        .cursor_pointer()
                                        .bg(if !syntax_mode { p.accent } else { gpui::rgba(0x00000000).into() })
                                        .text_color(if !syntax_mode { p.accent_text } else { p.muted })
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.vhost_syntax_view = false;
                                            cx.notify();
                                        }))
                                        .child("Edit"),
                                )
                                .child(
                                    div()
                                        .id("vh-mode-syntax")
                                        .px(px(8.))
                                        .py(px(3.5))
                                        .rounded(px(5.5))
                                        .cursor_pointer()
                                        .bg(if syntax_mode { p.accent } else { gpui::rgba(0x00000000).into() })
                                        .text_color(if syntax_mode { p.accent_text } else { p.muted })
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .on_click(cx.listener(|this, _ev, _w, cx| {
                                            this.vhost_syntax_view = true;
                                            cx.notify();
                                        }))
                                        .child("Syntax View"),
                                ),
                        )
                        .child(if app.busy_actions.contains("vhost_test") {
                            btn_loading("vh-check-syntax", "Testing…", app.anim_phase, false, p)
                                .py(px(4.5))
                                .px(px(8.5))
                                .into_any_element()
                        } else {
                            btn_small_icon("vh-check-syntax", "check", "Test Syntax", p)
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.test_apache_syntax_async(cx);
                                }))
                                .into_any_element()
                        }),
                ),
        )
        .child(if syntax_mode {
            div()
                .id("vh-syntax-preview")
                .flex_1()
                .min_h(px(0.))
                .rounded(px(8.))
                .bg(p.input_bg)
                .border_1()
                .border_color(p.border)
                .overflow_y_scroll()
                .py(px(8.))
                .flex()
                .flex_col()
                .children(
                    editor_content
                        .lines()
                        .enumerate()
                        .map(|(i, line)| render_apache_syntax_line(i + 1, line, p)),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_h(px(0.))
                .child(app.vhost_editor_input.clone())
                .into_any_element()
        });

    let body = div()
        .h(px(split_h))
        .flex()
        .gap(px(12.))
        .child(left_pane)
        .child(right_pane);

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .child(if app.busy_actions.contains("reset_vhosts") {
            btn_loading("vh-reset", "Resetting…", app.anim_phase, false, p).into_any_element()
        } else {
            btn_surface_icon("vh-reset", "rotate-ccw", "Reset [auto] VHosts", p)
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.reset_auto_vhosts_async(cx);
                }))
                .into_any_element()
        })
        .child(if app.busy_actions.contains("vhost_save") {
            btn_loading("vh-save", "Saving…", app.anim_phase, true, p).into_any_element()
        } else {
            btn_primary_icon("vh-save", "save", "Save & Validate (httpd -t)", p)
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    let Some(path) = this.vhost_selected_path.clone() else {
                        return;
                    };
                    let content = this.vhost_editor_input.read(cx).value().to_string();
                    this.save_vhost_async(path, content, cx);
                }))
                .into_any_element()
        });

    ModalSpec {
        icon_name: "file-code",
        title: "Apache Virtual Hosts & httpd.conf".into(),
        width_px: 940.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_updates_modal(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let mut body = div().flex().flex_col().gap(px(13.));

    if let Some(ref info) = app.update_info {
        body = body.child(
            div()
                .p(px(14.))
                .rounded(px(10.))
                .bg(if info.has_update { p.accent_soft } else { p.elevated })
                .border_1()
                .border_color(if info.has_update { p.accent } else { p.border })
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text)
                        .child(SharedString::from(if info.has_update {
                            format!("Update Available: v{}", info.latest_version)
                        } else {
                            format!("You're up to date (v{})", info.current_version)
                        })),
                )
                .when_some(info.error.clone(), |el, e| {
                    el.child(div().text_size(px(11.5)).text_color(p.warning).child(SharedString::from(e)))
                }),
        );
    }

    let releases = app
        .update_info
        .as_ref()
        .filter(|u| !u.releases.is_empty())
        .map(|u| &u.releases)
        .unwrap_or(&app.changelog);

    body = body.child(
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(releases.iter().take(6).map(|rel| {
                div()
                    .p(px(12.))
                    .rounded(px(9.))
                    .bg(p.input_bg)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .flex_col()
                    .gap(px(4.))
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
                    .child(render_markdown_notes(&rel.notes, p))
            })),
    );

    let mut footer_col = div().flex().flex_col().gap(px(8.));
    if let Some(ref prog) = app.update_progress {
        footer_col = footer_col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(12.)).text_color(p.accent).child(SharedString::from(prog.message.clone())))
                .child(progress_bar(prog.percent, p.accent, p)),
        );
    }

    let dl_opt = app
        .update_info
        .as_ref()
        .filter(|u| u.has_update)
        .and_then(|u| u.download_url.clone());

    footer_col = footer_col.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(if app.busy_actions.contains("check_updates") {
                btn_loading("upd-recheck", "Checking…", app.anim_phase, false, p)
                    .into_any_element()
            } else {
                btn_surface_icon("upd-recheck", "refresh-cw", "Recheck GitHub", p)
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.check_updates_async(true);
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(btn_surface("upd-close", "Close", p).on_click(cx.listener(
                        |this, _ev, _w, cx| {
                            this.active_modal = None;
                            cx.notify();
                        },
                    )))
                    .when_some(dl_opt, |el, url| {
                        el.child(
                            btn_primary_icon("upd-download", "download", "Download & Install", p)
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.download_update_async(url.clone(), cx);
                                })),
                        )
                    }),
            ),
    );

    ModalSpec {
        icon_name: "circle-arrow-up",
        title: "Software Updates & Changelog".into(),
        width_px: 620.0,
        body: body.into_any_element(),
        footer: Some(footer_col.into_any_element()),
    }
}

fn render_confirm_delete_site(
    app: &NeoApp,
    site_name: &str,
    cx: &mut Context<NeoApp>,
) -> ModalSpec {
    let p = app.palette();
    let sn = site_name.to_string();
    ModalSpec {
        icon_name: "triangle-alert",
        title: format!("Delete Site \"{site_name}\"?"),
        width_px: 440.0,
        body: div()
            .text_size(px(13.))
            .text_color(p.text_secondary)
            .child(SharedString::from(format!(
                "This will permanently delete folder \"{site_name}\" from www/ and remove its virtual host."
            )))
            .into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(btn_surface("cd-site-no", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = None;
                        cx.notify();
                    },
                )))
                .child(if app.busy_actions.contains("delete_site") {
                    btn_loading("cd-site-yes", "Deleting…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_danger_icon("cd-site-yes", "trash-2", "Delete Permanently", p)
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.delete_site_async(sn.clone(), cx);
                        }))
                        .into_any_element()
                })
                .into_any_element(),
        ),
    }
}

fn render_confirm_delete_db(app: &NeoApp, db_name: &str, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let dn = db_name.to_string();
    ModalSpec {
        icon_name: "triangle-alert",
        title: format!("Drop Database \"{db_name}\"?"),
        width_px: 440.0,
        body: div()
            .text_size(px(13.))
            .text_color(p.text_secondary)
            .child(SharedString::from(format!(
                "Permanently execute DROP DATABASE `{db_name}`? Take a Snapshot .sql first if you might need this data."
            )))
            .into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(btn_surface("cd-db-no", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = None;
                        cx.notify();
                    },
                )))
                .child(if app.busy_actions.contains("db_drop") {
                    btn_loading("cd-db-yes", "Dropping…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_danger_icon("cd-db-yes", "trash-2", "Drop Database", p)
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.drop_database_async(dn.clone(), cx);
                        }))
                        .into_any_element()
                })
                .into_any_element(),
        ),
    }
}

fn render_confirm_delete_runtime(
    app: &NeoApp,
    category: &str,
    folder_name: &str,
    path: &str,
    cx: &mut Context<NeoApp>,
) -> ModalSpec {
    let p = app.palette();
    let cat_owned = category.to_string();
    let path_owned = path.to_string();
    ModalSpec {
        icon_name: "triangle-alert",
        title: format!("Delete \"{folder_name}\"?"),
        width_px: 480.0,
        body: div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(p.text_secondary)
                    .child(SharedString::from(format!(
                        "This permanently deletes the {category} runtime folder from disk. This action cannot be undone."
                    ))),
            )
            .child(
                div()
                    .px(px(11.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(p.input_bg)
                    .border_1()
                    .border_color(p.border)
                    .font_family("JetBrains Mono")
                    .text_size(px(11.5))
                    .text_color(p.text)
                    .child(SharedString::from(path.to_string())),
            )
            .into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(btn_surface("cd-rt-no", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = None;
                        cx.notify();
                    },
                )))
                .child(if app.busy_actions.contains("delete_runtime") {
                    btn_loading("cd-rt-yes", "Deleting…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_danger_icon("cd-rt-yes", "trash-2", "Delete Folder", p)
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.delete_runtime_async(cat_owned.clone(), path_owned.clone(), cx);
                        }))
                        .into_any_element()
                })
                .into_any_element(),
        ),
    }
}

fn render_confirm_shutdown(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let running_count = app.services.iter().filter(|s| s.running).count();
    let busy = app.busy_actions.contains("shutdown");
    let lead = if running_count > 0 {
        format!(
            "Stop all running local server services ({running_count} active) and completely exit NeoLocalServer?"
        )
    } else {
        "Exit NeoLocalServer completely?".into()
    };
    ModalSpec {
        icon_name: "power",
        title: "Shutdown Local Server".into(),
        width_px: 430.0,
        body: div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(p.text)
                    .child(SharedString::from(lead)),
            )
            .child(
                div()
                    .px(px(11.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(p.danger_soft)
                    .border_1()
                    .border_color(p.danger)
                    .text_size(px(12.))
                    .text_color(p.text)
                    .child("Only NeoLocalServer and its local services (Apache, Nginx, MariaDB, Redis, etc.) will stop. Your computer will not shut down."),
            )
            .into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(btn_surface("sd-cancel", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        if !this.busy_actions.contains("shutdown") {
                            this.active_modal = None;
                            cx.notify();
                        }
                    },
                )))
                .child(if busy {
                    btn_loading("sd-confirm", "Shutting down…", app.anim_phase, false, p)
                        .into_any_element()
                } else {
                    btn_danger_icon("sd-confirm", "power", "Shutdown Server", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.shutdown_and_quit_async(cx);
                        }))
                        .into_any_element()
                })
                .into_any_element(),
        ),
    }
}

fn render_confirm_delete_profile(
    app: &NeoApp,
    id: &str,
    name: &str,
    root_dir: &str,
    cx: &mut Context<NeoApp>,
) -> ModalSpec {
    let p = app.palette();
    let id_owned = id.to_string();
    let name_owned = name.to_string();
    ModalSpec {
        icon_name: "trash-2",
        title: "Delete Workspace Profile".into(),
        width_px: 440.0,
        body: div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(p.text)
                    .child(SharedString::from(format!(
                        "Remove profile '{name}' from NeoLocalServer?"
                    ))),
            )
            .child(
                div()
                    .px(px(11.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(p.input_bg)
                    .border_1()
                    .border_color(p.border)
                    .font_family("JetBrains Mono")
                    .text_size(px(11.5))
                    .text_color(p.text)
                    .child(SharedString::from(root_dir.to_string())),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(p.muted)
                    .child("Only the profile entry in config.json is removed. Your project files, runtimes, and databases on disk will NOT be deleted."),
            )
            .into_any_element(),
        footer: Some(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(btn_surface("cd-pr-no", "Cancel", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.active_modal = None;
                        cx.notify();
                    },
                )))
                .child(
                    btn_danger_icon("cd-pr-yes", "trash-2", "Delete Profile", p).on_click(
                        cx.listener(move |this, _ev, _w, cx| {
                            match this.core.delete_profile(&id_owned) {
                                Ok(new_cfg) => {
                                    this.config = new_cfg;
                                    this.active_modal = None;
                                    this.push_toast(
                                        ToastKind::Info,
                                        format!("Removed profile '{name_owned}'."),
                                        cx,
                                    );
                                    this.refresh_all(cx);
                                }
                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                            }
                        }),
                    ),
                )
                .into_any_element(),
        ),
    }
}

fn render_new_profile(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(11.5)).text_color(p.muted).child("Profile Name"))
                .child(app.new_profile_name_input.clone()),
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
                        .child(div().text_size(px(11.5)).text_color(p.muted).child("Root Directory"))
                        .child(app.new_profile_root_input.clone()),
                )
                .child(btn_surface_icon("np-browse", "folder-open", "Browse", p).on_click(
                    cx.listener(|this, _ev, _w, cx| {
                        this.pick_path_async(PickTarget::NewProfileRoot, false, cx);
                    }),
                )),
        );

    let footer = div()
        .flex()
        .justify_end()
        .gap(px(8.))
        .child(btn_surface("np-cancel", "Cancel", p).on_click(cx.listener(
            |this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            },
        )))
        .child(
            btn_primary_icon("np-create", "plus", "Create Profile", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    let name = this.new_profile_name_input.read(cx).value().trim().to_string();
                    let root = this.new_profile_root_input.read(cx).value().trim().to_string();
                    if name.is_empty() || root.is_empty() {
                        this.push_toast(ToastKind::Error, "Name and Root Directory are required.", cx);
                        return;
                    }
                    match this.core.create_standalone_profile(&name, &root) {
                        Ok(_) => {
                            this.active_modal = None;
                            this.refresh_all(cx);
                            this.push_toast(ToastKind::Success, format!("Created profile {name}."), cx);
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                },
            )),
        );

    ModalSpec {
        icon_name: "server",
        title: "Create Workspace Profile".into(),
        width_px: 480.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_new_bug(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(11.5)).text_color(p.muted).child("Bug Title"))
                .child(app.bug_title_input.clone()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(11.5)).text_color(p.muted).child("Severity"))
                .child(
                    div()
                        .flex()
                        .gap(px(6.))
                        .children(["critical", "high", "medium", "low"].iter().map(|sv| {
                            let active = app.new_bug_severity == *sv;
                            let so = (*sv).to_string();
                            div()
                                .id(SharedString::from(format!("nb-sev-{sv}")))
                                .px(px(10.))
                                .py(px(5.))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(if active { p.accent } else { p.elevated })
                                .text_color(if active { p.accent_text } else { p.text })
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.new_bug_severity = so.clone();
                                    cx.notify();
                                }))
                                .child(SharedString::from(sv.to_uppercase()))
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(11.5)).text_color(p.muted).child("Description / Steps"))
                .child(app.bug_desc_input.clone()),
        );

    let footer = div()
        .flex()
        .justify_end()
        .gap(px(8.))
        .child(btn_surface("nb-cancel", "Cancel", p).on_click(cx.listener(
            |this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            },
        )))
        .child(
            btn_primary_icon("nb-save", "plus", "Create Ticket", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    let title = this.bug_title_input.read(cx).value().trim().to_string();
                    if title.is_empty() {
                        this.push_toast(ToastKind::Error, "Title is required.", cx);
                        return;
                    }
                    let desc = this.bug_desc_input.read(cx).value().to_string();
                    let input = CreateBugInput {
                        site_name: this.new_bug_site.clone(),
                        title,
                        description: desc,
                        severity: this.new_bug_severity.clone(),
                        tags: Vec::new(),
                        file_path: None,
                        line_number: None,
                        log_excerpt: None,
                        php_version: this.config.active_profile().active_versions.php.clone(),
                    };
                    match bugs::create_bug_in(&bugs::bugs_file_path(), input) {
                        Ok(_) => {
                            this.bug_title_input.update(cx, |i, cx| i.set_value("", cx));
                            this.bug_desc_input.update(cx, |i, cx| i.set_value("", cx));
                            this.active_modal = None;
                            this.bugs = bugs::load_bugs_from(&bugs::bugs_file_path());
                            this.push_toast(ToastKind::Success, "Bug ticket created.", cx);
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                },
            )),
        );

    ModalSpec {
        icon_name: "bug",
        title: "New Bug Ticket".into(),
        width_px: 520.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_transfer_databases(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let profile = app.config.active_profile();
    let entries = &app.discovery.mysql;
    let src_sel = app.db_transfer_src.clone();
    let dst_sel = app.db_transfer_dst.clone();
    let running = app.db_transfer_running;

    let src_rt = entries.iter().find(|r| r.folder_name.eq_ignore_ascii_case(&src_sel));
    let dst_rt = entries.iter().find(|r| r.folder_name.eq_ignore_ascii_case(&dst_sel));
    let src_dd = src_rt.map(|r| services::resolve_mysql_data_dir(profile, r));
    let dst_dd = dst_rt.map(|r| services::versioned_mysql_data_dir(profile, r));
    let same_dir = matches!((&src_dd, &dst_dd), (Some(a), Some(b)) if a == b);
    let same_ver = src_sel.is_empty() || dst_sel.is_empty() || src_sel.eq_ignore_ascii_case(&dst_sel);
    let can_run = !running && !same_ver && !same_dir;

    let build_col = |is_src: bool, selected_name: &str| {
        let mut col = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.muted)
                    .child(if is_src {
                        "FROM (SOURCE — READ-ONLY)"
                    } else {
                        "TO (TARGET — CLEAN DATA)"
                    }),
            );
        for (idx, rt) in entries.iter().enumerate() {
            let fname = rt.folder_name.clone();
            let is_sel = fname.eq_ignore_ascii_case(selected_name);
            let dd_label = if is_src {
                services::resolve_mysql_data_dir(profile, rt)
            } else {
                services::versioned_mysql_data_dir(profile, rt)
            };
            let dd_name = dd_label
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("data")
                .to_string();
            let eng = rt.engine.as_deref().unwrap_or("mysql").to_uppercase();
            col = col.child(
                div()
                    .id(SharedString::from(format!(
                        "xfer-{}-{idx}",
                        if is_src { "src" } else { "dst" }
                    )))
                    .p(px(10.))
                    .rounded(px(9.))
                    .cursor_pointer()
                    .bg(if is_sel { p.accent_soft } else { p.elevated })
                    .border_1()
                    .border_color(if is_sel { p.accent } else { p.border })
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .hover(move |s| {
                        if is_sel {
                            s.bg(p.accent_soft_hover)
                        } else {
                            s.bg(p.hover)
                        }
                    })
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        if this.db_transfer_running {
                            return;
                        }
                        if is_src {
                            this.db_transfer_src = fname.clone();
                        } else {
                            this.db_transfer_dst = fname.clone();
                        }
                        this.db_transfer_report = None;
                        cx.notify();
                    }))
                    .child(brand_icon("mysql", rt.engine.as_deref(), 24., p))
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
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child(SharedString::from(format!("v{}", rt.version))),
                                    )
                                    .child(pill(
                                        SharedString::from(eng),
                                        p.card,
                                        p.text_secondary,
                                        p.border,
                                    ))
                                    .when(rt.is_active, |el| {
                                        el.child(pill("Active", p.success_soft, p.success, p.success))
                                    }),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(10.5))
                                    .text_color(p.muted)
                                    .child(SharedString::from(format!("data\\{dd_name}"))),
                            ),
                    ),
            );
        }
        col
    };

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(13.))
        .child(
            div()
                .p(px(10.5))
                .rounded(px(9.))
                .bg(p.success_soft)
                .border_1()
                .border_color(p.success)
                .flex()
                .items_start()
                .gap(px(8.))
                .child(div().flex_shrink_0().pt(px(1.)).child(icon("shield-check", 15., p.success)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(11.5))
                        .text_color(p.text)
                        .child("Creates a read-only SQL dump from Source, initializes an isolated data/ folder for Target, imports all databases, and activates Target. Source data stays 100% untouched and .sql backups are kept in backup\\db-transfer\\."),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(build_col(true, &src_sel))
                .child(
                    div()
                        .pt(px(28.))
                        .flex_shrink_0()
                        .child(icon("arrow-left-right", 16., p.accent)),
                )
                .child(build_col(false, &dst_sel)),
        );

    if same_dir && !same_ver {
        body = body.child(
            div()
                .p(px(10.))
                .rounded(px(9.))
                .bg(p.accent_soft)
                .border_1()
                .border_color(p.accent)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().flex_shrink_0().child(icon("info", 14., p.accent)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(11.5))
                        .text_color(p.text)
                        .child("Both versions are on the same major.minor branch and already share the same data folder. Use 'Set Active' directly — no transfer needed."),
                ),
        );
    }

    if let Some(ref prog) = app.db_transfer_progress {
        if running {
            body = body.child(
                div()
                    .p(px(11.))
                    .rounded(px(9.))
                    .bg(p.elevated)
                    .border_1()
                    .border_color(p.border_strong)
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(spinner_canvas(app.anim_phase, 14., p.accent))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(SharedString::from(format!(
                                        "{} ({}%)",
                                        prog.message, prog.percent
                                    ))),
                            ),
                    )
                    .child(progress_bar(prog.percent, p.accent, p)),
            );
        }
    }

    if let Some(ref rep_res) = app.db_transfer_report {
        match rep_res {
            Ok(rep) => {
                let bdir = rep.backup_dir.clone();
                body = body.child(
                    div()
                        .p(px(12.))
                        .rounded(px(9.))
                        .bg(p.success_soft)
                        .border_1()
                        .border_color(p.success)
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
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.success)
                                        .child(SharedString::from(format!(
                                            "Transfer Complete — {}/{} DB(s) Imported",
                                            rep.imported_count, rep.total_count
                                        ))),
                                )
                                .child(
                                    btn_small_icon("xfer-open-bkp", "folder-open", "Backup Folder", p)
                                        .on_click(cx.listener(move |_this, _ev, _w, _cx| {
                                            let _ = open_in_explorer(&bdir);
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.2))
                                .text_color(p.text_secondary)
                                .child(SharedString::from(format!(
                                    "Target {} is now active using {}.",
                                    rep.dst_folder, rep.dst_datadir
                                ))),
                        )
                        .when(!rep.failed.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.warning)
                                    .child(SharedString::from(format!(
                                        "Skipped/Failed: {}",
                                        rep.failed.join(", ")
                                    ))),
                            )
                        }),
                );
            }
            Err(e) => {
                body = body.child(
                    div()
                        .p(px(11.))
                        .rounded(px(9.))
                        .bg(p.danger_soft)
                        .border_1()
                        .border_color(p.danger)
                        .text_size(px(11.5))
                        .text_color(p.danger)
                        .child(SharedString::from(e.clone())),
                );
            }
        }
    }

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            btn_surface("xfer-close", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                if !this.db_transfer_running {
                    this.active_modal = None;
                    cx.notify();
                }
            })),
        )
        .child(if running {
            btn_loading("xfer-go", "Transferring…", app.anim_phase, true, p).into_any_element()
        } else {
            let btn = btn_primary_icon(
                "xfer-go",
                "arrow-left-right",
                "Dump, Transfer & Activate",
                p,
            );
            if can_run {
                btn.on_click(cx.listener(|this, _ev, _w, cx| {
                    this.start_db_transfer_async(cx);
                }))
                .into_any_element()
            } else {
                btn.opacity(0.45).into_any_element()
            }
        });

    ModalSpec {
        icon_name: "arrow-left-right",
        title: "Transfer Databases Between Versions".into(),
        width_px: 650.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_rename_profile(app: &NeoApp, id: &str, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let pid = id.to_string();
    let cur_root = app
        .config
        .profiles
        .iter()
        .find(|pr| pr.id == id)
        .map(|pr| pr.root_dir.clone())
        .unwrap_or_default();

    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(p.muted)
                .child("Display Name"),
        )
        .child(app.new_profile_name_input.clone())
        .child(
            div()
                .font_family("JetBrains Mono")
                .text_size(px(11.))
                .text_color(p.muted)
                .child(SharedString::from(cur_root)),
        );

    let footer = div()
        .flex()
        .justify_end()
        .gap(px(8.))
        .child(btn_surface("rp-cancel", "Cancel", p).on_click(cx.listener(
            |this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            },
        )))
        .child(
            btn_primary_icon("rp-save", "save", "Save Name", p).on_click(cx.listener(
                move |this, _ev, _w, cx| {
                    let new_name = this.new_profile_name_input.read(cx).value().trim().to_string();
                    if new_name.is_empty() {
                        this.push_toast(ToastKind::Error, "Profile name cannot be empty.", cx);
                        return;
                    }
                    let mut cfg = this.core.get_config();
                    if let Some(pr) = cfg.profiles.iter_mut().find(|x| x.id == pid) {
                        pr.name = new_name.clone();
                    }
                    match this.core.save_config(cfg) {
                        Ok(updated) => {
                            this.config = updated;
                            this.active_modal = None;
                            this.push_toast(
                                ToastKind::Success,
                                format!("Renamed profile to '{new_name}'."),
                                cx,
                            );
                            cx.notify();
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                },
            )),
        );

    ModalSpec {
        icon_name: "file-text",
        title: "Rename Profile".into(),
        width_px: 440.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}
