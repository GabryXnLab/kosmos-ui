//! Pagina «Formule» della vetrina (T-13): `MathField` a riposo, con fuoco, vuoto, in errore e disabilitato, Con il fuoco il campo
//! diventa bersaglio del dock della tastiera a schermo, in fondo alla pagina. `KOSMOS_FORMULA_FOCUS=n` dà il fuoco al campo n (per le catture).

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::math_edit::{AutoCommand, Doc, Insert, MathField, MathFieldState, MathSyntax, Node, Row, ShapeKind, Wrap};
use kosmos::*;

use super::tastiera::demo_tabs;

struct Demo(Vec<AutoCommand>);

impl Demo {
    fn shared() -> Rc<dyn MathSyntax> {
        let shape = |word, kind| AutoCommand { word, insert: Insert::Shape { kind, wrap: Wrap::None } };
        Rc::new(Demo(vec![
            shape("sqrt", ShapeKind::Root { indexed: false }),
            shape("int", ShapeKind::Big { glyph: '∫', binder: true, differential: true }),
            shape("sum", ShapeKind::Big { glyph: 'Σ', binder: true, differential: false }),
            shape("lim", ShapeKind::Under { label: "lim".into() }),
            AutoCommand { word: "pi", insert: Insert::Text("π".into()) },
        ]))
    }
}

impl MathSyntax for Demo {
    fn to_text(&self, row: &Row) -> String {
        Doc::from_row(row.clone()).debug_string().replace('▮', "")
    }
    fn from_text(&self, text: &str) -> Row {
        Row(text.chars().map(Node::Char).collect())
    }
    fn auto_commands(&self) -> &[AutoCommand] {
        &self.0
    }
    fn allows(&self, _: &ShapeKind) -> bool {
        true
    }
}

/// Scrive come l'utente; `\t` passa al buco seguente.
fn feed(state: &Entity<MathFieldState>, script: &str, cx: &mut Context<FormulePage>) {
    for part in script.split_inclusive('\t') {
        let (text, tab) = part.strip_suffix('\t').map_or((part, false), |t| (t, true));
        state.update(cx, |s, cx| {
            s.type_text(text, cx);
            if tab {
                s.next_slot(cx);
            }
        });
    }
}

pub struct FormulePage {
    fields: Vec<(&'static str, Entity<MathFieldState>)>,
    tab: usize,
    open: bool,
    /// Campo che riceve il fuoco al primo disegno (il costruttore non basta: i costruttori delle altre pagine lo rubano).
    focus_at: Option<usize>,
}

impl FormulePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mk = |cx: &mut Context<Self>, window: &mut Window, label: &str| {
            let hint = (label == "Vuoto").then_some("Scrivi una formula…");
            cx.new(|cx| {
                let state = MathFieldState::new(Demo::shared(), window, cx);
                if let Some(h) = hint { state.placeholder(h) } else { state }
            })
        };
        let scripts = [
            ("Frazione, radice, potenza", "f(x)=x^2\t+1/2x\t-sqrt"),
            ("Integrale e somma", "F=int0\t1\tx^2\t+sum"),
            ("Limite e parentesi", "lim"),
            ("Vuoto", ""),
            ("In errore", "x+"),
            ("Disabilitato", "a^2\t+b^2\t=c^2"),
        ];
        let fields: Vec<_> = scripts.iter().map(|(l, _)| (*l, mk(cx, window, l))).collect();
        for ((_, s), (_, f)) in scripts.iter().zip(&fields) {
            feed(f, s, cx);
        }
        feed(&fields[0].1, "x\t\t", cx);
        feed(&fields[1].1, "", cx);
        feed(&fields[2].1, "x→0\t(1+1/x", cx);
        let focus = std::env::var("KOSMOS_FORMULA_FOCUS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        Self { fields, focus_at: Some(focus), tab: 0, open: std::env::var("KOSMOS_KB_CLOSED").is_err() }
    }
}

impl Render for FormulePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(i) = self.focus_at.take() {
            self.fields[i].1.update(cx, |s, cx| s.focus(window, cx));
        }
        let p = *Kosmos::get(cx).palette();
        let page = cx.entity();
        let dock = KeyboardDock::new("formule-dock", demo_tabs(false), self.tab)
            .bare()
            .on_select({
                let page = page.clone();
                move |i, _, cx| page.update(cx, |t, cx| { t.tab = i; cx.notify(); })
            })
            .on_close({
                let page = page.clone();
                move |_, cx| page.update(cx, |t, cx| { t.open = false; cx.notify(); })
            })
            .on_submit(|_, _| {});
        let reopen = Button::new("formule-dock-open", "Tastiera").icon(IconName::Keyboard).on_click(move |_, _, cx| page.update(cx, |t, cx| { t.open = true; cx.notify(); }));
        let row = |label: &'static str, field: MathField| div().flex().items_center().gap_2().child(div().w(px(190.)).flex_none().text_color(p.fg2).child(label)).child(field);
        let f = |i: usize| MathField::new(&self.fields[i].1);
        div().flex().flex_col().gap_4().max_w(px(760.)).child(
            Card::new().fill().child(SectionHeader::new("Campo formula")).child(
                div()
                    .pt_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(row(self.fields[0].0, f(0).math_keyboard(true)))
                    .child(row(self.fields[1].0, f(1).math_keyboard(true)))
                    .child(row(self.fields[2].0, f(2).math_keyboard(true)))
                    .child(row(self.fields[3].0, f(3)))
                    .child(row(self.fields[4].0, f(4).invalid(true)))
                    .child(row(self.fields[5].0, f(5).disabled(true)))
                    .child(if self.open { dock.into_any_element() } else { reopen.into_any_element() })
            ),
        )
    }
}
