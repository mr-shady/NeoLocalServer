use crate::core::bugs::{self, UpdateBugInput};
use crate::ui::app::{ActiveModal, DebugTab, NeoApp, ToastKind};
use crate::ui::widgets::{
    btn_danger_icon, btn_loading, btn_primary_icon, btn_small_icon, btn_surface_icon, card,
    icon_btn_danger, pill,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let mut root = div().flex().flex_col().gap(px(16.));

    let tabs: &[(DebugTab, &str)] = &[
        (DebugTab::Logs, "Error Logs"),
        (DebugTab::Bugs, "Bug Tracker"),
        (DebugTab::Diagnostics, "Health Diagnostics"),
        (DebugTab::Compat, "PHP Compat Scanner"),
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
                    .child("Debug & Bug Management"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(tabs.iter().map(|(tab, label)| {
                        let active = app.debug_tab == *tab;
                        let t_val = *tab;
                        div()
                            .id(SharedString::from(format!("dbg-tab-{label}")))
                            .px(px(11.))
                            .py(px(6.5))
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
                                this.debug_tab = t_val;
                                if t_val == DebugTab::Diagnostics && this.diagnostics.is_empty() {
                                    this.run_diagnostics_async();
                                }
                                cx.notify();
                            }))
                            .child(*label)
                    })),
            ),
    );

    match app.debug_tab {
        DebugTab::Logs => {
            let mut src_bar = div().flex().items_center().flex_wrap().gap(px(7.));
            for src in &app.log_sources {
                let sid = src.id.clone();
                let active = app.selected_log_source == sid;
                src_bar = src_bar.child(
                    div()
                        .id(SharedString::from(format!("log-src-{sid}")))
                        .px(px(10.))
                        .py(px(5.5))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .bg(if active { p.accent_soft } else { p.card })
                        .border_1()
                        .border_color(if active { p.accent } else { p.border })
                        .text_size(px(12.))
                        .text_color(if active { p.accent } else { p.text })
                        .hover(move |s| {
                            if active {
                                s.bg(p.accent_soft_hover)
                            } else {
                                s.bg(p.hover)
                            }
                        })
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.selected_log_source = sid.clone();
                            this.reload_logs_async(cx);
                        }))
                        .child(SharedString::from(if src.exists {
                            src.label.clone()
                        } else {
                            format!("{} (empty)", src.label)
                        })),
                );
            }

            let cur_src = app.selected_log_source.clone();
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(src_bar)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(if app.busy_actions.contains("logs_load") {
                                btn_loading("log-reload", "Loading…", app.anim_phase, false, p)
                                    .into_any_element()
                            } else {
                                btn_surface_icon("log-reload", "refresh-cw", "Reload", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.reload_logs_async(cx);
                                    }))
                                    .into_any_element()
                            })
                            .child(
                                btn_danger_icon("log-clear", "trash-2", "Clear Log", p).on_click(
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.clear_log_async(cur_src.clone(), cx);
                                    }),
                                ),
                            ),
                    ),
            );

            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(["all", "fatal", "error", "warning", "notice", "info"].iter().map(|lv| {
                        let active = app.log_level_filter == *lv;
                        let l_owned = (*lv).to_string();
                        div()
                            .id(SharedString::from(format!("log-lv-{lv}")))
                            .px(px(9.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .bg(if active { p.accent } else { p.elevated })
                            .text_color(if active { p.accent_text } else { p.text_secondary })
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.log_level_filter = l_owned.clone();
                                cx.notify();
                            }))
                            .child(SharedString::from(lv.to_uppercase()))
                    })),
            );

            // `debug::parse_log_text` already returns entries newest-first — do NOT reverse again!
            let entries: Vec<_> = app
                .log_entries
                .iter()
                .filter(|e| app.log_level_filter == "all" || e.level == app.log_level_filter)
                .take(80)
                .collect();

            if entries.is_empty() {
                root = root.child(
                    card(p)
                        .p(px(24.))
                        .text_size(px(12.5))
                        .text_color(p.muted)
                        .child("No log entries matching the selected source and level."),
                );
            } else {
                let mut list = div().flex().flex_col().gap(px(8.));
                for entry in entries {
                    let (bg, fg) = match entry.level.as_str() {
                        "fatal" | "error" => (p.danger_soft, p.danger),
                        "warning" => (p.warning_soft, p.warning),
                        _ => (p.accent_soft, p.accent),
                    };
                    let e_clone = entry.clone();
                    list = list.child(
                        card(p)
                            .p(px(12.))
                            .flex()
                            .flex_col()
                            .gap(px(6.))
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
                                                SharedString::from(entry.level.to_uppercase()),
                                                bg,
                                                fg,
                                                fg,
                                            ))
                                            .when_some(entry.timestamp.clone(), |el, ts| {
                                                el.child(
                                                    div()
                                                        .font_family("JetBrains Mono")
                                                        .text_size(px(11.))
                                                        .text_color(p.muted)
                                                        .child(SharedString::from(ts)),
                                                )
                                            }),
                                    )
                                    .child(
                                        btn_small_icon(
                                            SharedString::from(format!("log-bug-{}", entry.id)),
                                            "bug",
                                            "Create Bug",
                                            p,
                                        )
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            this.create_bug_from_log(&e_clone, cx);
                                        })),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(12.))
                                    .text_color(p.text)
                                    .child(SharedString::from(entry.message.clone())),
                            )
                            .when_some(entry.file.clone(), |el, f| {
                                let loc = match entry.line {
                                    Some(ln) => format!("{f}:{ln}"),
                                    None => f,
                                };
                                el.child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(11.))
                                        .text_color(p.muted)
                                        .child(SharedString::from(loc)),
                                )
                            })
                            .when(!entry.stack_trace.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p(px(8.))
                                        .rounded(px(7.))
                                        .bg(p.input_bg)
                                        .font_family("JetBrains Mono")
                                        .text_size(px(11.))
                                        .text_color(p.text_secondary)
                                        .child(SharedString::from(entry.stack_trace.join("\n"))),
                                )
                            }),
                    );
                }
                root = root.child(list);
            }
        }
        DebugTab::Bugs => {
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .children(["all", "open", "in_progress", "resolved", "closed"].iter().map(|st| {
                                let active = app.bug_status_filter == *st;
                                let s_owned = (*st).to_string();
                                div()
                                    .id(SharedString::from(format!("bug-flt-{st}")))
                                    .px(px(9.))
                                    .py(px(5.))
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .bg(if active { p.accent } else { p.elevated })
                                    .text_color(if active { p.accent_text } else { p.text_secondary })
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.bug_status_filter = s_owned.clone();
                                        cx.notify();
                                    }))
                                    .child(SharedString::from(st.replace('_', " ").to_uppercase()))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                btn_surface_icon("bug-export-md", "copy", "Copy Markdown Report", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        let md = bugs::export_bugs_markdown(&this.bugs);
                                        this.copy_text(md, "Bugs Markdown report", cx);
                                    })),
                            )
                            .child(
                                btn_primary_icon("bug-new-btn", "plus", "New Bug Ticket", p)
                                    .on_click(cx.listener(|this, _ev, _w, cx| {
                                        this.active_modal = Some(ActiveModal::NewBug);
                                        cx.notify();
                                    })),
                            ),
                    ),
            );

            let filtered_bugs: Vec<_> = app
                .bugs
                .iter()
                .filter(|b| app.bug_status_filter == "all" || b.status == app.bug_status_filter)
                .collect();

            if filtered_bugs.is_empty() {
                root = root.child(
                    card(p)
                        .p(px(26.))
                        .text_size(px(12.5))
                        .text_color(p.muted)
                        .child("No bug tickets yet. Create one manually or click Create Bug on any Error Log entry."),
                );
            } else {
                let mut list = div().flex().flex_col().gap(px(9.));
                for b in filtered_bugs {
                    let bid_next = b.id.clone();
                    let bid_del = b.id.clone();
                    let next_status = match b.status.as_str() {
                        "open" => "in_progress",
                        "in_progress" => "resolved",
                        "resolved" => "closed",
                        _ => "open",
                    };
                    let (sev_bg, sev_fg) = match b.severity.as_str() {
                        "critical" | "high" => (p.danger_soft, p.danger),
                        "medium" => (p.warning_soft, p.warning),
                        _ => (p.accent_soft, p.accent),
                    };

                    list = list.child(
                        card(p)
                            .p(px(14.))
                            .flex()
                            .flex_col()
                            .gap(px(7.))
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
                                            .flex_wrap()
                                            .gap(px(8.))
                                            .flex_1()
                                            .min_w(px(0.))
                                            .child(pill(
                                                SharedString::from(b.severity.to_uppercase()),
                                                sev_bg,
                                                sev_fg,
                                                sev_fg,
                                            ))
                                            .child(pill(
                                                SharedString::from(b.status.replace('_', " ").to_uppercase()),
                                                p.elevated,
                                                p.text_secondary,
                                                p.border,
                                            ))
                                            .child(pill(
                                                SharedString::from(b.site_name.clone()),
                                                p.accent_soft,
                                                p.accent,
                                                p.accent,
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(13.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.text)
                                                    .child(SharedString::from(b.title.clone())),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .flex_shrink_0()
                                            .child(
                                                btn_small_icon(
                                                    SharedString::from(format!("bug-adv-{}", b.id)),
                                                    "check",
                                                    SharedString::from(next_status.replace('_', " ")),
                                                    p,
                                                )
                                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                    let _ = bugs::update_bug_in(
                                                        &bugs::bugs_file_path(),
                                                        UpdateBugInput {
                                                            id: bid_next.clone(),
                                                            title: None,
                                                            description: None,
                                                            severity: None,
                                                            status: Some(next_status.into()),
                                                            tags: None,
                                                            site_name: None,
                                                        },
                                                    );
                                                    this.bugs = bugs::load_bugs_from(&bugs::bugs_file_path());
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                icon_btn_danger(
                                                    SharedString::from(format!("bug-del-{}", b.id)),
                                                    "trash-2",
                                                    p,
                                                )
                                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                    let _ = bugs::delete_bug_in(
                                                        &bugs::bugs_file_path(),
                                                        &bid_del,
                                                    );
                                                    this.bugs = bugs::load_bugs_from(&bugs::bugs_file_path());
                                                    cx.notify();
                                                })),
                                            ),
                                    ),
                            )
                            .when(!b.description.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.text_secondary)
                                        .child(SharedString::from(b.description.clone())),
                                )
                            }),
                    );
                }
                root = root.child(list);
            }
        }
        DebugTab::Diagnostics => {
            root = root.child(
                div().flex().justify_end().child(if app.busy_actions.contains("diag_run") {
                    btn_loading("diag-run", "Checking…", app.anim_phase, true, p)
                        .into_any_element()
                } else {
                    btn_primary_icon("diag-run", "refresh-cw", "Run Health Diagnostics", p)
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.busy_label = Some("Running diagnostics…".into());
                            this.run_diagnostics_async();
                            cx.notify();
                        }))
                        .into_any_element()
                }),
            );
            let mut list = div().flex().flex_col().gap(px(9.));
            for d in &app.diagnostics {
                let (bg, fg, lbl) = match d.status.as_str() {
                    "ok" => (p.success_soft, p.success, "OK"),
                    "warning" => (p.warning_soft, p.warning, "WARN"),
                    _ => (p.danger_soft, p.danger, "ERROR"),
                };
                list = list.child(
                    card(p)
                        .px(px(15.))
                        .py(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(SharedString::from(d.label.clone())),
                                )
                                .child(
                                    div()
                                        .font_family("JetBrains Mono")
                                        .text_size(px(11.5))
                                        .text_color(p.muted)
                                        .child(SharedString::from(d.detail.clone())),
                                ),
                        )
                        .child(pill(lbl, bg, fg, fg)),
                );
            }
            root = root.child(list);
        }
        DebugTab::Compat => {
            let sel_site = app.compat_site.clone();
            let sel_php = app.compat_php.clone();

            root = root.child(
                card(p)
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Select Project & Target PHP Version (runs php -l syntax audit)"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(app.sites.iter().take(20).map(|s| {
                                let name = s.name.clone();
                                let active = sel_site == name;
                                div()
                                    .id(SharedString::from(format!("cmp-site-{name}")))
                                    .px(px(9.))
                                    .py(px(5.))
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .bg(if active { p.accent } else { p.elevated })
                                    .text_color(if active { p.accent_text } else { p.text })
                                    .text_size(px(12.))
                                    .hover(move |s| if active { s.bg(p.accent_hover) } else { s.bg(p.hover) })
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.compat_site = name.clone();
                                        cx.notify();
                                    }))
                                    .child(SharedString::from(s.name.clone()))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(6.))
                                    .children(app.discovery.php.iter().map(|r| {
                                        let fnm = r.folder_name.clone();
                                        let active = sel_php == fnm;
                                        div()
                                            .id(SharedString::from(format!("cmp-php-{fnm}")))
                                            .px(px(9.))
                                            .py(px(5.))
                                            .rounded(px(7.))
                                            .cursor_pointer()
                                            .bg(if active { p.accent_soft } else { p.elevated })
                                            .border_1()
                                            .border_color(if active { p.accent } else { p.border })
                                            .text_color(if active { p.accent } else { p.text })
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.5))
                                            .hover(move |s| {
                                                if active {
                                                    s.bg(p.accent_soft_hover)
                                                } else {
                                                    s.bg(p.hover)
                                                }
                                            })
                                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                                this.compat_php = fnm.clone();
                                                cx.notify();
                                            }))
                                            .child(SharedString::from(format!("PHP {}", r.version)))
                                    })),
                            )
                            .child({
                                let s_go = sel_site.clone();
                                let p_go = sel_php.clone();
                                if app.busy_actions.contains("compat_scan") {
                                    btn_loading("cmp-run-btn", "Scanning…", app.anim_phase, true, p)
                                        .into_any_element()
                                } else {
                                    btn_primary_icon("cmp-run-btn", "play", "Run Compatibility Scan", p)
                                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                                            if s_go.is_empty() || p_go.is_empty() {
                                                this.push_toast(
                                                    ToastKind::Error,
                                                    "Select both a project and a PHP runtime first.",
                                                    cx,
                                                );
                                                return;
                                            }
                                            this.scan_compat_async(s_go.clone(), p_go.clone(), cx);
                                        }))
                                        .into_any_element()
                                }
                            }),
                    ),
            );

            if let Some(ref rep) = app.compat_report {
                let mut res_card = card(p).p(px(16.)).flex().flex_col().gap(px(10.)).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(SharedString::from(format!(
                                    "{} against {} — {} PHP files scanned",
                                    rep.site_name, rep.php_version, rep.files_scanned
                                ))),
                        )
                        .child(if rep.issues.is_empty() {
                            pill("0 Issues — Clean!", p.success_soft, p.success, p.success)
                        } else {
                            pill(
                                SharedString::from(format!("{} Issue(s)", rep.issues.len())),
                                p.danger_soft,
                                p.danger,
                                p.danger,
                            )
                        }),
                );
                for iss in rep.issues.iter().take(50) {
                    res_card = res_card.child(
                        div()
                            .p(px(9.))
                            .rounded(px(7.))
                            .bg(p.input_bg)
                            .font_family("JetBrains Mono")
                            .text_size(px(11.5))
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(div().text_color(p.warning).child(SharedString::from(iss.file.clone())))
                            .child(div().text_color(p.text).child(SharedString::from(iss.message.clone()))),
                    );
                }
                root = root.child(res_card);
            }
        }
    }

    root
}
