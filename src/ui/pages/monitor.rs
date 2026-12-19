use crate::core::monitor;
use crate::ui::app::{NeoApp, ToastKind};
use crate::ui::widgets::{
    brand_icon, btn_danger, btn_surface, card, pill, progress_bar, sparkline_canvas,
};
use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};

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
                            .child("Live 1.5s GPU-rendered telemetry, per-service resources, and TCP port inspector."),
                    ),
            )
            .child(
                btn_surface("mon-refresh-ports", "↻ Refresh Ports", p).on_click(cx.listener(
                    |this, _ev, _w, cx| {
                        this.load_ports_async();
                        cx.notify();
                    },
                )),
            ),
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
                            .child(div().text_size(px(12.)).text_color(p.muted).child("CPU Usage"))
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
                                    .text_size(px(12.))
                                    .text_color(p.muted)
                                    .child(SharedString::from(format!(
                                        "Memory ({ram_used:.1} / {ram_total:.1} GB)"
                                    ))),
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
                    .w(px(280.))
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(p.muted)
                                            .child(SharedString::from(format!("Disk ({disk_label})"))),
                                    )
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(12.))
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

    // Per-Service Resource Table
    let mut svc_table = card(p).overflow_hidden().flex().flex_col().child(
        div()
            .px(px(16.))
            .py(px(10.))
            .bg(p.elevated)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(p.muted)
            .child(div().flex_1().child("SERVICE"))
            .child(div().w(px(90.)).child("PID"))
            .child(div().w(px(90.)).child("PORT"))
            .child(div().w(px(100.)).child("CPU"))
            .child(div().w(px(110.)).child("MEMORY"))
            .child(div().w(px(100.)).child("UPTIME")),
    );

    for svc in &app.services {
        let sm = m.and_then(|x| x.service_metrics.iter().find(|s| s.id == svc.id));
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
                .py(px(9.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .child(brand_icon(&svc.id, svc.engine.as_deref(), 24., p))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(SharedString::from(svc.name.clone())),
                        )
                        .when(svc.running, |el| {
                            el.child(pill("LIVE", p.success_soft, p.success, p.success))
                        }),
                )
                .child(
                    div()
                        .w(px(90.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(pid_str)),
                )
                .child(
                    div()
                        .w(px(90.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text_secondary)
                        .child(SharedString::from(format!(":{}", svc.port))),
                )
                .child(
                    div()
                        .w(px(100.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .child(SharedString::from(cpu_str)),
                )
                .child(
                    div()
                        .w(px(110.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .child(SharedString::from(mem_str)),
                )
                .child(
                    div()
                        .w(px(100.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(up_str)),
                ),
        );
    }
    root = root.child(svc_table);

    // TCP Port Conflict Inspector
    let mut ports_card = card(p).overflow_hidden().flex().flex_col().child(
        div()
            .px(px(16.))
            .py(px(10.))
            .bg(p.elevated)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(p.muted)
            .child(div().w(px(85.)).child("PORT"))
            .child(div().flex_1().child("PROCESS"))
            .child(div().w(px(90.)).child("PID"))
            .child(div().w(px(150.)).child("CONFLICT"))
            .child(div().w(px(90.)).child("ACTION")),
    );

    for ap in app.active_ports.iter().take(40) {
        let pid = ap.pid;
        ports_card = ports_card.child(
            div()
                .px(px(16.))
                .py(px(8.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .child(
                    div()
                        .w(px(85.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.accent)
                        .child(SharedString::from(format!(":{}", ap.port))),
                )
                .child(
                    div()
                        .flex_1()
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.text)
                        .child(SharedString::from(ap.process_name.clone())),
                )
                .child(
                    div()
                        .w(px(90.))
                        .font_family("JetBrains Mono")
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .child(SharedString::from(pid.to_string())),
                )
                .child(div().w(px(150.)).child(if let Some(ref c) = ap.conflict_service {
                    pill(
                        SharedString::from(format!("Conflict: {c}")),
                        p.danger_soft,
                        p.danger,
                        p.danger,
                    )
                } else {
                    pill("OK", p.elevated, p.muted, p.border)
                }))
                .child(
                    div().w(px(90.)).child(
                        btn_danger(SharedString::from(format!("kill-pid-{pid}-{}", ap.port)), "Kill", p)
                            .py(px(3.5))
                            .px(px(8.))
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                match monitor::kill_pid_safely(pid) {
                                    Ok(msg) => {
                                        this.push_toast(ToastKind::Success, msg, cx);
                                        this.load_ports_async();
                                    }
                                    Err(e) => this.push_toast(ToastKind::Error, e, cx),
                                }
                            })),
                    ),
                ),
        );
    }

    root.child(ports_card)
}
