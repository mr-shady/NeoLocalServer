use crate::ui::theme::Palette;
use gpui::{
    div, prelude::*, px, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, SharedString, Window,
};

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
    placeholder: String,
    multiline: bool,
    monospace: bool,
    password: bool,
    max_height_px: Option<f32>,
    palette: Palette,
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
            placeholder: placeholder.into(),
            multiline: false,
            monospace: false,
            password: false,
            max_height_px: None,
            palette,
        }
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
        cx.notify();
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
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;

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
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    return;
                }
                "a" => {
                    self.cursor = self.value.len();
                    cx.notify();
                    return;
                }
                "backspace" => {
                    self.value.clear();
                    self.cursor = 0;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                    return;
                }
                _ => return,
            }
        }

        match ks.key.as_str() {
            "backspace" => {
                if self.cursor > 0 {
                    let prev = self.prev_char_boundary(self.cursor);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "delete" => {
                if self.cursor < self.value.len() {
                    let next = self.next_char_boundary(self.cursor);
                    self.value.drain(self.cursor..next);
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "left" => {
                self.cursor = self.prev_char_boundary(self.cursor);
                cx.notify();
            }
            "right" => {
                self.cursor = self.next_char_boundary(self.cursor);
                cx.notify();
            }
            "home" => {
                if self.multiline {
                    let line_start = self.value[..self.cursor]
                        .rfind('\n')
                        .map(|i| i + 1)
                        .unwrap_or(0);
                    self.cursor = line_start;
                } else {
                    self.cursor = 0;
                }
                cx.notify();
            }
            "end" => {
                if self.multiline {
                    let line_end = self.value[self.cursor..]
                        .find('\n')
                        .map(|i| self.cursor + i)
                        .unwrap_or(self.value.len());
                    self.cursor = line_end;
                } else {
                    self.cursor = self.value.len();
                }
                cx.notify();
            }
            "enter" => {
                if self.multiline {
                    self.value.insert(self.cursor, '\n');
                    self.cursor += 1;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else {
                    cx.emit(TextInputEvent::Submitted(self.value.clone()));
                }
            }
            "tab" if self.multiline => {
                self.value.insert_str(self.cursor, "  ");
                self.cursor += 2;
                cx.emit(TextInputEvent::Changed(self.value.clone()));
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ks.key_char {
                    if !ch.is_empty() && !ch.chars().all(|c| c.is_control()) {
                        self.value.insert_str(self.cursor, ch);
                        self.cursor += ch.len();
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                } else if ks.key == "space" {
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
        let is_empty = self.value.is_empty();

        let displayed = if is_empty {
            self.placeholder.clone()
        } else if self.password {
            let masked: String = self.value.chars().map(|_| '•').collect();
            if focused {
                format!("{masked}│")
            } else {
                masked
            }
        } else if focused {
            let mut s = String::with_capacity(self.value.len() + 3);
            let c = self.cursor.min(self.value.len());
            if self.value.is_char_boundary(c) {
                s.push_str(&self.value[..c]);
                s.push('│');
                s.push_str(&self.value[c..]);
            } else {
                s.push_str(&self.value);
                s.push('│');
            }
            s
        } else {
            self.value.clone()
        };

        let mut el = div()
            .id("neo-text-input")
            .track_focus(&self.focus)
            .key_context("TextInput")
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, window, cx| {
                    window.focus(&this.focus);
                    cx.notify();
                }),
            )
            .w_full()
            .px(px(11.))
            .py(px(if self.multiline { 9. } else { 7. }))
            .rounded(px(8.))
            .bg(p.input_bg)
            .border_1()
            .border_color(if focused { p.accent } else { p.border })
            .text_size(px(if self.monospace { 12. } else { 13. }))
            .text_color(if is_empty { p.muted } else { p.text })
            .cursor_text();

        if self.monospace {
            el = el.font_family("JetBrains Mono");
        } else {
            el = el.font_family("Inter");
        }

        if let Some(mh) = self.max_height_px {
            el = el
                .min_h(px(mh.min(180.)))
                .max_h(px(mh))
                .overflow_y_scroll()
                .child(div().w_full().child(SharedString::from(displayed)));
        } else {
            el = el
                .overflow_hidden()
                .whitespace_nowrap()
                .child(SharedString::from(displayed));
        }

        el
    }
}
