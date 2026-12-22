use crate::ui::assets::brand_asset_path;
use crate::ui::theme::{site_avatar_colors, stack_badge_colors, Palette};
use gpui::{
    canvas, div, ease_out_quint, fill, img, point, prelude::*, px, radians, rgba, size, svg,
    Animation, AnimationExt, AnyElement, Bounds, Div, ElementId, FontWeight, HighlightStyle, Hsla,
    ObjectFit, PathBuilder, Point, SharedString, Stateful, StyledText, Svg, Transformation,
};
use qrcode::{Color as QrColor, QrCode};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

static HOVERED_ICON_KEY: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn hovered_icon_store() -> &'static Mutex<Option<String>> {
    HOVERED_ICON_KEY.get_or_init(|| Mutex::new(None))
}

pub fn set_icon_hovered(key: &str, hovered: bool) -> bool {
    let mut guard = hovered_icon_store().lock().unwrap();
    if hovered {
        if guard.as_deref() == Some(key) {
            return false;
        }
        *guard = Some(key.to_string());
        true
    } else if guard.as_deref() == Some(key) {
        *guard = None;
        true
    } else {
        false
    }
}

pub fn is_icon_hovered(key: &str) -> bool {
    hovered_icon_store().lock().unwrap().as_deref() == Some(key)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconMotion {
    Spin,
    SpinQuarter,
    SpinReverse,
    NudgeUpRight,
    BounceDown,
    Wiggle,
    SlideRight,
    ScalePop,
}

pub fn motion_for_icon(name: &str) -> IconMotion {
    match name {
        "refresh-cw" | "settings" => IconMotion::Spin,
        "x" => IconMotion::SpinQuarter,
        "rotate-ccw" => IconMotion::SpinReverse,
        "external-link" => IconMotion::NudgeUpRight,
        "download" | "folder-down" => IconMotion::BounceDown,
        "trash-2" | "bug" | "shield-alert" => IconMotion::Wiggle,
        "play" | "arrow-left-right" | "terminal" => IconMotion::SlideRight,
        _ => IconMotion::ScalePop,
    }
}

pub fn icon_hover_transform(motion: IconMotion, delta: f32) -> Transformation {
    let d = delta.clamp(0.0, 1.0);
    match motion {
        IconMotion::Spin => Transformation::rotate(radians(d * std::f32::consts::TAU)),
        IconMotion::SpinQuarter => Transformation::rotate(radians(d * std::f32::consts::FRAC_PI_2)),
        IconMotion::SpinReverse => Transformation::rotate(radians(-d * std::f32::consts::TAU)),
        IconMotion::NudgeUpRight => {
            let pop = (d * std::f32::consts::PI).sin();
            Transformation::translate(point(px(2.0 * pop), px(-2.0 * pop)))
                .with_scaling(size(1.0 + 0.08 * pop, 1.0 + 0.08 * pop))
        }
        IconMotion::BounceDown => {
            let hop = (d * std::f32::consts::PI).sin();
            Transformation::translate(point(px(0.0), px(2.4 * hop)))
        }
        IconMotion::Wiggle => {
            let sway = (d * std::f32::consts::TAU * 1.5).sin() * (1.0 - d * 0.45);
            Transformation::rotate(radians(sway * 0.28))
        }
        IconMotion::SlideRight => {
            let nudge = (d * std::f32::consts::PI).sin();
            Transformation::translate(point(px(2.2 * nudge), px(0.0)))
        }
        IconMotion::ScalePop => {
            let pop = 1.0 + 0.16 * (d * std::f32::consts::PI).sin();
            Transformation::scale(size(pop, pop))
        }
    }
}

/// GPU-native hover-animated Lucide icon (0 CPU / 0 FPS when not hovered).
pub fn animated_icon(hover_key: &str, name: &str, size_px: f32, color: Hsla) -> AnyElement {
    if !is_icon_hovered(hover_key) {
        return icon(name, size_px, color).into_any_element();
    }
    let motion = motion_for_icon(name);
    icon(name, size_px, color)
        .with_animation(
            SharedString::from(format!("ianim-{hover_key}")),
            Animation::new(Duration::from_millis(360)).with_easing(ease_out_quint()),
            move |s, d| s.with_transformation(icon_hover_transform(motion, d)),
        )
        .into_any_element()
}

/// Crisp monochrome Lucide vector icon rendered at exact target device pixels via GPUI's native SVG pipeline.
pub fn icon(name: &str, size_px: f32, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

/// Renders an authentic, full-color official brand SVG (normalized to 36x36 -> 72x72 2x HiDPI in GPUI)
/// inside a crisp rounded tile with theme-calibrated backing so every brand logo is razor-sharp.
pub fn brand_icon(id: &str, engine: Option<&str>, size_px: f32, p: Palette) -> Div {
    let path = brand_asset_path(id, engine);
    let is_mariadb = path == "brands/mariadb.svg";
    let is_mailpit = path == "brands/mailpit.svg";
    let is_logo = path == "brands/neolocalserver.svg";

    let tile_bg: Hsla = if is_logo {
        rgba(0x00000000).into()
    } else if is_mariadb {
        rgba(0xf8fafcff).into()
    } else if is_mailpit {
        rgba(0x0f172aff).into()
    } else if p.is_dark {
        rgba(0xffffff0f).into()
    } else {
        rgba(0x0f172a09).into()
    };

    let pad = if is_logo { 0.0 } else { (size_px * 0.13).clamp(3.0, 5.5) };
    let inner = (size_px - pad * 2.0).max(12.0);

    let mut tile = div()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px((size_px * 0.24).clamp(5.0, 10.0)))
        .bg(tile_bg)
        .p(px(pad));

    if !is_logo {
        tile = tile.border_1().border_color(if is_mariadb {
            rgba(0xcbd5e1aa).into()
        } else {
            p.border
        });
    }

    tile.child(
        img(SharedString::from(path))
            .w(px(inner))
            .h(px(inner))
            .object_fit(ObjectFit::Contain),
    )
}

pub fn card(p: Palette) -> Div {
    div()
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .rounded(px(12.))
}

/// Primary solid button with crisp Lucide icon: keeps high-contrast accent_text on both default & hover states.
pub fn btn_primary_icon(
    id: impl Into<ElementId>,
    ico: &str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .px(px(13.))
        .py(px(7.))
        .rounded(px(8.))
        .bg(p.accent)
        .text_color(p.accent_text)
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.5))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.accent_hover))
        .active(move |s| s.opacity(0.86))
        .child(animated_icon(&hkey, ico, 14., p.accent_text))
        .child(label.into())
}

