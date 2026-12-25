use std::rc::Rc;

use gpui_kit::component::input::{Escape, InputEvent, MoveDown, MoveUp};
use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::TypeStyled;

use super::fuzzy::arrange;
use super::host::with_host;
use crate::{Elevation, Field, IconName, InputState, Kbd, Kosmos, Labels, icon};

actions!(kosmos_overlays, [
    /// Ctrl K: apre la palette registrata con [`on_open_palette`].
    OpenPalette
]);

/// Registra `ctrl-k`. Da chiamare una volta, dopo `install`.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("ctrl-k", OpenPalette, None)]);
}

/// Collega `ctrl-k` alla palette della finestra attiva; `commands` si rilegge a ogni apertura.
pub fn on_open_palette(
    cx: &mut App,
    commands: impl Fn(&App) -> Vec<Command> + 'static,
    on_run: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
) {
    let on_run: RunHandler = Rc::new(on_run);
    cx.on_action(move |_: &OpenPalette, cx| {
        // Senza gestore di finestre (Xvfb) la finestra può non risultare «attiva»: ripiego sulla prima.
        let Some(win) = cx.active_window().or_else(|| cx.windows().first().copied()) else { return };
        let list = commands(cx);
        let on_run = on_run.clone();
        // L'azione arriva mentre la finestra è in aggiornamento: `update` subito fallirebbe in silenzio.
        cx.defer(move |cx| {
            win.update(cx, |_, window, cx| open_palette_with(window, cx, list, on_run)).ok();
        });
    });
}

type QueryProvider = Rc<dyn Fn(&str, &App) -> Vec<Command>>;

struct PaletteQuery(QueryProvider);
impl Global for PaletteQuery {}

/// Registra i comandi che dipendono da ciò che l'utente scrive (es. «Cerca «testo»»). `provider` si richiama a ogni
/// modifica della query, non vuota; le voci compaiono in testa, nell'ordine dato e senza filtro sfocato, e
/// passano allo stesso gestore `run` delle statiche. Vale per ogni palette aperta dopo la registrazione.
pub fn on_palette_query(cx: &mut App, provider: impl Fn(&str, &App) -> Vec<Command> + 'static) {
    cx.set_global(PaletteQuery(Rc::new(provider)));
}

type RunHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Voce della palette. `id` è ciò che riceve il gestore.
#[derive(Clone, Debug)]
pub struct Command {
    pub id: SharedString,
    pub label: SharedString,
    pub group: SharedString,
    pub icon: Option<IconName>,
    pub shortcut: Option<SharedString>,
    pub keywords: Vec<SharedString>,
    pub disabled: bool,
}

impl Command {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, group: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), group: group.into(), icon: None, shortcut: None, keywords: Vec::new(), disabled: false }
    }

    pub fn icon(mut self, name: IconName) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
        self.shortcut = Some(s.into());
        self
    }

    /// Visibile in `fg3` ma non eseguibile.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn keywords<S: Into<SharedString>>(mut self, k: impl IntoIterator<Item = S>) -> Self {
        self.keywords = k.into_iter().map(Into::into).collect();
        self
    }
}

/// Apre la palette nella finestra (serve `overlays::root`). `on_run` riceve l'`id` del comando scelto.
pub fn open_palette(window: &mut Window, cx: &mut App, commands: Vec<Command>, on_run: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
    open_palette_with(window, cx, commands, Rc::new(on_run));
}

fn open_palette_with(window: &mut Window, cx: &mut App, commands: Vec<Command>, on_run: RunHandler) {
    with_host(window, cx, |host, window, cx| {
        if host.palette.is_some() {
            return;
        }
        host.restore_focus = window.focused(cx).map(|h| h.downgrade());
        let query = cx.try_global::<PaletteQuery>().map(|q| q.0.clone());
        let pal = cx.new(|cx| CommandPalette::new(commands, query, on_run, window, cx));
        cx.subscribe_in(&pal, window, |this, _, _: &DismissEvent, window, cx| this.close_palette(window, cx)).detach();
        host.palette_leaving = None;
        host.palette = Some(pal);
        cx.notify();
    });
}

/// La palette (Ctrl K): campo di ricerca, elenco raggruppato, frecce, Invio, Esc.
pub struct CommandPalette {
    commands: Vec<Command>,
    base: usize,
    query: Option<QueryProvider>,
    input: Entity<InputState>,
    shown: Vec<usize>,
    selected: usize,
    on_run: RunHandler,
    scroll: ScrollHandle,
    /// La selezione è cambiata da tastiera o dalla ricerca: il prossimo disegno la porta in vista (la rotella resta libera).
    follow: bool,
    focus: FocusHandle,
    /// Un comando è già partito o la palette è stata chiusa: durante l'uscita si vede ancora e un clic eseguirebbe.
    done: bool,
}

impl EventEmitter<DismissEvent> for CommandPalette {}

impl CommandPalette {
    fn new(commands: Vec<Command>, query: Option<QueryProvider>, on_run: RunHandler, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(Labels::get(cx).palette.placeholder.clone()));
        cx.subscribe_in(&input, window, |this, input, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                let q = input.read(cx).value();
                this.commands.truncate(this.base);
                let dynamic = match &this.query {
                    Some(f) if !q.trim().is_empty() => f(&q, cx),
                    _ => Vec::new(),
                };
                this.commands.extend(dynamic);
                this.shown = arrange(&this.commands, this.base, &q);
                this.selected = 0;
                this.follow = true;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.run_selected(window, cx),
            _ => {}
        })
        .detach();
        input.update(cx, |i, cx| i.focus(window, cx));
        let base = commands.len();
        let shown = arrange(&commands, base, "");
        Self { commands, base, query, input, shown, selected: 0, on_run, scroll: ScrollHandle::new(), follow: true, focus: cx.focus_handle(), done: false }
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.shown.len();
        if n == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(n as isize) as usize;
        self.follow = true;
        cx.notify();
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.done = true;
        cx.emit(DismissEvent);
    }

    fn run_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(&ix) = self.shown.get(self.selected) else { return };
        if self.done || self.commands[ix].disabled {
            return;
        }
        let id = self.commands[ix].id.clone();
        self.dismiss(cx);
        // Dopo la chiusura, che rende il fuoco a chi lo aveva: ciò che il comando apre lo tiene.
        let run = self.on_run.clone();
        window.defer(cx, move |w, cx| run(&id, w, cx));
    }
}

