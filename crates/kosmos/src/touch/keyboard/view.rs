//! Vista della tastiera a schermo da tocco: ogni tasto è un'entità in cache (`Entity::cached`), così
//! premere o aggiornare una faccia non ridisegna gli altri tasti.

mod finger_input;
mod popup;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fingers::Fingers;
use popup::AlternatesPopup;

use super::layouts::KeyLayout;
use super::model::{Cap, KeySpec, KeyboardEvent, KeyboardState, LONG_PRESS, Layer, REPEAT_EVERY, ROW_UNITS, Shift, split_row};
use crate::components::interact::Control;
use crate::components::{IconName, TypeStyled, icon, mix};
use crate::inspect::Role;
use crate::touch::MIN_TARGET;
use crate::{Elevation, Kosmos, Labels};

/// Tutto ciò che determina l'aspetto e il comportamento di un singolo tasto.
#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyFace {
    cap: Cap,
    language_name: &'static str,
    has_alternates: bool,
}

impl KeyFace {
    fn from_state(cap: Cap, state: &KeyboardState) -> Self {
        let has_alternates = match cap {
            Cap::Char(c) => !state.alternates(c).is_empty(),
            _ => false,
        };
        Self { cap, language_name: state.layout().name, has_alternates }
    }
}

/// Entità di un singolo tasto, incorporata con [`Entity::cached`] a dimensione definita.
struct KeyView {
    id: ElementId,
    face: KeyFace,
    board: WeakEntity<TouchKeyboard>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    pressed: bool,
    long_pressed: bool,
    timer: Option<Task<()>>,
}

impl KeyView {
    fn new(id: ElementId, face: KeyFace, board: WeakEntity<TouchKeyboard>) -> Self {
        Self { id, face, board, bounds: Rc::new(Cell::new(Bounds::default())), pressed: false, long_pressed: false, timer: None }
    }

    fn key_label(&self, labels: &Labels) -> SharedString {
        let tk = &labels.touch_keyboard;
        match self.face.cap {
            Cap::Gap => SharedString::default(),
            Cap::Char(c) => SharedString::from(c.to_string()),
            Cap::Shift(Shift::Locked) => tk.caps_lock.clone(),
            Cap::Shift(_) => tk.shift.clone(),
            Cap::Backspace => labels.keyboard.backspace.clone(),
            Cap::Enter => labels.keyboard.submit.clone(),
            Cap::Space => format!("{}, {}", tk.space, self.face.language_name).into(),
            Cap::Layer(Layer::Symbols) => tk.symbols.clone(),
            Cap::Layer(Layer::MoreSymbols) => tk.more_symbols.clone(),
            Cap::Layer(Layer::Letters) => tk.letters.clone(),
            Cap::Language => tk.language.clone(),
        }
    }

    fn start_timer(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        match self.face.cap {
            Cap::Backspace => {
                self.timer = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(LONG_PRESS).await;
                    loop {
                        let Ok(board) = this.update(cx, |key, cx| {
                            key.long_pressed = true;
                            cx.notify();
                            key.board.clone()
                        }) else { break };
                        if board.update(cx, |kb, cx| kb.press(Cap::Backspace, cx)).is_err() {
                            break;
                        }
                        cx.background_executor().timer(REPEAT_EVERY).await;
                    }
                }));
            }
            Cap::Char(_) if self.face.has_alternates => {
                self.timer = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(LONG_PRESS).await;
                    let fire = this.update(cx, |key, cx| {
                        key.timer = None;
                        key.long_pressed = true;
                        key.pressed = false;
                        cx.notify();
                        (key.face.cap, key.bounds.get(), key.board.clone())
                    });
                    if let Ok((Cap::Char(c), bounds, board)) = fire {
                        let _ = board.update(cx, |kb, cx| kb.open_alternates(c, bounds, cx));
                    }
                }));
            }
            _ => {}
        }
    }
}