/// Loading button with a smooth rotating GPU spinner (non-interactive look while async action runs).
pub fn btn_loading(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    phase: f32,
    primary: bool,
    p: Palette,
) -> Stateful<Div> {
    let fg = if primary { p.accent_text } else { p.accent };
    let bg = if primary { p.accent } else { p.accent_soft };
    div()
        .id(id)
        .px(px(12.))
        .py(px(6.5))
        .rounded(px(8.))
        .bg(bg)
        .border_1()
        .border_color(p.accent)
        .text_color(fg)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .opacity(0.92)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .whitespace_nowrap()
        .child(spinner_canvas(phase, 13.5, fg))
        .child(label.into())
}

/// Crisp 8-dot rotating spinner rendered natively via `gpui::canvas` at exact device DPI.
pub fn spinner_canvas(phase: f32, size_px: f32, color: Hsla) -> Div {
    let dots: usize = 8;
    div().w(px(size_px)).h(px(size_px)).flex_shrink_0().child(
        canvas(
            move |_b, _w, _cx| (),
            move |bounds, _, window, _cx| {
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let cx = f32::from(bounds.origin.x) + w * 0.5;
                let cy = f32::from(bounds.origin.y) + h * 0.5;
                let orbit = w.min(h) * 0.36;
                let dot_r = (w.min(h) * 0.105).max(1.25);
                for i in 0..dots {
                    let frac = i as f32 / dots as f32;
                    let angle = (phase + frac) * std::f32::consts::TAU;
                    let dx = cx + angle.cos() * orbit - dot_r;
                    let dy = cy + angle.sin() * orbit - dot_r;
                    let alpha = 0.18 + 0.82 * frac;
                    let mut c = color;
                    c.a *= alpha;
                    let rect = Bounds::new(
                        Point::new(px(dx), px(dy)),
                        gpui::size(px(dot_r * 2.0), px(dot_r * 2.0)),
                    );
                    window.paint_quad(gpui::quad(
                        rect,
                        gpui::Corners::all(px(dot_r)),
                        c,
                        gpui::Edges::all(px(0.)),
                        rgba(0x00000000),
                        gpui::BorderStyle::default(),
                    ));
                }
            },
        )
        .size_full(),
    )
}