impl Render for CommandPalette {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut selected_child = 0;
        let mut last_group: Option<&SharedString> = None;
        for (pos, &ix) in self.shown.iter().enumerate() {
            let c = &self.commands[ix];
            if last_group != Some(&c.group) {
                last_group = Some(&c.group);
                rows.push(
                    div()
                        .px(sp.s3)
                        .pt(sp.s2)
                        .pb(sp.s1)
                        .type_style(k.theme.type_scale.small, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg3)
                        .child(c.group.clone())
                        .into_any_element(),
                );
            }
            let on = pos == self.selected;
            if on {
                selected_child = rows.len();
            }
            let me = cx.entity();
            let activate: crate::components::OnClick = Box::new(move |_, w, cx| {
                me.update(cx, |t, cx| {
                    t.selected = pos;
                    t.run_selected(w, cx);
                })
            });
            let (icon_el, label, kbd) = (c.icon.map(|n| icon(n).color(if on { p.accent } else { p.fg3 })), c.label.clone(), c.shortcut.clone().map(Kbd::new));
            let disabled = c.disabled;
            rows.push(
                Control::new(("cmd", pos).into(), label.clone(), Role::ListItem)
                    .disabled(disabled)
                    .selected(on)
                    .activate(Some(activate))
                    .build(s.r_md, window, cx, |lv, d| {
                        d.flex()
                            .items_center()
                            .gap(sp.s3)
                            .h(s.control_h)
                            .px(sp.s3)
                            .rounded(s.r_md)
                            .type_style(k.theme.type_scale.body, None)
                            .text_color(if disabled { p.fg3 } else if on { p.fg } else { p.fg2 })
                            // `raised` coincide con `float` nei temi scuri: la selezione si distingue con `hover` e la barra d'accento.
                            .border_l_2()
                            .border_color(if on { p.accent } else { p.float })
                            .bg(if on { p.hover } else { p.hover.opacity(lv.hover) })
                            .children(icon_el)
                            .child(div().flex_1().min_w_0().child(label))
                            .children(kbd)
                    })
                    .into_any_element(),
            );
        }
        if self.shown.is_empty() {
            rows.push(div().p(sp.s4).type_style(k.theme.type_scale.body, None).text_color(p.fg3).child(Labels::get(cx).palette.empty.clone()).into_any_element());
        } else if std::mem::take(&mut self.follow) {
            self.scroll.scroll_to_item(selected_child);
        }
        let hints = Labels::get(cx).palette.clone();
        let hint = |keys: &'static str, what: SharedString| {
            div().flex().items_center().gap(sp.s1_5).child(Kbd::new(keys)).child(what)
        };
        let panel = div()
            .id("palette")
            .key_context("KosmosPalette")
            .occlude()
            .flex()
            .flex_col()
            .w(s.control_h * 14.)
            .max_h(s.control_h * 12.)
            .rounded(s.r_win)
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .shadow(p.shadow(Elevation::Modal, s.card_shadow))
            .text_color(p.fg)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            // L'`Input` lega su/giù/Esc come azioni e le consuma: la key_down del pannello non le vedrebbe mai.
            .capture_action(cx.listener(|t, _: &MoveDown, _, cx| {
                t.step(1, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|t, _: &MoveUp, _, cx| {
                t.step(-1, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|t, _: &Escape, _, cx| {
                t.dismiss(cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|t, ev: &KeyDownEvent, w, cx| match ev.keystroke.key.as_str() {
                "down" => t.step(1, cx),
                "up" => t.step(-1, cx),
                // Col fuoco nel campo Invio arriva già da `PressEnter`.
                "enter" if !t.input.read(cx).focus_handle(cx).is_focused(w) => t.run_selected(w, cx),
                "escape" => t.dismiss(cx),
                _ => {}
            }))
            .child(div().p(sp.s3).child(Field::new(&self.input).label(Labels::get(cx).palette.placeholder.clone()).icon(IconName::Search)))
            .child(div().h_px().bg(p.line))
            .child(crate::inspect::scroll_area(
                div()
                    .id("palette-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .p(sp.s2)
                    .flex()
                    .flex_col()
                    .children(rows),
                "palette-list",
                crate::inspect::ScrollAxis::Y,
                crate::inspect::Extent::Handle(self.scroll.clone()),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s4)
                    .px(sp.s4)
                    .py(sp.s2)
                    .border_t_1()
                    .border_color(p.line)
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg3)
                    .child(hint("↑↓", hints.hint_navigate.clone()))
                    .child(hint("↵", hints.hint_run.clone()))
                    .child(hint("esc", hints.hint_close.clone())),
            );
        let _ = window;
        div()
            .id("palette-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .bg(p.scrim)
            .flex()
            .justify_center()
            .items_start()
            .pt(k.theme.space.s12 * 2.)
            .on_mouse_down(MouseButton::Left, cx.listener(|t, _, _, cx| t.dismiss(cx)))
            .child(panel.focus_trap("kosmos-palette-trap", &self.focus))
    }
}
