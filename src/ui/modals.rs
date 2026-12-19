use crate::core::bugs::{self, CreateBugInput};
use crate::core::{database, hosts, open_url, runtime_installer, sites};
use crate::ui::app::{ActiveModal, NeoApp, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_danger_icon, btn_primary_icon, btn_small_icon, btn_surface, btn_surface_icon,
    icon, pill, progress_bar, qr_canvas,
};
use gpui::{div, prelude::*, px, AnyElement, Context, FontWeight, MouseButton, SharedString};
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
        ActiveModal::NewProfile => render_new_profile(app, cx),
        ActiveModal::NewBug => render_new_bug(app, cx),
    };

    Some(
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .bg(p.backdrop)
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.busy_label.is_none() {
                        this.active_modal = None;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .id("modal-panel")
                    .w(px(spec.width_px))
                    .max_h(px(640.))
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
                                        this.core.cancel_install();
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
        body = body.child(render_catalog_selector(app, cx));
    }

    let mut footer_col = div().flex().flex_col().gap(px(10.));
    if let Some(ref prog) = app.install_progress {
        footer_col = footer_col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.accent)
                        .child(SharedString::from(format!(
                            "{} ({}%)",
                            prog.message, prog.percent
                        ))),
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

fn render_catalog_selector(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(app.catalog.iter().map(|item| {
            let installed = app.is_catalog_item_installed(item);
            let selected = app.selected_catalog_ids.contains(&item.id);
            let id_owned = item.id.clone();

            div()
                .id(SharedString::from(format!("cat-item-{}", item.id)))
                .px(px(12.))
                .py(px(8.5))
                .rounded(px(9.))
                .cursor_pointer()
                .bg(if selected { p.accent_soft } else { p.elevated })
                .border_1()
                .border_color(if selected { p.accent } else { p.border })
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
                        .gap(px(10.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(brand_icon(&item.category, None, 28., p))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child(SharedString::from(item.label.clone())),
                                        )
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
                                        .text_size(px(11.))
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
                            if selected { "Selected" } else { "+ Queue" },
                            if selected { p.accent } else { p.card },
                            if selected { p.accent_text } else { p.muted },
                            p.border,
                        )),
                )
        }))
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
        body = body.child(render_catalog_selector(app, cx));
    } else {
        let cur_cat = app.local_install_category.clone();
        body = body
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
                                if let Some(file) = rfd::FileDialog::new()
                                    .add_filter("ZIP Archive", &["zip"])
                                    .pick_file()
                                {
                                    let custom = this
                                        .local_folder_name_input
                                        .read(cx)
                                        .value()
                                        .trim()
                                        .to_string();
                                    let fname = if custom.is_empty() {
                                        file.file_stem()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("runtime")
                                            .to_string()
                                    } else {
                                        custom
                                    };
                                    let cat = this.local_install_category.clone();
                                    let mut prof = this.core.active_profile();
                                    let zpath = file.to_string_lossy().into_owned();
                                    match runtime_installer::install_runtime_from_zip(
                                        &prof,
                                        &cat,
                                        &zpath,
                                        &fname,
                                        |_| {},
                                    ) {
                                        Ok(msg) => {
                                            let _ = runtime_installer::auto_configure_after_install(
                                                &mut prof, &cat, &fname,
                                            );
                                            {
                                                let mut cfg = this.core.config.lock().unwrap();
                                                *cfg.active_profile_mut() = prof;
                                                let _ = cfg.save();
                                            }
                                            this.active_modal = None;
                                            this.refresh_all(cx);
                                            this.push_toast(ToastKind::Success, msg, cx);
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                }
                            })),
                    )
                    .child(
                        btn_surface_icon("loc-pick-dir", "folder-open", "Pick Extracted Folder…", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    let custom = this
                                        .local_folder_name_input
                                        .read(cx)
                                        .value()
                                        .trim()
                                        .to_string();
                                    let fname = if custom.is_empty() {
                                        dir.file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("runtime")
                                            .to_string()
                                    } else {
                                        custom
                                    };
                                    let cat = this.local_install_category.clone();
                                    let mut prof = this.core.active_profile();
                                    let dpath = dir.to_string_lossy().into_owned();
                                    match runtime_installer::install_runtime_folder(
                                        &prof, &cat, &dpath, &fname,
                                    ) {
                                        Ok(msg) => {
                                            let _ = runtime_installer::auto_configure_after_install(
                                                &mut prof, &cat, &fname,
                                            );
                                            {
                                                let mut cfg = this.core.config.lock().unwrap();
                                                *cfg.active_profile_mut() = prof;
                                                let _ = cfg.save();
                                            }
                                            this.active_modal = None;
                                            this.refresh_all(cx);
                                            this.push_toast(ToastKind::Success, msg, cx);
                                        }
                                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                    }
                                }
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
                .gap(px(5.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.accent)
                        .child(SharedString::from(format!(
                            "{} ({}%)",
                            prog.message, prog.percent
                        ))),
                )
                .child(progress_bar(prog.percent, p.accent, p)),
        );
    }

    let footer_row = if is_cat {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(if is_busy {
                btn_danger_icon("ar-cancel", "x", "Cancel Download", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.core.cancel_install();
                        this.push_toast(ToastKind::Info, "Cancelling active download…", cx);
                    },
                ))
            } else {
                btn_surface("ar-cancel", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_modal = None;
                    cx.notify();
                }))
            })
            .child(
                btn_primary_icon(
                    "ar-install-sel",
                    "download",
                    SharedString::from(format!(
                        "Install Selected ({})",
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
        title: "Add Runtime or Module".into(),
        width_px: 700.0,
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
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(btn_surface("tun-close", "Close", p).on_click(cx.listener(|this, _ev, _w, cx| {
                this.active_modal = None;
                cx.notify();
            })))
            .child(
                btn_primary_icon("tun-start-btn", "radio", "Start Public Quick Tunnel", p)
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.start_tunnel_async(sn.clone(), dom.clone(), cx);
                    })),
            )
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
                .child(r"C:\Windows\System32\drivers\etc\hosts — prompts for UAC elevation automatically if needed."),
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
                .child(
                    btn_surface_icon("hosts-sync-btn", "refresh-cw", "Auto-Sync Sites", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.sync_sites_ssl_hosts_async(cx);
                            this.load_hosts_async();
                        })),
                )
                .child(
                    btn_primary_icon("hosts-save-btn", "save", "Save Hosts File", p).on_click(
                        cx.listener(|this, _ev, _w, cx| {
                            let content = this.hosts_editor_input.read(cx).value().to_string();
                            match hosts::save_raw_hosts_content(
                                &hosts::default_hosts_path(),
                                &content,
                            ) {
                                Ok(m) => {
                                    this.push_toast(ToastKind::Success, m, cx);
                                    this.load_hosts_async();
                                }
                                Err(e) => this.push_toast(ToastKind::Error, e, cx),
                            }
                        }),
                    ),
                ),
        );

    ModalSpec {
        icon_name: "file-text",
        title: "Windows Hosts File Editor".into(),
        width_px: 740.0,
        body: body.into_any_element(),
        footer: Some(footer.into_any_element()),
    }
}

