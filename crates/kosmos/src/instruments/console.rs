//! Console comandi stile «Command Window»: uscita scorrevole, ingresso con prompt, storico a frecce.

use crate::labels::Labels;
use std::collections::VecDeque;

use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::history::History;
use crate::{Field, InputState, Kosmos, ScrollArea, Shape, VeilLevel};

/// Righe conservate di default: le più vecchie si scartano.
pub const DEFAULT_MAX_LINES: usize = 1000;
const HISTORY_CAP: usize = 200;
const DEFAULT_PROMPT: &str = ">>";

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Input(SharedString),
    Output(SharedString),
    Error(SharedString),
    Info(SharedString),
}

impl Line {
    pub fn output(t: impl Into<SharedString>) -> Self {
        Self::Output(t.into())
    }

    pub fn error(t: impl Into<SharedString>) -> Self {
        Self::Error(t.into())
    }

    pub fn info(t: impl Into<SharedString>) -> Self {
        Self::Info(t.into())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConsoleEvent {
    Submit(String),
}

pub struct Console {
    lines: VecDeque<Line>,
    max_lines: usize,
    input: Entity<InputState>,
    history: History,
    scroll: ScrollHandle,
    prompt: SharedString,
    _sub: Subscription,
}

impl EventEmitter<ConsoleEvent> for Console {}

impl Console {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_max_lines(DEFAULT_MAX_LINES, window, cx)
    }

    pub fn with_max_lines(max_lines: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        Self {
            lines: VecDeque::new(),
            max_lines: max_lines.max(1),
            input,
            history: History::new(HISTORY_CAP),
            scroll: ScrollHandle::new(),
            prompt: DEFAULT_PROMPT.into(),
            _sub: sub,
        }
    }

    /// Il prompt davanti all'ingresso e alle righe digitate (default `>>`).
    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.prompt = prompt.into();
        self
    }

    /// Aggiunge una riga in uscita (la risposta dell'app a un `Submit`) e scorre in fondo.
    pub fn push(&mut self, line: Line, cx: &mut Context<Self>) {
        self.lines.push_back(line);
        while self.lines.len() > self.max_lines {
            self.lines.pop_front();
        }
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.lines.clear();
        cx.notify();
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.focus(window, cx));
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().to_string();
        if text.trim().is_empty() {
            return;
        }
        self.history.push(&text);
        self.input.update(cx, |i, cx| i.set_value("", window, cx));
        self.push(Line::Input(text.clone().into()), cx);
        cx.emit(ConsoleEvent::Submit(text));
    }

    fn recall(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.input.read(cx).value();
        let text = if up { self.history.older(&current) } else { self.history.newer() }.map(str::to_string);
        if let Some(t) = text {
            self.input.update(cx, |i, cx| i.set_value(t, window, cx));
        }
    }
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let mono = k.theme.fonts.mono;
        let out = self.lines.iter().map(|l| {
            let (prefix, text, color) = match l {
                Line::Input(t) => (Some(self.prompt.clone()), t, p.fg2),
                Line::Output(t) => (None, t, p.fg),
                Line::Error(t) => (None, t, p.err),
                Line::Info(t) => (None, t, p.fg3),
            };
            div()
                .flex()
                .gap(sp.s2)
                .text_color(color)
                .children(prefix.map(|x| div().flex_none().text_color(p.fg3).child(x)))
                .child(div().flex_1().min_w_0().child(text.clone()))
        });
        div()
            .id("console")
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .rounded(s.r_md)
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .font_family(mono)
            .type_style(k.theme.type_scale.body, None)
            .child(
                ScrollArea::new("console-out")
                    .handle(&self.scroll)
                    .over(VeilLevel::Surface)
                    .corners(Shape::inner(s.r_md, sp.s0_5))
                    .p(sp.s3)
                    .flex()
                    .flex_col()
                    .gap(sp.s0_5)
                    .children(out),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(sp.s2)
                    .p(sp.s2)
                    .border_t_1()
                    .border_color(p.line)
                    .bg(p.raised)
                    .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        let ks = &ev.keystroke;
                        if ks.modifiers.modified() {
                            return;
                        }
                        let up = match ks.key.as_str() {
                            "up" => true,
                            "down" => false,
                            _ => return,
                        };
                        cx.stop_propagation();
                        this.recall(up, window, cx);
                    }))
                    .child(div().flex_none().text_color(p.accent).child(self.prompt.clone()))
                    .child(Field::new(&self.input).label(Labels::get(cx).field.command.clone())),
            )
    }
}
