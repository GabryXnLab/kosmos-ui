//! `MathFieldState`: lo stato di un campo formula GPUI. Possiede il `Doc`, il fuoco e la cache del layout; la tastiera
//! fisica, quella a schermo e l'IME entrano qui e arrivano al `Doc`. Il disegno sta in `field_view`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::*;

use super::cursor::{Cursor, Motion};
use super::edit::{AutoCommand, Doc, Insert, Mark, MathSyntax};
use super::layout::{Layout, layout};
use super::model::{Row, ShapeKind};
use super::text_measure::TextMeasure;
use crate::components::KeyAction;

/// Cosa il campo comunica a chi lo possiede.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathFieldEvent {
    /// Il contenuto è cambiato (digitazione, tastiera a schermo, annulla, incolla…), non per `set_text`.
    Changed,
    /// Invio.
    Submit,
    /// Esc.
    Cancel,
    /// Il campo ha perso il fuoco.
    Blur,
}

/// Layout calcolato per un contenuto e una dimensione: si rifà solo se cambia uno dei due.
pub(super) struct Cached {
    rev: u64,
    base: u32,
    ui: &'static str,
    pub layout: Rc<Layout>,
    pub row: Rc<Row>,
}

pub struct MathFieldState {
    syntax: Rc<dyn MathSyntax>,
    placeholder: Option<SharedString>,
    pub(super) doc: Doc,
    pub(super) focus: FocusHandle,
    rev: u64,
    cache: RefCell<Option<Rc<Cached>>>,
    /// Origine della formula nella finestra, scritta dal disegno: serve a tradurre il mouse in posizione del cursore.
    pub(super) origin: Rc<Cell<Point<Pixels>>>,
    /// Pixel scorsi a sinistra quando la formula è più larga del campo (calcolati dal disegno, `scroll`).
    pub(super) scroll: Rc<Cell<f32>>,
    /// Dove è cominciato il trascinamento del mouse, se in corso.
    pub(super) drag_from: Option<Cursor>,
    /// Caratteri in composizione (IME, tasti morti) già scritti nel documento.
    pub(super) marked: usize,
    /// Il documento senza quei caratteri; vale solo finché `marked` non è zero.
    pub(super) before_marked: Option<Mark>,
    _blur: Subscription,
}

impl EventEmitter<MathFieldEvent> for MathFieldState {}

impl Focusable for MathFieldState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl MathFieldState {
    pub fn new(syntax: Rc<dyn MathSyntax>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let blur = cx.on_focus_out(&focus, window, |_, _, _, cx| cx.emit(MathFieldEvent::Blur));
        Self {
            syntax,
            placeholder: None,
            doc: Doc::from_row(Row::default()),
            focus,
            rev: 0,
            cache: RefCell::new(None),
            origin: Rc::new(Cell::new(Point::default())),
            scroll: Rc::new(Cell::new(0.)),
            drag_from: None,
            marked: 0,
            before_marked: None,
            _blur: blur,
        }
    }

    /// Segnaposto attenuato, come `InputState::placeholder`: si vede finché il documento è vuoto, anche col fuoco.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Il segnaposto da disegnare ora: c'è e il documento è vuoto.
    pub fn placeholder_shown(&self) -> Option<&SharedString> {
        self.placeholder.as_ref().filter(|_| self.is_empty())
    }

    pub fn syntax(&self) -> &Rc<dyn MathSyntax> {
        &self.syntax
    }

    pub fn doc(&self) -> &Doc {
        &self.doc
    }

    /// Il contenuto nel testo della sintassi (`MathSyntax::to_text`).
    pub fn text(&self) -> String {
        self.syntax.to_text(self.doc.row())
    }

    pub fn is_empty(&self) -> bool {
        self.doc.row().0.is_empty()
    }