/// Smooth sliding luminous activity bar for topbar or indeterminate loading cards.
pub fn indeterminate_bar(phase: f32, color: Hsla, height_px: f32, p: Palette) -> Div {
    div()
        .w_full()
        .h(px(height_px))
        .rounded_full()
        .bg(p.border)
        .overflow_hidden()
        .child(
            canvas(
                move |_b, _w, _cx| (),
                move |bounds, _, window, _cx| {
                    let w: f32 = bounds.size.width.into();
                    let h: f32 = bounds.size.height.into();
                    let ox = f32::from(bounds.origin.x);
                    let oy = f32::from(bounds.origin.y);
                    let seg_w = (w * 0.28).max(40.0);
                    let t = phase.fract();
                    let x = ox + (t * (w + seg_w)) - seg_w;
                    let start = x.max(ox);
                    let end = (x + seg_w).min(ox + w);
                    if end > start {
                        let rect = Bounds::new(
                            Point::new(px(start), px(oy)),
                            gpui::size(px(end - start), px(h)),
                        );
                        window.paint_quad(fill(rect, color));
                    }
                },
            )
            .size_full(),
        )
}

/// Determinate progress bar with animated travelling sheen highlight while incomplete.
pub fn animated_progress_bar(percent: u8, phase: f32, color: Hsla, p: Palette) -> Div {
    let pct = (percent.min(100) as f32) / 100.0;
    div()
        .w_full()
        .h(px(8.))
        .rounded_full()
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .overflow_hidden()
        .child(
            canvas(
                move |_b, _w, _cx| (),
                move |bounds, _, window, _cx| {
                    let w: f32 = bounds.size.width.into();
                    let h: f32 = bounds.size.height.into();
                    let ox = f32::from(bounds.origin.x);
                    let oy = f32::from(bounds.origin.y);
                    let fill_w = (w * pct).max(if percent > 0 { 6.0 } else { 0.0 });
                    if fill_w > 0.0 {
                        let rect = Bounds::new(
                            Point::new(px(ox), px(oy)),
                            gpui::size(px(fill_w), px(h)),
                        );
                        window.paint_quad(fill(rect, color));
                        if percent < 100 {
                            let sheen_w = (fill_w * 0.35).clamp(18.0, 72.0);
                            let sx = ox + (phase.fract() * (fill_w + sheen_w)) - sheen_w;
                            let s0 = sx.max(ox);
                            let s1 = (sx + sheen_w).min(ox + fill_w);
                            if s1 > s0 {
                                let sheen = Bounds::new(
                                    Point::new(px(s0), px(oy)),
                                    gpui::size(px(s1 - s0), px(h)),
                                );
                                window.paint_quad(fill(sheen, rgba(0xffffff48)));
                            }
                        }
                    }
                },
            )
            .size_full(),
        )
}

pub fn btn_surface(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(11.))
        .py(px(6.5))
        .rounded(px(8.))
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .text_color(p.text)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
        .active(move |s| s.opacity(0.84))
        .child(label.into())
}

pub fn btn_surface_icon(
    id: impl Into<ElementId>,
    ico: &str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .px(px(11.))
        .py(px(6.5))
        .rounded(px(8.))
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .text_color(p.text)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
        .active(move |s| s.opacity(0.84))
        .child(animated_icon(&hkey, ico, 13.5, p.text_secondary))
        .child(label.into())
}

/// Soft accent button: hover deepens the translucent accent tint (NEVER fills solid p.accent behind p.accent text!).
pub fn btn_accent_soft(
    id: impl Into<ElementId>,
    ico: &str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .px(px(10.5))
        .py(px(5.5))
        .rounded(px(8.))
        .bg(p.accent_soft)
        .border_1()
        .border_color(p.accent)
        .text_color(p.accent)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.accent_soft_hover))
        .active(move |s| s.opacity(0.84))
        .child(animated_icon(&hkey, ico, 13.5, p.accent))
        .child(label.into())
}

/// Danger button with icon: hover deepens the translucent danger tint so danger text stays 100% legible in GPUI.
pub fn btn_danger_icon(
    id: impl Into<ElementId>,
    ico: &str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .bg(p.danger_soft)
        .border_1()
        .border_color(p.danger)
        .text_color(p.danger)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.danger_soft_hover))
        .active(move |s| s.opacity(0.84))
        .child(animated_icon(&hkey, ico, 13.5, p.danger))
        .child(label.into())
}