impl Render for KeyView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, ts) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.type_scale);
        let labels = Labels::get(cx).clone();
        let a11y_label = self.key_label(&labels);
        let (cap, pressed, has_alternates, lang_name) = (self.face.cap, self.pressed, self.face.has_alternates, self.face.language_name);
        let selected = matches!(cap, Cap::Shift(Shift::Once | Shift::Locked));
        let tk = labels.touch_keyboard;

        let (base_bg, hover_bg, press_bg, fg, border, primary_like) = match cap {
            Cap::Enter | Cap::Shift(Shift::Locked) => (
                p.primary, p.hover_of(p.primary, p.surface), p.press_of(p.primary, p.surface), p.on_primary,
                if k.high_contrast { p.on_primary } else { transparent_black() }, true,
            ),
            Cap::Shift(Shift::Once) => {
                let soft = p.soft_of(p.accent, p.surface);
                (soft, p.hover_of(soft, p.accent), p.press_of(soft, p.accent), p.accent, p.accent, false)
            }
            Cap::Char(_) | Cap::Space => (
                p.raised, p.hover_of(p.raised, p.fg), p.press_of(p.raised, p.fg), p.fg,
                if k.high_contrast { p.line_strong } else { p.line }, false,
            ),
            _ => (
                p.surface, p.hover_of(p.surface, p.fg), p.press_of(p.surface, p.fg), p.fg2,
                if k.high_contrast { p.line_strong } else { p.line }, false,
            ),
        };

        let on_down = cx.listener(|this, _, w, cx| {
            w.prevent_default();
            this.pressed = true;
            this.long_pressed = false;
            this.start_timer(cx);
            cx.notify();
        });
        let on_up = cx.listener(|this, _, _, cx| {
            this.pressed = false;
            this.timer = None;
            cx.notify();
        });
        let on_up_out = cx.listener(|this, _, _, cx| {
            this.pressed = false;
            this.timer = None;
            cx.notify();
        });
        let on_click = cx.listener(|this, _: &ClickEvent, _, cx| {
            if std::mem::take(&mut this.long_pressed) {
                return;
            }
            let (cap, board) = (this.face.cap, this.board.clone());
            // Differito: `press` rilegge le facce dei tasti, compreso questo che ora è in aggiornamento.
            cx.defer(move |cx| {
                let _ = board.update(cx, |kb, cx| kb.press(cap, cx));
            });
        });

        let bounds_cell = self.bounds.clone();
        let probe = canvas(move |b, _, _| bounds_cell.set(b), |_, _, _, _| {}).absolute().size_full().top_0().left_0();

        let cap_content = match cap {
            Cap::Gap => div().into_any_element(),
            Cap::Char(c) => div().type_style(ts.lead, None).font_weight(FontWeight::MEDIUM).text_color(fg).child(c.to_string()).into_any_element(),
            Cap::Shift(Shift::Locked) => icon(IconName::ArrowBigUpDash).size(s.icon).color(fg).into_any_element(),
            Cap::Shift(_) => icon(IconName::ArrowBigUp).size(s.icon).color(fg).into_any_element(),
            Cap::Backspace => icon(IconName::Delete).size(s.icon).color(fg).into_any_element(),
            Cap::Enter => icon(IconName::CornerDownLeft).size(s.icon).color(fg).into_any_element(),
            Cap::Language => icon(IconName::Globe).size(s.icon).color(fg).into_any_element(),
            Cap::Space => div().truncate().type_style(ts.caption, None).text_color(p.fg2).child(lang_name).into_any_element(),
            Cap::Layer(Layer::Symbols) => div().type_style(ts.small, None).font_weight(FontWeight::MEDIUM).text_color(fg).child(tk.symbols_key).into_any_element(),
            Cap::Layer(Layer::MoreSymbols) => div().type_style(ts.small, None).font_weight(FontWeight::MEDIUM).text_color(fg).child(tk.more_symbols_key).into_any_element(),
            Cap::Layer(Layer::Letters) => div().type_style(ts.small, None).font_weight(FontWeight::MEDIUM).text_color(fg).child(tk.letters_key).into_any_element(),
        };

        let rad = s.r_md;
        Control::new(self.id.clone(), a11y_label, Role::Button)
            .own_press()
            .selected(selected)
            .ring_inside(Pixels::ZERO)
            .ring_color(primary_like.then_some(p.on_primary))
            .activate(Some(Box::new(on_click)))
            .build(rad, window, cx, move |lv, d| {
                let bg = if pressed { press_bg } else { mix(base_bg, hover_bg, lv.hover) };
                // Nessuno spazio morto fra bersagli: il margine visivo sta dentro l'area che si tocca.
                d.relative()
                    .size_full()
                    .p(sp.s0_5)
                    .on_mouse_down(MouseButton::Left, on_down)
                    .on_mouse_up(MouseButton::Left, on_up)
                    .on_mouse_up_out(MouseButton::Left, on_up_out)
                    .child(probe)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size_full()
                            .px(sp.s1)
                            .rounded(rad)
                            .bg(bg)
                            .border_1()
                            .border_color(border)
                            .when(!pressed, |d| d.shadow(p.shadow(Elevation::Card, s.card_shadow)))
                            .when(has_alternates, |d| {
                                d.child(div().absolute().top(sp.s1).right(sp.s1).size(sp.s1).rounded_full().bg(p.fg3))
                            })
                            .child(cap_content),
                    )
            })
    }
}