    /// Sostituisce il contenuto da codice (`MathSyntax::from_text`), senza evento `Changed` e azzerando annulla/ripeti.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.doc = Doc::from_row(self.syntax.from_text(text));
        self.marked = 0;
        // La presa del mouse indicava il documento di prima.
        self.drag_from = None;
        self.rev += 1;
        cx.notify();
    }

    /// Posizione del cursore al prossimo buco (come Tab): per riempire una formula da codice dopo `type_text`.
    pub fn next_slot(&mut self, cx: &mut Context<Self>) {
        self.edit_apart(cx, |s| s.doc.move_cursor(Motion::NextSlot, false));
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Le parole automatiche che la sintassi ammette.
    fn auto(&self) -> Vec<AutoCommand> {
        self.syntax.auto_commands().iter().filter(|a| self.allowed(&a.insert)).cloned().collect()
    }

    fn allowed(&self, what: &Insert) -> bool {
        match what {
            Insert::Text(_) => true,
            Insert::Shape { kind, .. } => self.syntax.allows(kind),
        }
    }

    /// La sagoma che un carattere digitato aprirebbe (§3): se la sintassi non la ammette il carattere resta testo.
    fn opens(c: char) -> Option<ShapeKind> {
        Some(match c {
            '/' => ShapeKind::Frac,
            '^' => ShapeKind::Sup,
            '_' => ShapeKind::Sub,
            '(' => ShapeKind::Fence { open: '(', close: ')' },
            '[' => ShapeKind::Fence { open: '[', close: ']' },
            '|' => ShapeKind::Fence { open: '|', close: '|' },
            _ => return None,
        })
    }

    /// Applica `f` al documento, ridisegna e, se il contenuto è cambiato, emette `Changed` e invalida il layout.
    pub(super) fn edit(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Self)) {
        let before = self.doc.row().clone();
        f(self);
        if *self.doc.row() != before {
            self.drag_from = None;
            self.rev += 1;
            cx.emit(MathFieldEvent::Changed);
        }
        cx.notify();
    }

    /// Come [`Self::edit`] per un gesto che non è testo dell'IME: una composizione in sospeso resta scritta com'è,
    /// altrimenti la successiva toglierebbe i nodi arrivati nel frattempo.
    fn edit_apart(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Self)) {
        self.marked = 0;
        self.edit(cx, f);
    }

    /// Un carattere digitato, con le regole del §3.
    /// Digita `text` come l'utente: regole del §3 e parole automatiche della sintassi (emette `Changed`).
    pub fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.edit(cx, |s| {
            s.put_text(text);
        });
    }

    /// Scrive `text` al posto di quello in composizione; quanti nodi ha aggiunto (una parola automatica ne fa uno solo).
    pub(super) fn put_text(&mut self, text: &str) -> usize {
        self.drop_marked();
        self.before_marked = Some(self.doc.mark());
        let auto = self.auto();
        let path = self.doc.cursor.path.clone();
        let start = self.doc.sel_range().map_or(self.doc.cursor.index, |(lo, _)| lo);
        let mut typed = 0;
        for c in text.chars().filter(|c| !c.is_control()) {
            typed += 1;
            match Self::opens(c) {
                Some(k) if !self.syntax.allows(&k) => self.doc.insert(Insert::Text(c.to_string().into())),
                _ => self.doc.type_char(c, &auto),
            }
        }
        if self.doc.cursor.path == path { self.doc.cursor.index.saturating_sub(start) } else { typed }
    }

    /// Un inserimento strutturato (tasto della tastiera a schermo). `false` se la sintassi non ammette la sagoma.
    pub fn insert(&mut self, what: Insert, cx: &mut Context<Self>) -> bool {
        if !self.allowed(&what) {
            return false;
        }
        self.edit_apart(cx, |s| s.doc.insert(what));
        true
    }

    /// Un tasto della tastiera a schermo: l'inserimento strutturato se la sintassi lo ammette, altrimenti il testo del tasto
    /// carattere per carattere. `false` per `Close` e `Submit`, che non toccano il testo.
    pub fn press(&mut self, key: &KeyAction, cx: &mut Context<Self>) -> bool {
        match key {
            KeyAction::Insert { text, structured, .. } => match structured {
                Insert::Shape { .. } if self.allowed(structured) => return self.insert(structured.clone(), cx),
                Insert::Shape { .. } => self.type_text(text, cx),
                Insert::Text(t) => self.type_text(t, cx),
            },
            KeyAction::NextField => self.edit_apart(cx, |s| s.doc.move_cursor(Motion::NextSlot, false)),
            KeyAction::Backspace => self.edit_apart(cx, |s| s.doc.backspace()),
            KeyAction::Left => self.edit_apart(cx, |s| s.doc.move_cursor(Motion::Left, false)),
            KeyAction::Right => self.edit_apart(cx, |s| s.doc.move_cursor(Motion::Right, false)),
            KeyAction::Close | KeyAction::Submit => return false,
        }
        true
    }

    pub(super) fn current(&self) -> Option<Rc<Cached>> {
        self.cache.borrow().clone()
    }

    pub(super) fn laid_out(&self, window: &Window, base: f32, ui: &'static str) -> Rc<Cached> {
        if let Some(c) = self.cache.borrow().as_ref().filter(|c| c.rev == self.rev && c.base == base.to_bits() && c.ui == ui) {
            return c.clone();
        }
        let m = TextMeasure::new(window.text_system(), ui);
        let c = Rc::new(Cached { rev: self.rev, base: base.to_bits(), ui, layout: Rc::new(layout(self.doc.row(), base, &m)), row: Rc::new(self.doc.row().clone()) });
        *self.cache.borrow_mut() = Some(c.clone());
        c
    }

    fn clipboard(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "c" | "x" => {
                if let Some(sel) = self.doc.selection() {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.syntax.to_text(&sel)));
                    if key == "x" {
                        self.edit_apart(cx, |s| s.doc.backspace());
                    }
                }
            }
            _ => {
                if let Some(t) = cx.read_from_clipboard().and_then(|i| i.text()) {
                    let row = self.syntax.from_text(&t);
                    self.edit_apart(cx, |s| s.doc.replace_selection(row));
                }
            }
        }
    }

    /// Frecce, Tab, Backspace, Canc, Home/End, Invio, Esc e le scorciatoie con Ctrl. Il testo digitato non passa da qui:
    /// arriva dall'IME (`replace_text_in_range`), perciò un tasto che produce un carattere non si ferma.
    pub(super) fn key_down(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let (k, m) = (ev.keystroke.key.as_str(), ev.keystroke.modifiers);
        let ctrl = m.control || m.platform;
        let motion = |mo| Some(mo);
        let nav = match k {
            "left" => motion(Motion::Left),
            "right" => motion(Motion::Right),
            "up" => motion(Motion::Up),
            "down" => motion(Motion::Down),
            "home" => motion(Motion::Home),
            "end" => motion(Motion::End),
            "tab" => motion(if m.shift { Motion::PrevSlot } else { Motion::NextSlot }),
            _ => None,
        };
        let handled = if let Some(mo) = nav {
            let extend = m.shift && k != "tab";
            self.edit_apart(cx, |s| s.doc.move_cursor(mo, extend));
            true
        } else if ctrl {
            match k {
                "a" => self.edit_apart(cx, |s| s.doc.select_all()),
                "z" if m.shift => self.edit_apart(cx, |s| {
                    let _ = s.doc.redo();
                }),
                "z" => self.edit_apart(cx, |s| {
                    let _ = s.doc.undo();
                }),
                "y" => self.edit_apart(cx, |s| {
                    let _ = s.doc.redo();
                }),
                "c" | "x" | "v" => self.clipboard(k, cx),
                _ => return,
            }
            true
        } else {
            match k {
                "backspace" => self.edit_apart(cx, |s| s.doc.backspace()),
                "delete" => self.edit_apart(cx, |s| s.doc.delete()),
                "enter" => cx.emit(MathFieldEvent::Submit),
                "escape" => cx.emit(MathFieldEvent::Cancel),
                _ => return,
            }
            true
        };
        if handled {
            cx.stop_propagation();
        }
    }
}