pub fn btn_small_icon(
    id: impl Into<ElementId>,
    ico: &str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .px(px(8.5))
        .py(px(4.5))
        .rounded(px(6.5))
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .text_color(p.text)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .whitespace_nowrap()
        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
        .active(move |s| s.opacity(0.84))
        .child(animated_icon(&hkey, ico, 13., p.text_secondary))
        .child(label.into())
}

pub fn icon_btn(
    id: impl Into<ElementId>,
    ico: &str,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .w(px(27.))
        .h(px(26.))
        .rounded(px(6.5))
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
        .child(animated_icon(&hkey, ico, 13.5, p.text_secondary))
}

pub fn icon_btn_danger(
    id: impl Into<ElementId>,
    ico: &str,
    p: Palette,
) -> Stateful<Div> {
    let el_id: ElementId = id.into();
    let hkey = format!("{el_id:?}");
    let hkey_cb = hkey.clone();
    div()
        .id(el_id)
        .on_hover(move |hovered, window, _cx| {
            if set_icon_hovered(&hkey_cb, *hovered) {
                window.refresh();
            }
        })
        .w(px(27.))
        .h(px(26.))
        .rounded(px(6.5))
        .bg(p.danger_soft)
        .border_1()
        .border_color(p.danger)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(p.danger_soft_hover))
        .child(animated_icon(&hkey, ico, 13.5, p.danger))
}

pub fn toggle_switch(id: impl Into<gpui::ElementId>, checked: bool, p: Palette) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(38.))
        .h(px(21.))
        .rounded(px(999.))
        .p(px(2.5))
        .bg(if checked { p.success } else { p.elevated })
        .border_1()
        .border_color(if checked { p.success } else { p.border_strong })
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_start()
        .flex_shrink_0()
        .child(
            div()
                .w(px(15.))
                .h(px(15.))
                .rounded(px(999.))
                .bg(rgba(0xffffffff))
                .ml(px(if checked { 16. } else { 0. })),
        )
}

pub fn status_dot(color: Hsla, size_px: f32) -> Div {
    div()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(999.))
        .bg(color)
        .flex_shrink_0()
}

pub fn pill(label: impl Into<SharedString>, bg: Hsla, fg: Hsla, border: Hsla) -> Div {
    div()
        .px(px(7.5))
        .py(px(2.5))
        .rounded(px(6.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_color(fg)
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .flex_shrink_0()
        .child(label.into())
}

pub fn stack_badge(framework: &str, is_dark: bool) -> Div {
    let label = if framework.trim().is_empty() {
        "PHP"
    } else {
        framework.trim()
    };
    let c = stack_badge_colors(label, is_dark);
    div()
        .px(px(8.))
        .py(px(2.5))
        .rounded(px(6.))
        .bg(c.bg)
        .border_1()
        .border_color(c.border)
        .flex()
        .items_center()
        .gap(px(5.))
        .whitespace_nowrap()
        .flex_shrink_0()
        .child(status_dot(c.dot, 5.5))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.fg)
                .child(SharedString::from(label.to_string())),
        )
}

pub fn site_avatar(name: &str, size_px: f32, is_dark: bool) -> Div {
    let c = site_avatar_colors(name, is_dark);
    let ch = name
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "S".into());
    div()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(9.))
        .bg(c.bg)
        .border_1()
        .border_color(c.border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .text_color(c.fg)
        .text_size(px(size_px * 0.44))
        .font_weight(FontWeight::BOLD)
        .child(SharedString::from(ch))
}

pub fn progress_bar(percent: u8, color: Hsla, p: Palette) -> Div {
    let pct = percent.min(100) as f32 / 100.0;
    div()
        .w_full()
        .h(px(7.))
        .rounded(px(999.))
        .bg(p.elevated)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct))
                .rounded(px(999.))
                .bg(color),
        )
}