/// Tastiera a schermo da tocco. Possiede [`KeyboardState`] e una `Entity` per tasto (in cache).
/// Emette [`KeyboardEvent`] tramite [`EventEmitter`].
///
/// Col dito: chi ha i tocchi grezzi li passa a [`Self::handle_touch`] (più dita, ognuna per sé). Senza, la tastiera usa
/// il trascinamento diretto di GPUI, che **segue un dito solo**: scrivendo con due pollici si perdono tasti.
pub struct TouchKeyboard {
    id: SharedString,
    state: KeyboardState,
    split: bool,
    row_specs: Vec<Vec<KeySpec>>,
    /// Entità dei tasti nell'ordine delle righe (esclusi i `Cap::Gap`).
    keys: Vec<Entity<KeyView>>,
    /// Seconda entità della barra spaziatrice per la metà destra della variante divisa.
    space_right: Option<Entity<KeyView>>,
    popup: Option<AlternatesPopup>,
    fingers: Fingers,
    timers: HashMap<TouchId, Task<()>>,
    /// Qualcuno passa i tocchi grezzi: il ripiego non scrive.
    raw_touch: bool,
    /// Inizio del trascinamento preteso dal ripiego.
    drag_from: Option<Point<Pixels>>,
    /// Osserva l'attivazione della finestra: si aggancia al primo disegno, che è il primo ad averla.
    activation: Option<Subscription>,
}

impl EventEmitter<KeyboardEvent> for TouchKeyboard {}

impl TouchKeyboard {
    /// Crea la tastiera con le lingue in ordine di rotazione (vuoto = italiano).
    pub fn new(languages: impl IntoIterator<Item = &'static KeyLayout>, cx: &mut Context<Self>) -> Self {
        let id: SharedString = format!("touch-kb-{}", cx.entity_id().as_u64()).into();
        let state = KeyboardState::new(languages);
        let mut kb = Self { id, state, split: false, row_specs: Vec::new(), keys: Vec::new(), space_right: None, popup: None, fingers: Fingers::default(), timers: HashMap::new(), raw_touch: false, drag_from: None, activation: None };
        kb.rebuild_keys(cx);
        kb
    }

