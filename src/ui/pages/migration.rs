use crate::ui::app::{NeoApp, PickTarget};
use crate::ui::widgets::{
    animated_progress_bar, btn_loading, btn_primary_icon, btn_surface_icon, card, icon, pill,
    spinner_canvas,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let mut root = div().flex().flex_col().gap(px(16.));

    // Header
    root = root.child(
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
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child("Migration Wizard"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Import or link directly from Laragon, WAMP, or XAMPP — source folders are strictly read-only."),
                    ),
            )
            .child(
                btn_surface_icon("mig-browse", "folder-open", "Browse Custom Folder…", p).on_click(
                    cx.listener(|this, _ev, _w, cx| {
                        this.pick_path_async(PickTarget::MigrationSource, false, cx);
                    }),
                ),
            ),
    );

    // Detected Sources
    let mut src_row = div().flex().flex_wrap().gap(px(10.));
    if app.migration_sources.is_empty() {
        src_row = src_row.child(
            card(p)
                .p(px(16.))
                .w_full()
                .text_size(px(12.5))
                .text_color(p.muted)
                .child("No Laragon, WAMP, or XAMPP installation auto-detected. Click Browse Custom Folder above."),
        );
    } else {
        for src in &app.migration_sources {
            let path = src.path.clone();
            let active = app.migration_selected_path == path;
            src_row = src_row.child(
                card(p)
                    .id(SharedString::from(format!("mig-src-{}", src.path)))
                    .px(px(15.))
                    .py(px(12.))
                    .min_w(px(240.))
                    .cursor_pointer()
                    .border_color(if active { p.accent } else { p.border })
                    .bg(if active { p.accent_soft } else { p.card })
                    .hover(move |s| {
                        if active {
                            s.bg(p.accent_soft_hover)
                        } else {
                            s.bg(p.hover)
                        }
                    })
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.migration_selected_path = path.clone();
                        this.busy_actions.insert("inspect_mig".into());
                        this.inspect_migration_async(path.clone());
                        cx.notify();
                    }))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(icon("server", 14.5, p.accent))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(SharedString::from(src.label.clone())),
                            ),
                    )
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .child(SharedString::from(src.path.clone())),
                    ),
            );
        }
    }
    root = root.child(src_row);

    // Inventory Preview
    let is_inspecting = app.busy_actions.contains("inspect_mig");
    if let Some(ref inv) = app.migration_inventory {
        let sites_mb = inv.sites_bytes as f64 / 1_048_576.0;
        let db_mb = inv.db_bytes as f64 / 1_048_576.0;

        root = root.child(
            card(p)
                .p(px(16.))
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
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .when(is_inspecting, |el| {
                                    el.child(spinner_canvas(app.anim_phase, 13.5, p.accent))
                                })
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(format!(
                                            "Detected Inventory ({} — {})",
                                            inv.kind.to_uppercase(),
                                            inv.source_path
                                        ))),
                                ),
                        )
                        .when(inv.db_engine_running, |el| {
                            if app.migration_db_mode != "raw_copy" {
                                el.child(pill(
                                    "Live SQL Dump Ready (no downtime)",
                                    p.success_soft,
                                    p.success,
                                    p.success,
                                ))
                            } else {
                                el.child(pill(
                                    "Raw copy will stop source DB first",
                                    p.warning_soft,
                                    p.warning,
                                    p.warning,
                                ))
                            }
                        }),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .p(px(11.))
                                .rounded(px(9.))
                                .bg(p.elevated)
                                .child(div().text_size(px(11.)).text_color(p.muted).child("Sites"))
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(format!(
                                            "{} ({sites_mb:.1} MB)",
                                            inv.sites.len()
                                        ))),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(px(11.))
                                .rounded(px(9.))
                                .bg(p.elevated)
                                .child(div().text_size(px(11.)).text_color(p.muted).child("Databases"))
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(format!(
                                            "{} ({db_mb:.1} MB)",
                                            inv.databases_found.len()
                                        ))),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(px(11.))
                                .rounded(px(9.))
                                .bg(p.elevated)
                                .child(div().text_size(px(11.)).text_color(p.muted).child("PHP Versions"))
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(inv.php_versions.len().to_string())),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(px(11.))
                                .rounded(px(9.))
                                .bg(p.elevated)
                                .child(div().text_size(px(11.)).text_color(p.muted).child("DB Engines"))
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(inv.mysql_versions.len().to_string())),
                                ),
                        ),
                ),
        );
    } else if is_inspecting {
        root = root.child(
            card(p)
                .p(px(15.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(spinner_canvas(app.anim_phase, 15., p.accent))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_secondary)
                        .child("Scanning source installation (sites, databases, PHP & DB engines)…"),
                ),
        );
    }

    // Mode Selection + Execute Card
    let is_link = app.migration_mode == "link";
    let is_migrating = app.busy_actions.contains("migrate") || app.migration_progress.is_some();
    let mut cfg_card = card(p)
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .gap(px(10.))
                .child(
                    div()
                        .id("mig-mode-link")
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .p(px(13.))
                        .rounded(px(10.))
                        .cursor_pointer()
                        .bg(if is_link { p.accent_soft } else { p.elevated })
                        .border_1()
                        .border_color(if is_link { p.accent } else { p.border })
                        .hover(move |s| {
                            if is_link {
                                s.bg(p.accent_soft_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.migration_mode = "link".into();
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(icon("zap", 15., p.accent))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child("Zero-Copy Link (Instant)"),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(p.muted)
                                .mt(px(4.))
                                .child("Reads sites, runtimes & data directly from Laragon without duplicating a single byte."),
                        ),
                )
                .child(
                    div()
                        .id("mig-mode-copy")
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .p(px(13.))
                        .rounded(px(10.))
                        .cursor_pointer()
                        .bg(if !is_link { p.accent_soft } else { p.elevated })
                        .border_1()
                        .border_color(if !is_link { p.accent } else { p.border })
                        .hover(move |s| {
                            if !is_link {
                                s.bg(p.accent_soft_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.migration_mode = "copy".into();
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(icon("package", 15., p.accent))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text)
                                        .child("Safe Full Copy (Standalone)"),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(p.muted)
                                .mt(px(4.))
                                .child("Copies runtimes, projects & databases into C:\\NeoLocalServer while keeping source untouched."),
                        ),
                ),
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
                        .child(div().text_size(px(11.5)).text_color(p.muted).child("New Profile Name"))
                        .child(app.mig_name_input.clone()),
                )
                .when(!is_link, |el| {
                    el.child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(p.muted)
                                    .child("Destination Root"),
                            )
                            .child(app.mig_dest_input.clone()),
                    )
                }),
        );

    if !is_link {
        let checks = [
            ("runtimes", "Runtimes (PHP, Apache, MariaDB…)", app.migration_include_runtimes),
            ("sites", "Projects (www/)", app.migration_include_sites),
            ("databases", "Databases (data/)", app.migration_include_databases),
            ("vhosts", "Virtual Hosts", app.migration_include_vhosts),
        ];
        cfg_card = cfg_card.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(checks.into_iter().map(|(k, lbl, on)| {
                    let key = k.to_string();
                    div()
                        .id(SharedString::from(format!("mig-chk-{k}")))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .bg(if on { p.success_soft } else { p.elevated })
                        .border_1()
                        .border_color(if on { p.success } else { p.border })
                        .text_size(px(12.))
                        .text_color(if on { p.success } else { p.text })
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            match key.as_str() {
                                "runtimes" => this.migration_include_runtimes = !this.migration_include_runtimes,
                                "sites" => this.migration_include_sites = !this.migration_include_sites,
                                "databases" => this.migration_include_databases = !this.migration_include_databases,
                                "vhosts" => this.migration_include_vhosts = !this.migration_include_vhosts,
                                _ => {}
                            }
                            cx.notify();
                        }))
                        .when(on, |el| el.child(icon("check", 13., p.success)))
                        .child(lbl)
                })),
        );

        if app.migration_include_databases {
            let is_sql = app.migration_db_mode != "raw_copy";
            cfg_card = cfg_card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child("Database Transfer Method"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id("mig-dbmode-sql")
                                    .flex_1()
                                    .px(px(12.))
                                    .py(px(9.))
                                    .rounded(px(9.))
                                    .cursor_pointer()
                                    .bg(if is_sql { p.success_soft } else { p.elevated })
                                    .border_1()
                                    .border_color(if is_sql { p.success } else { p.border })
                                    .hover(move |s| {
                                        if is_sql {
                                            s.bg(p.success_soft)
                                        } else {
                                            s.bg(p.hover)
                                        }
                                    })
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.migration_db_mode = "sql_dump".into();
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(icon(
                                                "database",
                                                13.5,
                                                if is_sql { p.success } else { p.muted },
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if is_sql { p.success } else { p.text })
                                                    .child("SQL Dump & Import (Recommended)"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(p.muted)
                                            .mt(px(2.))
                                            .child("Clean mysqldump per database — zero locked files, cross-version safe, keeps .sql backups."),
                                    ),
                            )
                            .child(
                                div()
                                    .id("mig-dbmode-raw")
                                    .flex_1()
                                    .px(px(12.))
                                    .py(px(9.))
                                    .rounded(px(9.))
                                    .cursor_pointer()
                                    .bg(if !is_sql { p.warning_soft } else { p.elevated })
                                    .border_1()
                                    .border_color(if !is_sql { p.warning } else { p.border })
                                    .hover(move |s| {
                                        if !is_sql {
                                            s.bg(p.warning_soft)
                                        } else {
                                            s.bg(p.hover)
                                        }
                                    })
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.migration_db_mode = "raw_copy".into();
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(icon(
                                                "hard-drive",
                                                13.5,
                                                if !is_sql { p.warning } else { p.muted },
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if !is_sql { p.warning } else { p.text })
                                                    .child("Raw data/ Copy"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(p.muted)
                                            .mt(px(2.))
                                            .child("Auto-stops source DB and copies raw InnoDB/MyISAM files (faster for huge DBs, same version only)."),
                                    ),
                            ),
                    ),
            );
        }
    }

    if let Some(ref prog) = app.migration_progress {
        let copied_mb = prog.bytes_copied as f64 / 1_048_576.0;
        let stage_label = if prog.step.is_empty() {
            "WORKING".to_string()
        } else {
            prog.step.replace('_', " ").to_uppercase()
        };
        let stats_line = if prog.files_copied > 0 || prog.bytes_copied > 0 {
            format!("{} files • {:.1} MB", prog.files_copied, copied_mb)
        } else {
            String::new()
        };
        cfg_card = cfg_card.child(
            div()
                .p(px(14.))
                .rounded(px(10.))
                .bg(p.accent_soft)
                .border_1()
                .border_color(p.accent)
                .flex()
                .flex_col()
                .gap(px(9.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .min_w(px(0.))
                                .child(spinner_canvas(app.anim_phase, 14.5, p.accent))
                                .child(pill(
                                    SharedString::from(stage_label),
                                    p.card,
                                    p.accent,
                                    p.accent,
                                ))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(SharedString::from(prog.message.clone())),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .flex_shrink_0()
                                .when(!stats_line.is_empty(), |el| {
                                    el.child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.))
                                            .text_color(p.text_secondary)
                                            .child(SharedString::from(stats_line)),
                                    )
                                })
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.accent)
                                        .child(SharedString::from(format!("{}%", prog.percent))),
                                ),
                        ),
                )
                .child(animated_progress_bar(prog.percent, app.anim_phase, p.accent, p))
                .when(!prog.current_item.is_empty(), |el| {
                    el.child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(10.5))
                            .text_color(p.muted)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(SharedString::from(prog.current_item.clone())),
                    )
                }),
        );
    }

    cfg_card = cfg_card.child(
        div().flex().justify_end().child(if is_migrating {
            btn_loading(
                "mig-exec-btn",
                if is_link { "Linking…" } else { "Migrating…" },
                app.anim_phase,
                true,
                p,
            )
            .into_any_element()
        } else {
            btn_primary_icon(
                "mig-exec-btn",
                if is_link { "zap" } else { "play" },
                if is_link {
                    "Link Workspace Now"
                } else {
                    "Start Safe Full Copy"
                },
                p,
            )
            .on_click(cx.listener(|this, _ev, _w, cx| {
                this.run_migration_async(cx);
            }))
            .into_any_element()
        }),
    );
    root = root.child(cfg_card);

    if let Some(ref sum) = app.migration_summary {
        let mb = sum.bytes_copied as f64 / 1_048_576.0;
        root = root.child(
            card(p)
                .p(px(15.))
                .border_color(p.success)
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(icon("circle-check", 15., p.success))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.success)
                                .child(SharedString::from(format!(
                                    "Migration Complete — Active Profile: {}",
                                    sum.profile.name
                                ))),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.text_secondary)
                        .child(SharedString::from(format!(
                            "Mode: {} • {} files copied ({mb:.1} MB) • {} skipped",
                            sum.mode, sum.items_copied, sum.skipped
                        ))),
                )
                .when(sum.databases_migrated > 0, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.success)
                            .child(SharedString::from(format!(
                                "Databases migrated cleanly: {} database(s){}",
                                sum.databases_migrated,
                                sum.dump_dir
                                    .as_ref()
                                    .map(|d| format!(" • Backup saved in {d}"))
                                    .unwrap_or_default()
                            ))),
                    )
                })
                .when_some(sum.warning.clone(), |el, w| {
                    el.child(div().text_size(px(12.)).text_color(p.warning).child(SharedString::from(w)))
                }),
        );
    }

    root
}