pub fn sparkline_canvas(
    samples: Vec<f32>,
    stroke_color: Hsla,
    fill_color: Hsla,
    height_px: f32,
) -> impl IntoElement {
    canvas(
        move |_bounds, _window, _cx| samples,
        move |bounds, data, window, _cx| {
            if data.len() < 2 {
                return;
            }
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            if w <= 4.0 || h <= 4.0 {
                return;
            }
            let origin_x: f32 = bounds.origin.x.into();
            let origin_y: f32 = bounds.origin.y.into();
            let step = w / (data.len() - 1) as f32;
            let pts: Vec<Point<gpui::Pixels>> = data
                .iter()
                .enumerate()
                .map(|(i, val)| {
                    let norm = (*val / 100.0).clamp(0.0, 1.0);
                    Point::new(
                        px(origin_x + i as f32 * step),
                        px(origin_y + h - (norm * (h - 6.0)) - 3.0),
                    )
                })
                .collect();

            let mut area = PathBuilder::fill();
            area.move_to(Point::new(px(origin_x), px(origin_y + h)));
            for pt in &pts {
                area.line_to(*pt);
            }
            area.line_to(Point::new(px(origin_x + w), px(origin_y + h)));
            area.close();
            if let Ok(path) = area.build() {
                window.paint_path(path, fill_color);
            }

            let mut line = PathBuilder::stroke(px(2.0));
            line.move_to(pts[0]);
            for pt in &pts[1..] {
                line.line_to(*pt);
            }
            if let Ok(path) = line.build() {
                window.paint_path(path, stroke_color);
            }
        },
    )
    .w_full()
    .h(px(height_px))
}

pub fn qr_canvas(payload: String, size_px: f32) -> impl IntoElement {
    let matrix: Option<(usize, Vec<bool>)> = QrCode::new(payload.as_bytes()).ok().map(|code| {
        let w = code.width();
        let bits = code
            .to_colors()
            .into_iter()
            .map(|c| matches!(c, QrColor::Dark))
            .collect();
        (w, bits)
    });

    div()
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0xffffffff))
        .child(
            canvas(
                move |_bounds, _window, _cx| matrix,
                move |bounds, data, window, _cx| {
                    let Some((n, bits)) = data else { return };
                    if n == 0 {
                        return;
                    }
                    let total: f32 = bounds.size.width.into();
                    let cell = total / n as f32;
                    let ox: f32 = bounds.origin.x.into();
                    let oy: f32 = bounds.origin.y.into();
                    let black: Hsla = rgba(0x0f172aff).into();

                    for row in 0..n {
                        for col in 0..n {
                            if bits[row * n + col] {
                                let rect = Bounds::new(
                                    Point::new(px(ox + col as f32 * cell), px(oy + row as f32 * cell)),
                                    gpui::size(px(cell.ceil()), px(cell.ceil())),
                                );
                                window.paint_quad(fill(rect, black));
                            }
                        }
                    }
                },
            )
            .w(px(size_px))
            .h(px(size_px)),
        )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MdKind {
    Bold,
    Code,
}