fn render_vhost_modal(app: &NeoApp, cx: &mut Context<NeoApp>) -> ModalSpec {
    let p = app.palette();
    let sel_path = app.vhost_selected_path.clone();

    let body = div()
        .flex()
        .gap(px(12.))
        .child(
            div()
                .w(px(210.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(app.apache_files.iter().map(|f| {
                    let active = sel_path.as_deref() == Some(f.path.as_str());
                    let fpath = f.path.clone();
                    div()
                        .id(SharedString::from(format!("vh-f-{}", f.name)))
                        .px(px(9.))
                        .py(px(6.5))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .bg(if active { p.accent_soft } else { p.elevated })
                        .border_1()
                        .border_color(if active { p.accent } else { p.border })
                        .font_family("JetBrains Mono")
                        .text_size(px(11.5))
                        .text_color(if active { p.accent } else { p.text })
                        .overflow_hidden()
                        .whitespace_nowrap()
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
                                this.vhost_editor_input
                                    .update(cx, |i, cx| i.set_value(text, cx));
                                cx.notify();
                            }
                        }))
                        .child(SharedString::from(f.name.clone()))
                })),
        )
        .child(div().flex_1().min_w(px(0.)).child(app.vhost_editor_input.clone()));

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            btn_surface_icon("vh-reset", "rotate-ccw", "Reset [auto] VHosts", p).on_click(
                cx.listener(|this, _ev, _w, cx| {
                    let prof = this.core.active_profile();
                    match sites::reset_all_auto_vhosts(&prof) {
                        Ok(n) => {
                            this.push_toast(
                                ToastKind::Success,
                                format!("Reset {n} auto virtual host(s)."),
                                cx,
                            );
                            this.load_apache_files_async(None);
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                }),
            ),
        )
        .child(
            btn_primary_icon("vh-save", "save", "Save & Validate (httpd -t)", p).on_click(
                cx.listener(|this, _ev, _w, cx| {
                    let Some(path) = this.vhost_selected_path.clone() else {
                        return;
                    };
                    let content = this.vhost_editor_input.read(cx).value().to_string();
                    let prof = this.core.active_profile();
                    match sites::save_apache_config_file(&prof, &path, &content) {
                        Ok(m) => {
                            this.push_toast(ToastKind::Success, m, cx);
                            this.reload_web_async(cx);
                        }
                        Err(e) => this.push_toast(ToastKind::Error, e, cx),
                    }
                }),
            ),
        );

    ModalSpec {
        icon_name: "file-code",
        title: "Apache Virtual Hosts & httpd.conf".into(),
        width_px: 840.0,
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
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(SharedString::from(format!("v{} — {}", rel.version, rel.name))),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_secondary)
                            .child(SharedString::from(rel.notes.clone())),
                    )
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
            .child(
                btn_surface_icon("upd-recheck", "refresh-cw", "Recheck GitHub", p).on_click(
                    cx.listener(|this, _ev, _w, cx| {
                        this.check_updates_async(true);
                        cx.notify();
                    }),
                ),
            )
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
                .child(
                    btn_danger_icon("cd-site-yes", "trash-2", "Delete Permanently", p).on_click(
                        cx.listener(move |this, _ev, _w, cx| {
                            let prof = this.core.active_profile();
                            match sites::delete_site(&prof, &sn) {
                                Ok(m) => {
                                    this.active_modal = None;
                                    this.refresh_all(cx);
                                    this.push_toast(ToastKind::Info, m, cx);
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
                .child(
                    btn_danger_icon("cd-db-yes", "trash-2", "Drop Database", p).on_click(
                        cx.listener(move |this, _ev, _w, cx| {
                            let prof = this.core.active_profile();
                            match database::drop_database(&prof, &dn) {
                                Ok(m) => {
                                    this.active_modal = None;
                                    this.load_databases_async();
                                    this.push_toast(ToastKind::Info, m, cx);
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
                        if let Some(d) = rfd::FileDialog::new().pick_folder() {
                            let s = d.to_string_lossy().into_owned();
                            this.new_profile_root_input
                                .update(cx, |i, cx| i.set_value(s, cx));
                        }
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