    /// Variante divisa in due metà ai lati (per tablet in orizzontale).
    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    /// Cambia la disposizione divisa a caldo, riusando tutte le entità dei tasti.
    pub fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
        if self.split != split {
            self.split = split;
            self.popup = None;
            cx.notify();
        }
    }

    /// Abbandona tutti i tocchi in corso senza scrivere nulla: dita, pressioni lunghe, ripetizioni e varianti aperte.
    /// La tastiera lo fa da sé quando sparisce dalla vista o la finestra perde l'attivazione; lo chiama chi stacca la
    /// fonte dei tocchi con un dito giù, perché in quel caso `Cancelled` non arriva.
    pub fn cancel_touches(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.fingers = Fingers::default();
        self.timers.clear();
        self.drag_from = None;
        if self.popup.take().is_some() {
            cx.notify();
        }
        for key in self.keys.iter().chain(self.space_right.as_ref()) {
            key.update(cx, |k, cx| {
                if k.pressed || k.long_pressed || k.timer.is_some() {
                    (k.pressed, k.long_pressed, k.timer) = (false, false, None);
                    cx.notify();
                }
            });
        }
    }

    /// Le due chiamate automatiche di [`Self::cancel_touches`].
    fn watch_interruptions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.activation.is_none() {
            self.activation = Some(cx.observe_window_activation(window, |kb, window, cx| {
                if !window.is_window_active() {
                    kb.cancel_touches(window, cx);
                }
            }));
        }
        // Uno stato d'elemento vive finché la tastiera è disegnata: il suo rilascio è la sparizione dalla vista.
        let board = cx.weak_entity();
        window.use_keyed_state(ElementId::Name(self.id.clone()), cx, |window, cx| {
            cx.on_release_in(window, move |_: &mut (), window, cx| {
                let _ = board.update(cx, |kb, cx| kb.cancel_touches(window, cx));
            })
            .detach();
        });
    }

    pub fn state(&self) -> &KeyboardState {
        &self.state
    }

    fn flat_caps(rows: &[Vec<KeySpec>]) -> Vec<Cap> {
        rows.iter().flatten().filter(|k| k.cap != Cap::Gap).map(|k| k.cap).collect()
    }

    fn rebuild_keys(&mut self, cx: &mut Context<Self>) {
        let board = cx.weak_entity();
        self.row_specs = self.state.rows();
        let caps = Self::flat_caps(&self.row_specs);
        self.keys = caps
            .iter()
            .enumerate()
            .map(|(i, &cap)| {
                let key_id = ElementId::NamedInteger(self.id.clone(), i as u64);
                let face = KeyFace::from_state(cap, &self.state);
                cx.new(|_| KeyView::new(key_id, face, board.clone()))
            })
            .collect();
        self.space_right = caps.contains(&Cap::Space).then(|| {
            let key_id = ElementId::NamedInteger(self.id.clone(), 10_000);
            let face = KeyFace::from_state(Cap::Space, &self.state);
            cx.new(|_| KeyView::new(key_id, face, board))
        });
    }

    fn sync_keys(&mut self, cx: &mut Context<Self>) {
        let new_rows = self.state.rows();
        let new_caps = Self::flat_caps(&new_rows);
        if new_caps.len() != self.keys.len() {
            self.rebuild_keys(cx);
            cx.notify();
            return;
        }
        let layout_changed = self.row_specs.len() != new_rows.len()
            || self.row_specs.iter().zip(&new_rows).any(|(a, b)| a.len() != b.len() || a.iter().zip(b).any(|(x, y)| x.units != y.units || (x.cap == Cap::Gap) != (y.cap == Cap::Gap)));
        self.row_specs = new_rows;
        for (entity, cap) in self.keys.iter().zip(new_caps) {
            let new_face = KeyFace::from_state(cap, &self.state);
            if entity.read(cx).face != new_face {
                entity.update(cx, |key, cx| {
                    key.face = new_face;
                    cx.notify();
                });
            }
        }
        if let Some(space_r) = &self.space_right {
            let new_face = KeyFace::from_state(Cap::Space, &self.state);
            if space_r.read(cx).face != new_face {
                space_r.update(cx, |key, cx| {
                    key.face = new_face;
                    cx.notify();
                });
            }
        }
        if layout_changed {
            cx.notify();
        }
    }

    fn press(&mut self, cap: Cap, cx: &mut Context<Self>) {
        if self.popup.take().is_some() {
            cx.notify();
        }
        let out = self.state.press(cap);
        if let Some(ev) = out.event {
            cx.emit(ev);
        }
        if out.changed {
            self.sync_keys(cx);
        }
    }

    fn render_slot(spec: KeySpec, entity: Option<&Entity<KeyView>>, key_h: Pixels) -> AnyElement {
        let style = StyleRefinement::default().flex_grow(f32::from(spec.units)).flex_shrink(1.).flex_basis(relative(0.)).h(key_h);
        match (spec.cap, entity) {
            (Cap::Gap, _) => div().flex_grow(f32::from(spec.units)).flex_shrink(1.).flex_basis(relative(0.)).h(key_h).into_any_element(),
            (_, Some(ent)) => ent.clone().cached(style).into_any_element(),
            (_, None) => div().into_any_element(),
        }
    }
}

