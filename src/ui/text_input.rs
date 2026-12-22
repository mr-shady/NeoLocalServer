use crate::ui::theme::Palette;
use gpui::{
    canvas, div, prelude::*, px, rgba, ClipboardItem, Context, EventEmitter, FocusHandle,
    Focusable, Hsla, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    SharedString, Task, Window,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum TextInputEvent {
    Changed(String),
    Submitted(String),
}

pub struct TextInput {
    focus: FocusHandle,
    value: String,
    cursor: usize,
    anchor: Option<usize>,
    dragging: bool,
    bounds_left: Rc<Cell<f32>>,
    placeholder: String,
    multiline: bool,
    monospace: bool,
    password: bool,
    max_height_px: Option<f32>,
    palette: Palette,
    cursor_visible: bool,
    was_focused: bool,
    blink_task: Option<Task<()>>,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextInput {
    pub fn new(
        cx: &mut Context<Self>,
        placeholder: impl Into<String>,
        initial: impl Into<String>,
        palette: Palette,
    ) -> Self {
        let value = initial.into();
        let cursor = value.len();
        Self {
            focus: cx.focus_handle(),
            value,
            cursor,
            anchor: None,
            dragging: false,
            bounds_left: Rc::new(Cell::new(0.0)),
            placeholder: placeholder.into(),
            multiline: false,
            monospace: false,
            password: false,
            max_height_px: None,
            palette,
            cursor_visible: false,
            was_focused: false,
            blink_task: None,
        }
    }

    fn reset_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let keep_going = this
                    .update(cx, |input, cx| {
                        if !input.was_focused {
                            input.cursor_visible = false;
                            input.blink_task = None;
                            return false;
                        }
                        input.cursor_visible = !input.cursor_visible;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    pub fn multiline(mut self, max_h: f32) -> Self {
        self.multiline = true;
        self.monospace = true;
        self.max_height_px = Some(max_h);
        self
    }

    pub fn monospace(mut self) -> Self {
        self.monospace = true;
        self
    }

    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    pub fn set_palette(&mut self, p: Palette) {
        self.palette = p;
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, val: impl Into<String>, cx: &mut Context<Self>) {
        self.value = val.into();
        self.cursor = self.value.len();
        self.anchor = None;
        self.dragging = false;
        cx.notify();
    }

    pub fn sel_range(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        let mut s0 = a.min(self.cursor).min(self.value.len());
        let mut s1 = a.max(self.cursor).min(self.value.len());
        while s0 > 0 && !self.value.is_char_boundary(s0) {
            s0 -= 1;
        }
        while s1 > 0 && !self.value.is_char_boundary(s1) {
            s1 -= 1;
        }
        (s0 < s1).then_some((s0, s1))
    }

    fn delete_selection(&mut self) -> bool {
        if let Some((s0, s1)) = self.sel_range() {
            self.value.drain(s0..s1);
            self.cursor = s0;
            self.anchor = None;
            true
        } else {
            self.anchor = None;
            false
        }
    }

    fn clamp_cursor(&mut self) {
        let mut c = self.cursor.min(self.value.len());
        while c > 0 && !self.value.is_char_boundary(c) {
            c -= 1;
        }
        self.cursor = c;
    }

    fn prev_char_boundary(&self, idx: usize) -> usize {
        if idx == 0 {
            return 0;
        }
        let mut i = idx.min(self.value.len()) - 1;
        while i > 0 && !self.value.is_char_boundary(i) {
            i -= 1;
        }
        i
    }

    fn next_char_boundary(&self, idx: usize) -> usize {
        if idx >= self.value.len() {
            return self.value.len();
        }
        let mut i = idx + 1;
        while i < self.value.len() && !self.value.is_char_boundary(i) {
            i += 1;
        }
        i
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.clamp_cursor();
        self.reset_blink(cx);
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;
        let shift = ks.modifiers.shift;

        if ctrl {
            match ks.key.as_str() {
                "v" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(mut text) = item.text() {
                            if !self.multiline {
                                text = text.replace(['\r', '\n'], " ");
                            } else {
                                text = text.replace("\r\n", "\n");
                            }
                            self.delete_selection();
                            self.value.insert_str(self.cursor, &text);
                            self.cursor += text.len();
                            cx.emit(TextInputEvent::Changed(self.value.clone()));
                            cx.notify();
                        }
                    }
                    return;
                }
                "c" => {
                    if !self.password {
                        let copied = if let Some((s0, s1)) = self.sel_range() {
                            self.value[s0..s1].to_string()
                        } else {
                            self.value.clone()
                        };
                        cx.write_to_clipboard(ClipboardItem::new_string(copied));
                    }
                    return;
                }
                "x" => {
                    if !self.password {
                        if let Some((s0, s1)) = self.sel_range() {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                self.value[s0..s1].to_string(),
                            ));
                            self.delete_selection();
                            cx.emit(TextInputEvent::Changed(self.value.clone()));
                            cx.notify();
                        }
                    }
                    return;
                }
                "a" => {
                    if !self.value.is_empty() {
                        self.anchor = Some(0);
                        self.cursor = self.value.len();
                    }
                    cx.notify();
                    return;
                }
                "backspace" => {
                    self.value.clear();
                    self.cursor = 0;
                    self.anchor = None;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                    return;
                }
                _ => return,
            }
        }

        match ks.key.as_str() {
            "backspace" => {
                if self.delete_selection() {
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else if self.cursor > 0 {
                    let prev = self.prev_char_boundary(self.cursor);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "delete" => {
                if self.delete_selection() {
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else if self.cursor < self.value.len() {
                    let next = self.next_char_boundary(self.cursor);
                    self.value.drain(self.cursor..next);
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "left" => {
                if shift {
                    self.anchor = self.anchor.or(Some(self.cursor));
                    self.cursor = self.prev_char_boundary(self.cursor);
                } else if let Some((s0, _)) = self.sel_range() {
                    self.cursor = s0;
                    self.anchor = None;
                } else {
                    self.cursor = self.prev_char_boundary(self.cursor);
                }
                cx.notify();
            }
            "right" => {
                if shift {
                    self.anchor = self.anchor.or(Some(self.cursor));
                    self.cursor = self.next_char_boundary(self.cursor);
                } else if let Some((_, s1)) = self.sel_range() {
                    self.cursor = s1;
                    self.anchor = None;
                } else {
                    self.cursor = self.next_char_boundary(self.cursor);
                }
                cx.notify();
            }
            "home" => {
                let target = if self.multiline {
                    self.value[..self.cursor]
                        .rfind('\n')
                        .map(|i| i + 1)
                        .unwrap_or(0)
                } else {
                    0
                };
                if shift {
                    self.anchor = self.anchor.or(Some(self.cursor));
                } else {
                    self.anchor = None;
                }
                self.cursor = target;
                cx.notify();
            }
            "end" => {
                let target = if self.multiline {
                    self.value[self.cursor..]
                        .find('\n')
                        .map(|i| self.cursor + i)
                        .unwrap_or(self.value.len())
                } else {
                    self.value.len()
                };
                if shift {
                    self.anchor = self.anchor.or(Some(self.cursor));
                } else {
                    self.anchor = None;
                }
                self.cursor = target;
                cx.notify();
            }
            "enter" => {
                if self.multiline {
                    self.delete_selection();
                    self.value.insert(self.cursor, '\n');
                    self.cursor += 1;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else {
                    cx.emit(TextInputEvent::Submitted(self.value.clone()));
                }
            }
            "tab" if self.multiline => {
                self.delete_selection();
                self.value.insert_str(self.cursor, "  ");
                self.cursor += 2;
                cx.emit(TextInputEvent::Changed(self.value.clone()));
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ks.key_char {
                    if !ch.is_empty() && !ch.chars().all(|c| c.is_control()) {
                        self.delete_selection();
                        self.value.insert_str(self.cursor, ch);
                        self.cursor += ch.len();
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                } else if ks.key == "space" {
                    self.delete_selection();
                    self.value.insert(self.cursor, ' ');
                    self.cursor += 1;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let focused = self.focus.is_focused(window);
        if focused && !self.was_focused {
            self.was_focused = true;
            self.reset_blink(cx);
        } else if !focused && self.was_focused {
            self.was_focused = false;
            self.cursor_visible = false;
            self.blink_task = None;
        }
        let is_empty = self.value.is_empty();
        let sel = self.sel_range();
        let sel_bg: Hsla = if p.is_dark {
            rgba(0x3b82f670).into()
        } else {
            rgba(0x2563eb3d).into()
        };
        let caret_h = if self.monospace { 14.5 } else { 15.5 };
        let caret_vis = focused && self.cursor_visible && sel.is_none();
        let make_caret = |vis: bool| {
            div()
                .w(px(1.5))
                .h(px(caret_h))
                .rounded(px(1.))
                .flex_shrink_0()
                .bg(if vis { p.accent } else { rgba(0x00000000).into() })
        };
        let bounds_ref = Rc::clone(&self.bounds_left);
        let bounds_tracker = canvas(
            move |bounds, _w, _cx| {
                bounds_ref.set(f32::from(bounds.origin.x));
            },
            |_b, _, _w, _cx| {},
        )
        .absolute()
        .inset_0();

        let mut el = div()
            .id("neo-text-input")
            .relative()
            .track_focus(&self.focus)
            .key_context("TextInput")
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus);
                    this.was_focused = true;
                    this.reset_blink(cx);
                    if !this.multiline {
                        let rel_x = f32::from(ev.position.x) - this.bounds_left.get() - 11.0;
                        let idx = byte_index_for_x(&this.value, rel_x, this.monospace, this.password);
                        if ev.click_count >= 3 {
                            this.anchor = Some(0);
                            this.cursor = this.value.len();
                            this.dragging = false;
                        } else if ev.click_count == 2 {
                            if !this.value.chars().any(|c| c.is_whitespace()) {
                                this.anchor = Some(0);
                                this.cursor = this.value.len();
                            } else {
                                let (ws, we) = word_bounds_at(&this.value, idx);
                                this.anchor = Some(ws);
                                this.cursor = we;
                            }
                            this.dragging = false;
                        } else if ev.modifiers.shift {
                            this.anchor = this.anchor.or(Some(this.cursor));
                            this.cursor = idx;
                            this.dragging = false;
                        } else {
                            this.cursor = idx;
                            this.anchor = Some(idx);
                            this.dragging = true;
                        }
                    } else if ev.click_count >= 2 && !this.value.is_empty() {
                        this.anchor = Some(0);
                        this.cursor = this.value.len();
                        this.dragging = false;
                    } else {
                        this.anchor = None;
                        this.dragging = false;
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                if this.dragging && ev.pressed_button == Some(MouseButton::Left) && !this.multiline {
                    let rel_x = f32::from(ev.position.x) - this.bounds_left.get() - 11.0;
                    let idx = byte_index_for_x(&this.value, rel_x, this.monospace, this.password);
                    if idx != this.cursor {
                        this.cursor = idx;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, cx| {
                    if this.dragging {
                        this.dragging = false;
                        if this.anchor == Some(this.cursor) {
                            this.anchor = None;
                        }
                        cx.notify();
                    }
                }),
            )
            .w_full()
            .px(px(11.))
            .py(px(if self.multiline { 9. } else { 7. }))
            .rounded(px(8.))
            .bg(p.input_bg)
            .border_1()
            .border_color(if focused { p.accent } else { p.border })
            .when(focused, |s| s.shadow_sm())
            .text_size(px(if self.monospace { 12. } else { 13. }))
            .text_color(if is_empty { p.muted } else { p.text })
            .cursor_text()
            .child(bounds_tracker);

        if self.monospace {
            el = el.font_family("JetBrains Mono");
        } else {
            el = el.font_family("Inter");
        }

        if let Some(mh) = self.max_height_px {
            let mut body = div().w_full().flex().flex_col();
            if is_empty {
                let row = div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .when(focused, |r| r.child(make_caret(caret_vis)))
                    .child(
                        div()
                            .text_color(p.muted)
                            .child(SharedString::from(self.placeholder.clone())),
                    );
                body = body.child(row);
            } else if let Some((s0, s1)) = sel {
                let mut offset = 0usize;
                for raw_line in self.value.split('\n') {
                    let line_start = offset;
                    let line_end = offset + raw_line.len();
                    offset = line_end + 1;
                    let ov0 = s0.max(line_start);
                    let ov1 = s1.min(line_end);
                    if ov0 < ov1 {
                        let a = &raw_line[..(ov0 - line_start)];
                        let mid = &raw_line[(ov0 - line_start)..(ov1 - line_start)];
                        let b = &raw_line[(ov1 - line_start)..];
                        let mut row = div().min_h(px(caret_h)).flex().items_center();
                        if !a.is_empty() {
                            row = row.child(SharedString::from(a.to_string()));
                        }
                        row = row.child(
                            div()
                                .bg(sel_bg)
                                .rounded(px(2.))
                                .text_color(p.text)
                                .child(SharedString::from(mid.to_string())),
                        );
                        if !b.is_empty() {
                            row = row.child(SharedString::from(b.to_string()));
                        }
                        body = body.child(row);
                    } else {
                        body = body.child(
                            div()
                                .min_h(px(caret_h))
                                .child(SharedString::from(if raw_line.is_empty() {
                                    " ".to_string()
                                } else {
                                    raw_line.to_string()
                                })),
                        );
                    }
                }
            } else {
                let (before_lines, cur_before, cur_after, after_lines) =
                    split_multiline_cursor(&self.value, self.cursor);
                for line in before_lines {
                    body = body.child(
                        div()
                            .min_h(px(caret_h))
                            .child(SharedString::from(if line.is_empty() {
                                " ".to_string()
                            } else {
                                line
                            })),
                    );
                }
                let mut active_row = div().min_h(px(caret_h)).flex().items_center();
                if !cur_before.is_empty() {
                    active_row = active_row.child(SharedString::from(cur_before));
                }
                if focused {
                    active_row = active_row.child(make_caret(caret_vis));
                }
                if !cur_after.is_empty() {
                    active_row = active_row.child(SharedString::from(cur_after));
                }
                body = body.child(active_row);
                for line in after_lines {
                    body = body.child(
                        div()
                            .min_h(px(caret_h))
                            .child(SharedString::from(if line.is_empty() {
                                " ".to_string()
                            } else {
                                line
                            })),
                    );
                }
            }
            el = el
                .min_h(px(mh.min(180.)))
                .max_h(px(mh))
                .overflow_y_scroll()
                .child(body);
        } else {
            let content = if is_empty {
                div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .when(focused, |r| r.child(make_caret(caret_vis)))
                    .child(
                        div()
                            .text_color(p.muted)
                            .child(SharedString::from(self.placeholder.clone())),
                    )
            } else if let Some((s0, s1)) = sel {
                let (before, selected, after) = if self.password {
                    let c0 = self.value[..s0].chars().count();
                    let c1 = self.value[..s1].chars().count();
                    let total = self.value.chars().count();
                    let mk = |n: usize| std::iter::repeat('•').take(n).collect::<String>();
                    (mk(c0), mk(c1 - c0), mk(total.saturating_sub(c1)))
                } else {
                    (
                        self.value[..s0].to_string(),
                        self.value[s0..s1].to_string(),
                        self.value[s1..].to_string(),
                    )
                };
                let mut row = div().flex().items_center().whitespace_nowrap();
                if !before.is_empty() {
                    row = row.child(SharedString::from(before));
                }
                row = row.child(
                    div()
                        .bg(sel_bg)
                        .rounded(px(2.5))
                        .text_color(p.text)
                        .child(SharedString::from(selected)),
                );
                if !after.is_empty() {
                    row = row.child(SharedString::from(after));
                }
                row
            } else {
                let source = if self.password {
                    let chars_before = self.value[..self.cursor.min(self.value.len())].chars().count();
                    let total_chars = self.value.chars().count();
                    let masked: String = std::iter::repeat('•').take(total_chars).collect();
                    let split_byte = chars_before * '•'.len_utf8();
                    let (b, a) = masked.split_at(split_byte.min(masked.len()));
                    (b.to_string(), a.to_string())
                } else {
                    let mut c = self.cursor.min(self.value.len());
                    while c > 0 && !self.value.is_char_boundary(c) {
                        c -= 1;
                    }
                    (self.value[..c].to_string(), self.value[c..].to_string())
                };
                let mut row = div().flex().items_center().whitespace_nowrap();
                if !source.0.is_empty() {
                    row = row.child(SharedString::from(source.0));
                }
                if focused {
                    row = row.child(make_caret(caret_vis));
                }
                if !source.1.is_empty() {
                    row = row.child(SharedString::from(source.1));
                }
                row
            };
            el = el.overflow_hidden().whitespace_nowrap().child(content);
        }

        el
    }
}

fn char_advance_px(ch: char, monospace: bool, password: bool) -> f32 {
    if monospace || password {
        7.2
    } else if "ilIj1!.,:;'| ".contains(ch) {
        3.9
    } else if "mwMW@#%".contains(ch) {
        10.2
    } else if ch.is_ascii_uppercase() {
        8.2
    } else {
        6.9
    }
}

/// Estimates nearest UTF-8 byte index for a horizontal click offset inside a single-line input.
pub fn byte_index_for_x(text: &str, rel_x: f32, monospace: bool, password: bool) -> usize {
    if rel_x <= 0.0 || text.is_empty() {
        return 0;
    }
    let mut acc = 0.0f32;
    for (byte_idx, ch) in text.char_indices() {
        let w = char_advance_px(ch, monospace, password);
        if rel_x < acc + w * 0.5 {
            return byte_idx;
        }
        acc += w;
    }
    text.len()
}

/// Returns `(start, end)` UTF-8 byte range of the word surrounding `idx`.
pub fn word_bounds_at(text: &str, idx: usize) -> (usize, usize) {
    if text.is_empty() {
        return (0, 0);
    }
    let mut c = idx.min(text.len());
    while c > 0 && !text.is_char_boundary(c) {
        c -= 1;
    }
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '.';
    let mut start = c;
    for (bi, ch) in text[..c].char_indices().rev() {
        if is_word(ch) {
            start = bi;
        } else {
            break;
        }
    }
    let mut end = c;
    for (bi, ch) in text[c..].char_indices() {
        if is_word(ch) {
            end = c + bi + ch.len_utf8();
        } else {
            break;
        }
    }
    (start, end)
}

pub fn split_multiline_cursor(text: &str, cursor: usize) -> (Vec<String>, String, String, Vec<String>) {
    let mut c = cursor.min(text.len());
    while c > 0 && !text.is_char_boundary(c) {
        c -= 1;
    }
    let before_all = &text[..c];
    let after_all = &text[c..];

    let mut before_parts: Vec<&str> = before_all.split('\n').collect();
    let cur_before = before_parts.pop().unwrap_or("").to_string();
    let before_lines = before_parts.into_iter().map(|s| s.to_string()).collect();

    let mut after_parts: Vec<&str> = after_all.split('\n').collect();
    let cur_after = if after_parts.is_empty() {
        String::new()
    } else {
        after_parts.remove(0).to_string()
    };
    let after_lines = after_parts.into_iter().map(|s| s.to_string()).collect();

    (before_lines, cur_before, cur_after, after_lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_multiline_cursor_cleanly_including_utf8() {
        let (bl, cb, ca, al) = split_multiline_cursor("hello", 2);
        assert!(bl.is_empty());
        assert_eq!(cb, "he");
        assert_eq!(ca, "llo");
        assert!(al.is_empty());

        let (bl, cb, ca, al) = split_multiline_cursor("line1\nخط دو\nline3", "line1\nخط".len());
        assert_eq!(bl, vec!["line1"]);
        assert_eq!(cb, "خط");
        assert_eq!(ca, " دو");
        assert_eq!(al, vec!["line3"]);

        // Non-boundary index inside multi-byte Persian char clamps safely without panicking
        let mid = "خط".len() - 1;
        let (_bl, cb, ca, _al) = split_multiline_cursor("خط", mid);
        assert_eq!(format!("{cb}{ca}"), "خط");
    }

    #[test]
    fn maps_click_x_and_word_bounds_safely() {
        assert_eq!(byte_index_for_x("abcdef", -5.0, true, false), 0);
        assert_eq!(byte_index_for_x("abcdef", 15.0, true, false), 2);
        assert_eq!(byte_index_for_x("abcdef", 500.0, true, false), 6);

        let sample = "alpha my_db-1 omega";
        let (s0, s1) = word_bounds_at(sample, 9);
        assert_eq!(&sample[s0..s1], "my_db-1");

        let persian = "نام دیتا";
        let (ps0, ps1) = word_bounds_at(persian, 1);
        assert_eq!(&persian[ps0..ps1], "نام");
    }
}