/// Strips inline Markdown (`**bold**` and `` `code` ``) and returns `(plain_text, style_ranges)`
/// with exact UTF-8 byte ranges suitable for GPUI `StyledText`.
fn parse_inline_markdown(input: &str) -> (String, Vec<(std::ops::Range<usize>, MdKind)>) {
    let mut plain = String::with_capacity(input.len());
    let mut ranges: Vec<(std::ops::Range<usize>, MdKind)> = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'*' {
            if let Some(rel_end) = input[i + 2..].find("**") {
                let inner = input[i + 2..i + 2 + rel_end].replace('`', "");
                if !inner.is_empty() {
                    let start = plain.len();
                    plain.push_str(&inner);
                    let end = plain.len();
                    ranges.push((start..end, MdKind::Bold));
                    i += 2 + rel_end + 2;
                    continue;
                }
            }
        }
        if bytes[i] == b'`' {
            if let Some(rel_end) = input[i + 1..].find('`') {
                let inner = &input[i + 1..i + 1 + rel_end];
                if !inner.is_empty() {
                    let start = plain.len();
                    plain.push_str(inner);
                    let end = plain.len();
                    ranges.push((start..end, MdKind::Code));
                    i += 1 + rel_end + 1;
                    continue;
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        plain.push(ch);
        i += ch.len_utf8();
    }
    (plain, ranges)
}

/// Renders Markdown release notes cleanly using GPUI `StyledText` with native word wrapping,
/// structured bullet dots, semibold highlights, and accented inline code spans.
pub fn render_markdown_notes(notes: &str, p: Palette) -> Div {
    let bold_style = HighlightStyle {
        color: Some(p.text),
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    let code_style = HighlightStyle {
        color: Some(p.accent),
        background_color: Some(p.accent_soft),
        ..Default::default()
    };

    let mut container = div().flex().flex_col().gap(px(5.5));
    for raw_line in notes.lines() {
        let trimmed_end = raw_line.trim_end();
        if trimmed_end.trim().is_empty() {
            continue;
        }
        let leading_spaces = trimmed_end.len() - trimmed_end.trim_start().len();
        let trimmed = trimmed_end.trim_start();

        let (is_bullet, is_sub, is_heading, body_text) =
            if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
                (true, leading_spaces >= 2, false, rest)
            } else if let Some(rest) = trimmed
                .strip_prefix("### ")
                .or_else(|| trimmed.strip_prefix("## "))
                .or_else(|| trimmed.strip_prefix("# "))
            {
                (false, false, true, rest)
            } else {
                (false, false, false, trimmed)
            };

        let (plain, raw_ranges) = parse_inline_markdown(body_text);
        let highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = raw_ranges
            .into_iter()
            .map(|(r, k)| {
                (
                    r,
                    match k {
                        MdKind::Bold => bold_style,
                        MdKind::Code => code_style,
                    },
                )
            })
            .collect();

        if is_heading {
            container = container.child(
                div()
                    .mt(px(3.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(SharedString::from(plain)),
            );
        } else if is_bullet {
            let dot = if is_sub {
                div()
                    .w(px(4.5))
                    .h(px(4.5))
                    .mt(px(6.5))
                    .rounded_full()
                    .border_1()
                    .border_color(p.muted)
                    .flex_shrink_0()
            } else {
                div()
                    .w(px(5.))
                    .h(px(5.))
                    .mt(px(6.5))
                    .rounded_full()
                    .bg(p.accent)
                    .flex_shrink_0()
            };
            container = container.child(
                div()
                    .pl(px(if is_sub { 16. } else { 2. }))
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(dot)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(p.text_secondary)
                            .child(StyledText::new(plain).with_highlights(highlights)),
                    ),
            );
        } else {
            container = container.child(
                div()
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(p.text_secondary)
                    .child(StyledText::new(plain).with_highlights(highlights)),
            );
        }
    }
    container
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_markdown_inline_bold_and_code_ranges() {
        let (plain, ranges) =
            parse_inline_markdown("**Zero-Freeze**: Replaced `netstat.exe` with native API.");
        assert_eq!(plain, "Zero-Freeze: Replaced netstat.exe with native API.");
        assert_eq!(ranges.len(), 2);
        assert_eq!(&plain[ranges[0].0.clone()], "Zero-Freeze");
        assert_eq!(ranges[0].1, MdKind::Bold);
        assert_eq!(&plain[ranges[1].0.clone()], "netstat.exe");
        assert_eq!(ranges[1].1, MdKind::Code);
    }

    #[test]
    fn hover_icon_state_and_motion_mapping() {
        assert_eq!(motion_for_icon("refresh-cw"), IconMotion::Spin);
        assert_eq!(motion_for_icon("settings"), IconMotion::Spin);
        assert_eq!(motion_for_icon("x"), IconMotion::SpinQuarter);
        assert_eq!(motion_for_icon("rotate-ccw"), IconMotion::SpinReverse);
        assert_eq!(motion_for_icon("external-link"), IconMotion::NudgeUpRight);
        assert_eq!(motion_for_icon("download"), IconMotion::BounceDown);
        assert_eq!(motion_for_icon("trash-2"), IconMotion::Wiggle);
        assert_eq!(motion_for_icon("terminal"), IconMotion::SlideRight);
        assert_eq!(motion_for_icon("database"), IconMotion::ScalePop);

        assert!(set_icon_hovered("test-icon-a", true));
        assert!(!set_icon_hovered("test-icon-a", true));
        assert!(is_icon_hovered("test-icon-a"));
        assert!(set_icon_hovered("test-icon-b", true));
        assert!(!is_icon_hovered("test-icon-a"));
        assert!(is_icon_hovered("test-icon-b"));
        assert!(!set_icon_hovered("test-icon-a", false));
        assert!(is_icon_hovered("test-icon-b"));
        assert!(set_icon_hovered("test-icon-b", false));
        assert!(!is_icon_hovered("test-icon-b"));
    }
}