impl Render for TouchKeyboard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.watch_interruptions(window, cx);
        let k = *Kosmos::get(cx);
        let (p, sp) = (*k.palette(), k.theme.space);
        let key_h = MIN_TARGET + sp.s1_5;
        let max_row_w = (MIN_TARGET + sp.s4) * (f32::from(ROW_UNITS) / 2.);
        let half_max_w = max_row_w * 0.5;

        let mut cursor = 0usize;
        let rows: Vec<AnyElement> = self
            .row_specs
            .iter()
            .map(|row| {
                if !self.split {
                    let items: Vec<AnyElement> = row
                        .iter()
                        .map(|&spec| {
                            let ent = (spec.cap != Cap::Gap).then(|| { let e = self.keys.get(cursor); cursor += 1; e }).flatten();
                            Self::render_slot(spec, ent, key_h)
                        })
                        .collect();
                    div().flex().w_full().items_stretch().children(items).into_any_element()
                } else {
                    let (left, right) = split_row(row);
                    let mut left_had_space = false;
                    let left_els: Vec<AnyElement> = left
                        .iter()
                        .map(|&spec| {
                            let ent = (spec.cap != Cap::Gap).then(|| {
                                if spec.cap == Cap::Space { left_had_space = true; }
                                let e = self.keys.get(cursor); cursor += 1; e
                            }).flatten();
                            Self::render_slot(spec, ent, key_h)
                        })
                        .collect();
                    let right_els: Vec<AnyElement> = right
                        .iter()
                        .map(|&spec| {
                            let ent = (spec.cap != Cap::Gap).then(|| {
                                if spec.cap == Cap::Space && left_had_space { self.space_right.as_ref() }
                                else { let e = self.keys.get(cursor); cursor += 1; e }
                            }).flatten();
                            Self::render_slot(spec, ent, key_h)
                        })
                        .collect();
                    div()
                        .flex()
                        .w_full()
                        .items_stretch()
                        .child(div().flex().flex_1().min_w_0().max_w(half_max_w).children(left_els))
                        .child(div().flex_1().min_w(sp.s6))
                        .child(div().flex().flex_1().min_w_0().max_w(half_max_w).children(right_els))
                        .into_any_element()
                }
            })
            .collect();

        let popup = self.popup.as_ref().map(|pop| self.render_popup(pop, window, cx));

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .bg(p.bg)
            .border_t_1()
            .border_color(p.line)
            .px(sp.s1)
            .py(sp.s1_5)
            .child(div().flex().flex_col().w_full().when(!self.split, |d| d.max_w(max_row_w).mx_auto()).children(rows))
            .child(Self::touch_layer(cx))
            .children(popup)
    }
}
