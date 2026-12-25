//! Pagina «Tastiera» della vetrina (T-04, T-05): `SymbolKeyboard` con un layout di prova e `KeyboardDock` collegato a tre campi
//! (due con opt-in, uno senza) e a un'area di testo.
//! `KOSMOS_KB_TAB=<n>` apre la scheda n (per le catture).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::math_edit::{ShapeKind, Wrap};
use kosmos::*;

#[path = "tocco_notifiche.rs"]
mod tocco_notifiche;

fn txt(s: &str) -> Key {
    Key::text(s, s)
}

fn var(s: &str) -> Key {
    Key::text(s, s).kind(KeyKind::Variable)
}

fn op(s: &str) -> Key {
    Key::text(s, s).kind(KeyKind::Operator)
}

fn func(name: &str) -> Key {
    Key::text(name, &format!("{name}(▢)"))
}

/// Con `engine` solo `< > ≤ ≥` restano accesi nella scheda delle relazioni, come per un campo del motore.
pub fn demo_tabs(engine: bool) -> Vec<KeyTab> {
    let numbers = KeyTab::new("123", 8, [
        txt("7"), txt("8"), txt("9"), op("÷"), txt("("), txt(")"), var("x"), var("y"),
        txt("4"), txt("5"), txt("6"), op("×"), txt("π"), txt("e"), var("z"), var("t"),
        txt("1"), txt("2"), txt("3"), op("−"), Key::shape("√▢", "sqrt(▢)", ShapeKind::Root { indexed: false }, Wrap::Selection),
        Key::shape("ⁿ√▢", "root(▢, ▢)", ShapeKind::Root { indexed: true }, Wrap::None),
        Key::shape("x▢", "^(▢)", ShapeKind::Sup, Wrap::None),
        Key::shape("▢/▢", "(▢)/(▢)", ShapeKind::Frac, Wrap::LeftTerm),
        txt("0"), txt(","), op("="), op("+"), txt("<"), txt(">"),
        Key::shape("|▢|", "|▢|", ShapeKind::Fence { open: '|', close: '|' }, Wrap::Selection), txt("!"),
    ]);
    let functions = KeyTab::new("f(x)", 8, ["sin", "cos", "tan", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "ln", "log", "exp", "sgn", "max", "min", "mod"].map(func));
    let greek = KeyTab::new("αβγ", 8, "αβγδεθλμνξπρστφωΓΔΘΛΞΠΣΦΨΩ".chars().map(|c| txt(&c.to_string())));
    let rel = KeyTab::new("∈ ⇒", 8, [
        "=", "≠", "≈", "≡", "<", ">", "≤", "≥", "∈", "∉", "⊂", "⊆", "∪", "∩", "∅", "∀", "∃", "¬", "∧", "∨", "⇒", "⇔", "→", "↦",
    ].map(|s| {
        let on = !engine || matches!(s, "<" | ">" | "≤" | "≥");
        txt(s).enabled(on).tooltip_if(!on, "Il parser del motore non lo accetta")
    }));
    let calculus = KeyTab::new("∫ Σ", 4, [
        Key::shape("∫▢dx", "integral(▢, x)", ShapeKind::Big { glyph: '∫', binder: true, differential: true }, Wrap::Selection),
        Key::shape("Σ▢", "sum(▢)", ShapeKind::Big { glyph: 'Σ', binder: true, differential: false }, Wrap::Selection),
        Key::shape("lim▢", "lim(▢, ▢)", ShapeKind::Under { label: "lim".into() }, Wrap::Selection),
        Key::shape("[▢ ▢; ▢ ▢]", "matrix(▢, ▢, ▢, ▢)", ShapeKind::Grid { cols: 2 }, Wrap::None),
    ]);
    vec![numbers, functions, greek, rel, calculus]
}

trait TooltipIf {
    fn tooltip_if(self, cond: bool, tip: &str) -> Self;
}

impl TooltipIf for Key {
    fn tooltip_if(self, cond: bool, tip: &str) -> Self {
        if cond { self.tooltip(tip.to_string()) } else { self }
    }
}

pub struct TastieraPage {
    a: Entity<InputState>,
    b: Entity<InputState>,
    plain: Entity<InputState>,
    tab: usize,
    engine_tab: usize,
    open: bool,
    touch: Entity<tocco_notifiche::ToccoNotifiche>,
}

impl TastieraPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tab = std::env::var("KOSMOS_KB_TAB").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let open = std::env::var("KOSMOS_KB_CLOSED").is_err();
        let a = cx.new(|cx| InputState::new(window, cx).default_value("x^2 - 4 > 0"));
        let b = cx.new(|cx| InputState::new(window, cx).default_value("sin(x)"));
        let plain = cx.new(|cx| InputState::new(window, cx).default_value("Nome del grafico"));
        // il primo campo a fuoco all'apertura: la tastiera ha subito un bersaglio
        a.update(cx, |s, cx| s.focus(window, cx));
        let touch = cx.new(tocco_notifiche::ToccoNotifiche::new);
        Self { a, b, plain, tab, engine_tab: 3, open, touch }
    }
}

impl Render for TastieraPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let p = *Kosmos::get(cx).palette();
        let dock = KeyboardDock::new("kb-dock", demo_tabs(false), self.tab)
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
        // Il tasto tastiera sta dentro il campo e si accende solo su quello che riceve i tasti. Su un altro campo con opt-in
        // il clic sposta il bersaglio lì e lascia il dock aperto; sul campo già bersaglio lo chiude.
        let toggle = |id: &'static str, state: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>| {
            let (page, state) = (page.clone(), state.clone());
            let on = self.open && is_keyboard_target(&state, window, cx);
            KeyboardDock::toggle(id, on, cx).side(Some(px(28.))).on_click(move |_, w, cx| {
                let was_on = is_keyboard_target(&state, w, cx);
                state.update(cx, |s, cx| s.focus(w, cx));
                page.update(cx, |t, cx| { t.open = !(t.open && was_on); cx.notify(); });
            })
        };
        let (ta, tb) = (toggle("kb-toggle-a", &self.a, window, cx), toggle("kb-toggle-b", &self.b, window, cx));
        let row = |label: &'static str, field: Field| div().flex().items_center().gap_2().child(div().w(px(150.)).flex_none().text_color(p.fg2).child(label)).child(field);
        let engine = SymbolKeyboard::new("kb-engine", demo_tabs(true), self.engine_tab).submit(false).on_select({
            let page = page.clone();
            move |i, _, cx| page.update(cx, |t, cx| { t.engine_tab = i; cx.notify(); })
        });
        div()
            .flex()
            .flex_col()
            .gap_4()
            .max_w(px(760.))
            .child(
                Card::new().fill().child(SectionHeader::new("Tastiera collegata ai campi")).child(
                    div()
                        .pt_3()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(row("Funzione (opt-in)", Field::new(&self.a).label("Funzione").math_keyboard(true).trailing(ta)))
                        .child(row("Derivata (opt-in)", Field::new(&self.b).label("Derivata").math_keyboard(true).trailing(tb)))
                        .child(row("Nome (senza opt-in)", Field::new(&self.plain).label("Nome")))
                        .child(div().text_color(p.fg3).child("Il tasto tastiera apre il dock; il dock scrive nell'ultimo campo con opt-in che ha avuto il focus, anche dopo aver cliccato il campo senza opt-in."))
                        .when(self.open, |d| d.child(dock)),
                ),
            )
            .child(Card::new().fill().child(SectionHeader::new("Profilo «motore»: relazioni quasi tutte spente")).child(div().pt_3().child(engine)))
            .child(self.touch.clone())
    }
}
