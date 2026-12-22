use crate::ui::app::NeoApp;
use crate::ui::widgets::{
    brand_icon, btn_danger_icon, btn_loading, btn_surface_icon, card, icon, pill, progress_bar,
    sparkline_canvas,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

fn is_protected_system_proc(pid: u32, name: &str) -> bool {
    if pid <= 4 {
        return true;
    }
    let low = name.to_ascii_lowercase();
    matches!(
        low.as_str(),
        "system" | "svchost.exe" | "lsass.exe" | "services.exe" | "wininit.exe" | "csrss.exe" | "smss.exe"
    )
}

pub fn render(app: &NeoApp, cx: &mut Context<NeoApp>) -> impl IntoElement {
    let p = app.palette();
    let m = app.metrics.as_ref();
    let cpu_pct = m.map(|x| x.cpu_percent).unwrap_or(0.0);
    let ram_pct = m.map(|x| x.memory_percent).unwrap_or(0.0);
    let ram_used = m.map(|x| x.memory_used_mb / 1024.0).unwrap_or(0.0);
    let ram_total = m.map(|x| x.memory_total_mb / 1024.0).unwrap_or(0.0);
    let disk_used = m.map(|x| x.disk_used_gb).unwrap_or(0.0);
    let disk_total = m.map(|x| x.disk_total_gb).unwrap_or(1.0).max(1.0);
    let disk_pct = ((disk_used / disk_total) * 100.0).clamp(0.0, 100.0) as u8;
    let disk_label = m.map(|x| x.disk_label.as_str()).unwrap_or("C:");
    let app_ram = m.map(|x| x.app_memory_mb).unwrap_or(0.0);
    let lan_ip = m.map(|x| x.lan_ip.as_str()).unwrap_or("127.0.0.1");
    let running_count = app.services.iter().filter(|s| s.running).count();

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
                            .child("Server Monitoring"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted)
                            .child("Live 2s GPU telemetry, per-service resources, and TCP port conflict inspector."),
                    ),
            )
            .child(if app.busy_actions.contains("ports_load") {
                btn_loading("mon-refresh-ports", "Refreshing…", app.anim_phase, false, p)
                    .into_any_element()
            } else {
                btn_surface_icon("mon-refresh-ports", "refresh-cw", "Refresh Ports", p)
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.load_ports_async();
                        cx.notify();
                    }))
                    .into_any_element()
            }),
    );

    // Top GPU Sparkline Telemetry Row
    root = root.child(
        div()
            .flex()
            .gap(px(12.))
            .child(
                card(p)
                    .flex_1()
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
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
                                    .child(icon("cpu", 14.5, p.accent))
                                    .child(div().text_size(px(12.)).text_color(p.muted).child("CPU Usage")),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.accent)
                                    .child(SharedString::from(format!("{cpu_pct:.1}%"))),
                            ),
                    )
                    .child(sparkline_canvas(
                        app.cpu_history.clone(),
                        p.accent,
                        p.accent_soft,
                        68.,
                    )),
            )
            .child(
                card(p)
                    .flex_1()
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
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
                                    .child(icon("memory-stick", 14.5, p.success))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(p.muted)
                                            .child(SharedString::from(format!(
                                                "Memory ({ram_used:.1} / {ram_total:.1} GB)"
                                            ))),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.success)
                                    .child(SharedString::from(format!("{ram_pct:.1}%"))),
                            ),
                    )
                    .child(sparkline_canvas(
                        app.ram_history.clone(),
                        p.success,
                        p.success_soft,
                        68.,
                    )),
            )
            .child(
                card(p)
                    .w(px(285.))
                    .flex_shrink_0()
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(10.))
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
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(icon("hard-drive", 13.5, p.warning))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(p.muted)
                                                    .child(SharedString::from(format!(
                                                        "Disk ({disk_label})"
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.5))
                                            .text_color(p.text)
                                            .child(SharedString::from(format!(
                                                "{disk_used:.0} / {disk_total:.0} GB"
                                            ))),
                                    ),
                            )
                            .child(progress_bar(disk_pct, p.warning, p)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .pt(px(6.))
                            .border_t_1()
                            .border_color(p.border)
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(12.))
                                    .child(div().text_color(p.muted).child("Active Services"))
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.success)
                                            .child(SharedString::from(running_count.to_string())),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(12.))
                                    .child(div().text_color(p.muted).child("Native App RSS"))
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.accent)
                                            .child(SharedString::from(format!("{app_ram:.1} MB"))),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(12.))
                                    .child(div().text_color(p.muted).child("LAN IP"))
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_color(p.text)
                                            .child(SharedString::from(lan_ip.to_string())),
                                    ),
                            ),
                    ),
            ),
    );

    // Per-Service Resource Table (consistent gap(14) & clean column widths!)
    let mut svc_table = card(p).overflow_hidden().flex().flex_col().child(
        div()
            .px(px(16.))
            .py(px(10.))
            .bg(p.elevated)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .gap(px(14.))
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(p.muted)
            .child(div().flex_1().min_w(px(180.)).child("SERVICE"))
            .child(div().w(px(80.)).flex_shrink_0().child("PID"))
            .child(div().w(px(80.)).flex_shrink_0().child("PORT"))
            .child(div().w(px(84.)).flex_shrink_0().child("CPU"))
            .child(div().w(px(96.)).flex_shrink_0().child("MEMORY"))
            .child(div().w(px(100.)).flex_shrink_0().child("UPTIME")),
    );

    for svc in &app.services {
        let sm = m.and_then(|x| x.service_metrics.iter().find(|s| s.id == svc.id));
        let active_ver: Option<String> = {
            let list = match svc.id.as_str() {
                "apache" => &app.discovery.apache,
                "nginx" => &app.discovery.nginx,
                "mysql" => &app.discovery.mysql,
                "redis" => &app.discovery.redis,
                "memcached" => &app.discovery.memcached,
                "mailpit" => &app.discovery.mailpit,
                "postgresql" => &app.discovery.postgresql,
                "mongodb" => &app.discovery.mongodb,
                _ => &[][..],
            };
            list.iter()
                .find(|r| r.is_active)
                .or_else(|| list.first())
                .map(|r| r.version.clone())
                .or_else(|| {
                    svc.active_version
                        .as_deref()
                        .and_then(|s| s.split(|c: char| !c.is_ascii_digit() && c != '.').find(|p| p.contains('.')))
                        .map(|s| s.to_string())
                })
        };
        let pid_str = svc
            .pid
            .map(|x| x.to_string())
            .unwrap_or_else(|| "—".into());
        let cpu_str = sm
            .map(|x| format!("{:.1}%", x.cpu_percent))
            .unwrap_or_else(|| "0.0%".into());
        let mem_str = sm
            .map(|x| format!("{:.1} MB", x.memory_mb))
            .unwrap_or_else(|| "0.0 MB".into());
        let up_str = if svc.uptime_secs > 0 {
            format!("{}m {}s", svc.uptime_secs / 60, svc.uptime_secs % 60)
        } else if svc.running {
            "External".into()
        } else {
            "—".into()
        };

        svc_table = svc_table.child(
            div()
                .px(px(16.))
                .py(px(9.5))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(180.))
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .child(brand_icon(&svc.id, svc.engine.as_deref(), 26., p))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(SharedString::from(svc.name.clone())),
                        )
                        .when_some(active_ver, |el, ver| {
                            el.child(
                                div()
                                    .px(px(5.5))
                                    .py(px(1.5))
                                    .rounded(px(5.))
                                    .bg(p.elevated)
                                    .border_1()
                                    .border_color(p.border)
                                    .font_family("JetBrains Mono")
                                    .text_size(px(10.))
                                    .text_color(p.muted)
                                    .child(SharedString::from(format!("v{ver}"))),
                            )
                        })
                        .when(svc.running, |el| {
                            el.child(pill("LIVE", p.success_soft, p.success, p.success))
                        }),
                )
                .child(
                    div()
                        .w(px(80.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(pid_str)),
                )
                .child(
                    div()
                        .w(px(80.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text_secondary)
                        .child(SharedString::from(format!(":{}", svc.port))),
                )
                .child(
                    div()
                        .w(px(84.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .child(SharedString::from(cpu_str)),
                )
                .child(
                    div()
                        .w(px(96.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .child(SharedString::from(mem_str)),
                )
                .child(
                    div()
                        .w(px(100.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(up_str)),
                ),
        );
    }
    root = root.child(svc_table);

    // TCP Port Conflict Inspector: conflicts sorted FIRST, crisp spacing, shrink-to-fit badges, Protected OS indicator!
    let mut sorted_ports = app.active_ports.clone();
    sorted_ports.sort_by(|a, b| {
        b.conflict_service
            .is_some()
            .cmp(&a.conflict_service.is_some())
            .then_with(|| b.owner_service.is_some().cmp(&a.owner_service.is_some()))
            .then_with(|| a.port.cmp(&b.port))
    });

    let mut ports_card = card(p).overflow_hidden().flex().flex_col().child(
        div()
            .px(px(16.))
            .py(px(10.))
            .bg(p.elevated)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .gap(px(14.))
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(p.muted)
            .child(div().w(px(80.)).flex_shrink_0().child("PORT"))
            .child(div().flex_1().min_w(px(160.)).child("PROCESS"))
            .child(div().w(px(84.)).flex_shrink_0().child("PID"))
            .child(div().w(px(176.)).flex_shrink_0().child("STATUS / CONFLICT"))
            .child(
                div()
                    .w(px(106.))
                    .flex_shrink_0()
                    .flex()
                    .justify_end()
                    .child("ACTION"),
            ),
    );

    for ap in sorted_ports.iter().take(40) {
        let pid = ap.pid;
        let protected = is_protected_system_proc(pid, &ap.process_name);
        ports_card = ports_card.child(
            div()
                .px(px(16.))
                .py(px(8.5))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .w(px(80.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.accent)
                        .child(SharedString::from(format!(":{}", ap.port))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(160.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(SharedString::from(ap.process_name.clone())),
                )
                .child(
                    div()
                        .w(px(84.))
                        .flex_shrink_0()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(pid.to_string())),
                )
                .child(
                    // Flex container keeps badge shrink-to-fit instead of stretching into Action column!
                    div()
                        .w(px(176.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .child(if let Some(ref c) = ap.conflict_service {
                            pill(
                                SharedString::from(format!("Conflict: {c}")),
                                p.danger_soft,
                                p.danger,
                                p.danger,
                            )
                        } else if let Some(ref o) = ap.owner_service {
                            pill(
                                SharedString::from(format!("Active: {o}")),
                                p.success_soft,
                                p.success,
                                p.success,
                            )
                        } else {
                            pill("OK", p.elevated, p.muted, p.border)
                        }),
                )
                .child(
                    div()
                        .w(px(106.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_end()
                        .child(if protected {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .text_size(px(11.))
                                .text_color(p.muted)
                                .child(icon("shield-check", 12.5, p.muted))
                                .child("Protected")
                                .into_any_element()
                        } else {
                            btn_danger_icon(
                                SharedString::from(format!("kill-pid-{pid}-{}", ap.port)),
                                "x",
                                "Kill",
                                p,
                            )
                            .py(px(4.))
                            .px(px(9.))
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.kill_pid_async(pid, cx);
                            }))
                            .into_any_element()
                        }),
                ),
        );
    }

    root.child(ports_card)
}
