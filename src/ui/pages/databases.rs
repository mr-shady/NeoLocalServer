use crate::core::database;
use crate::ui::app::{ActiveModal, NeoApp, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_danger_icon, btn_loading, btn_primary_icon, btn_small_icon, btn_surface_icon,
    card, icon, icon_btn, pill,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let engine = app
        .db_overview
        .as_ref()
        .map(|o| o.engine.as_str())
        .unwrap_or("mariadb");
    let running = app.db_overview.as_ref().map(|o| o.running).unwrap_or(false);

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
                    .items_center()
                    .gap(px(12.))
                    .child(brand_icon("mysql", Some(engine), 42., p))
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
                                            .text_size(px(19.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text)
                                            .child("Databases"),
                                    )
                                    .child(if running {
                                        pill("Running", p.success_soft, p.success, p.success)
                                    } else {
                                        pill("Offline", p.warning_soft, p.warning, p.warning)
                                    }),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(11.5))
                                    .text_color(p.muted)
                                    .child(SharedString::from(
                                        app.db_overview
                                            .as_ref()
                                            .map(|o| {
                                                format!(
                                                    "{} {}  •  {}",
                                                    o.engine.to_uppercase(),
                                                    o.version,
                                                    o.data_dir
                                                )
                                            })
                                            .unwrap_or_else(|| "Loading database engine…".into()),
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(!running, |el| {
                        el.child(
                            btn_primary_icon("db-start-mysql", "play", "Start Database", p)
                                .on_click(cx.listener(|this, _ev, _w, cx| {
                                    this.toggle_service_async("mysql".into(), cx);
                                })),
                        )
                    })
                    .child({
                        let pma_installed = app.is_phpmyadmin_installed();
                        let pma_enabled = app.config.active_profile().phpmyadmin_enabled;
                        div()
                            .id("db-open-pma")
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
                                    .child(if !pma_installed {
                                        "Install phpMyAdmin"
                                    } else if !pma_enabled {
                                        "Enable phpMyAdmin"
                                    } else {
                                        "Open phpMyAdmin"
                                    }),
                            )
                            .when(!pma_installed, |el| {
                                el.child(pill("Not installed", p.warning_soft, p.warning, p.warning))
                            })
                            .when(pma_installed && !pma_enabled, |el| {
                                el.child(pill("Disabled", p.elevated, p.muted, p.border))
                            })
                            .when(pma_installed && pma_enabled, |el| {
                                el.child(icon("external-link", 12.5, p.muted))
                            })
                    })
                    .child(if app.busy_actions.contains("load_dbs") {
                        btn_loading("db-refresh", "Refreshing…", app.anim_phase, false, p)
                            .into_any_element()
                    } else {
                        btn_surface_icon("db-refresh", "refresh-cw", "Refresh", p)
                            .on_click(cx.listener(|this, _ev, _w, cx| {
                                this.busy_actions.insert("load_dbs".into());
                                this.load_databases_async();
                                cx.notify();
                            }))
                            .into_any_element()
                    }),
            ),
    );

    // Create Database Bar
    root = root.child(
        card(p)
            .p(px(14.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(div().flex_1().child(app.new_db_input.clone()))
            .child(if app.busy_actions.contains("db_create") {
                btn_loading("db-create-btn", "Creating…", app.anim_phase, true, p)
                    .into_any_element()
            } else {
                btn_primary_icon("db-create-btn", "plus", "Create Database", p)
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        let name = this.new_db_input.read(cx).value().trim().to_string();
                        if name.is_empty() {
                            return;
                        }
                        this.new_db_input.update(cx, |i, cx| i.set_value("", cx));
                        this.create_database_async(name, cx);
                    }))
                    .into_any_element()
            }),
    );

    // Database List
    if let Some(ref ov) = app.db_overview {
        let dbs = if ov.running {
            &ov.live_databases
        } else {
            &ov.offline_databases
        };

        let mut list_card = card(p).overflow_hidden().flex().flex_col().child(
            div()
                .px(px(16.))
                .py(px(10.))
                .bg(p.elevated)
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.muted)
                        .child(SharedString::from(format!(
                            "{} ({})",
                            if ov.running {
                                "LIVE DATABASES"
                            } else {
                                "OFFLINE DATA DIRECTORIES"
                            },
                            dbs.len()
                        ))),
                ),
        );

        if dbs.is_empty() {
            list_card = list_card.child(
                div()
                    .p(px(22.))
                    .text_size(px(12.5))
                    .text_color(p.muted)
                    .child(SharedString::from(
                        ov.error
                            .clone()
                            .unwrap_or_else(|| "No user databases found yet.".into()),
                    )),
            );
        } else {
            for db in dbs {
                let db_copy = db.clone();
                let db_copy_btn = db.clone();
                let db_pma = db.clone();
                let db_cli = db.clone();
                let db_bak = db.clone();
                let db_del = db.clone();

                list_card = list_card.child(
                    div()
                        .px(px(16.))
                        .py(px(10.))
                        .border_b_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .hover(move |s| s.bg(p.elevated))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .items_center()
                                .gap(px(9.))
                                .child(icon("database", 14.5, p.accent))
                                .child(
                                    div()
                                        .id(SharedString::from(format!("db-name-{db}")))
                                        .flex_1()
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(p.text)
                                        .cursor_pointer()
                                        .hover(move |s| s.text_color(p.accent))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.copy_text(
                                                db_copy.clone(),
                                                &format!("'{db_copy}'"),
                                                cx,
                                            );
                                        }))
                                        .child(SharedString::from(db.clone())),
                                )
                                .child(
                                    icon_btn(SharedString::from(format!("db-copy-{db}")), "copy", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.copy_text(
                                                db_copy_btn.clone(),
                                                &format!("'{db_copy_btn}'"),
                                                cx,
                                            );
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child({
                                    let pma_ready = app.is_phpmyadmin_ready();
                                    btn_small_icon(
                                        SharedString::from(format!("db-pma-{db}")),
                                        if pma_ready { "external-link" } else { "download" },
                                        if pma_ready { "phpMyAdmin" } else { "phpMyAdmin (Missing)" },
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.open_or_prompt_phpmyadmin(Some(&db_pma), cx);
                                    }))
                                })
                                .child(
                                    btn_small_icon(
                                        SharedString::from(format!("db-sql-{db}")),
                                        "terminal",
                                        "SQL Client",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        let prof = this.core.active_profile();
                                        match database::open_database_in_client(&prof, &db_cli) {
                                            Ok(m) => this.push_toast(ToastKind::Info, m, cx),
                                            Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                        }
                                    })),
                                )
                                .child(if app.busy_actions.contains(&format!("db_bak_{db}")) {
                                    btn_loading(
                                        SharedString::from(format!("db-bak-{db}")),
                                        "Saving…",
                                        app.anim_phase,
                                        false,
                                        p,
                                    )
                                    .py(px(4.5))
                                    .px(px(8.5))
                                    .into_any_element()
                                } else {
                                    btn_small_icon(
                                        SharedString::from(format!("db-bak-{db}")),
                                        "download",
                                        "Snapshot .sql",
                                        p,
                                    )
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.backup_database_async(db_bak.clone(), cx);
                                    }))
                                    .into_any_element()
                                })
                                .child({
                                    let is_sys_db = matches!(
                                        db.to_ascii_lowercase().as_str(),
                                        "information_schema" | "mysql" | "performance_schema" | "sys"
                                    );
                                    if is_sys_db {
                                        div()
                                            .px(px(8.5))
                                            .py(px(4.5))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.5))
                                            .text_size(px(11.))
                                            .text_color(p.muted)
                                            .child(icon("shield-check", 12.5, p.muted))
                                            .child("System DB")
                                            .into_any_element()
                                    } else {
                                        btn_danger_icon(
                                            SharedString::from(format!("db-del-{db}")),
                                            "trash-2",
                                            "Delete",
                                            p,
                                        )
                                        .py(px(4.5))
                                        .px(px(8.5))
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.active_modal =
                                                Some(ActiveModal::ConfirmDeleteDb(db_del.clone()));
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                    }
                                }),
                        ),
                );
            }
        }
        root = root.child(list_card);
    }

    // Saved SQL Snapshots
    let mut bak_card = card(p).overflow_hidden().flex().flex_col().child(
        div()
            .px(px(16.))
            .py(px(10.))
            .bg(p.elevated)
            .border_b_1()
            .border_color(p.border)
            .text_size(px(11.5))
            .font_weight(FontWeight::BOLD)
            .text_color(p.muted)
            .child(SharedString::from(format!(
                "SAVED SQL SNAPSHOTS ({})",
                app.db_backups.len()
            ))),
    );
    if app.db_backups.is_empty() {
        bak_card = bak_card.child(
            div()
                .p(px(18.))
                .text_size(px(12.))
                .text_color(p.muted)
                .child("No SQL snapshots yet. Click Snapshot .sql next to any database to back it up."),
        );
    } else {
        for b in &app.db_backups {
            let db_n = b.db_name.clone();
            let path = b.path.clone();
            let kb = (b.size_bytes as f64 / 1024.0).max(0.1);
            bak_card = bak_card.child(
                div()
                    .px(px(16.))
                    .py(px(9.))
                    .border_b_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(12.))
                                    .text_color(p.text)
                                    .child(SharedString::from(b.file_name.clone())),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.muted)
                                    .child(SharedString::from(format!(
                                        "DB: {}  •  {:.1} KB  •  {}",
                                        b.db_name, kb, b.created_at
                                    ))),
                            ),
                    )
                    .child(if app.busy_actions.contains("db_restore") {
                        btn_loading(
                            SharedString::from(format!("db-res-{}", b.file_name)),
                            "Restoring…",
                            app.anim_phase,
                            false,
                            p,
                        )
                        .py(px(4.5))
                        .px(px(8.5))
                        .into_any_element()
                    } else {
                        btn_small_icon(
                            SharedString::from(format!("db-res-{}", b.file_name)),
                            "rotate-ccw",
                            "Restore",
                            p,
                        )
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.restore_database_async(db_n.clone(), path.clone(), cx);
                        }))
                        .into_any_element()
                    }),
            );
        }
    }

    root.child(bak_card)
}
