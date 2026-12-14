//! Pagina «Oggetti»: `ObjectList` / `ObjectRow` nella disposizione della vista algebra (pannello da 320 px).
//! Riproduce `docs/mockup/athena-grafici/area.html`: righe, dipendenti, slider, errore con correzione, non definita,
//! gruppo di sola lettura e riga «aggiungi».

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct OggettiPage {
    hidden: [bool; 7],
    selected: usize,
    a: f32,
    collapsed: bool,
    edit: Entity<InputState>,
}

/// Testo di un oggetto nello slot: un qualunque elemento dell'app (qui testo semplice, a una riga con `Field` sotto).
fn expr(text: &'static str, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    div().type_style(k.theme.type_scale.lead, Some(px(15.5))).text_color(k.palette().fg).child(text)
}

fn menu() -> Vec<MenuEntry> {
    vec![
        MenuItemSpec::new("Colore").icon(IconName::Palette).on_click(|_, _| {}).into(),
        MenuItemSpec::new("Tratteggio").icon(IconName::Minus).on_click(|_, _| {}).into(),
        MenuItemSpec::new("Togli").icon(IconName::X).danger().on_click(|_, _| {}).into(),
    ]
}

impl OggettiPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let edit = cx.new(|cx| InputState::new(window, cx).default_value("g(x) = a / (x^2 + 1)"));
        Self { hidden: [false; 7], selected: 4, a: 3., collapsed: false, edit }
    }
}

impl Render for OggettiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let this = cx.entity();
        let row = |i: usize, series: usize| {
            let (t1, t2) = (this.clone(), this.clone());
            ObjectRow::new(("obj", i as u64))
                .series(series)
                .hidden(self.hidden[i])
                .selected(self.selected == i)
                .menu(menu())
                .on_toggle(move |_, _, cx| t1.update(cx, |t, cx| { t.hidden[i] = !t.hidden[i]; cx.notify(); }))
                .on_select(move |_, _, cx| t2.update(cx, |t, cx| { t.selected = i; cx.notify(); }))
        };
        let (t_slider, t_group, t_sel) = (this.clone(), this.clone(), this.clone());
        let list = ObjectList::new("objects")
            .row(row(0, 0).content(expr("f(x) = x³ − a·x", cx)).note("derivabile su ℝ"))
            .row(row(1, 5).content(expr("a = 3", cx)).slider(
                "−5",
                "5",
                ControlledSlider::new("a-slider", self.a).label("Parametro a").range(-5., 5.).step(0.1).on_change(move |v, _, cx| t_slider.update(cx, |t, cx| { t.a = v; cx.notify(); })),
                Some(IconButton::new("a-play", IconName::Play, "Anima").side(Some(px(24.)))),
            ))
            .row(row(2, 1).content(Field::new(&self.edit).label("Definizione")).note("definita su ℝ · massimo g(0) = a"))
            .row(row(3, 0).dependent(true).command("punto_su(f, 2)").content(expr("A = (2, 2)", cx)).exact("esatto"))
            .row(row(4, 2).dependent(true).command("tangente(f, A)").content(expr("t : y = 9x − 16", cx)).exact("esatta").value("f′(2) = 9"))
            .row(
                ObjectRow::new("obj-err")
                    .series(0)
                    .content(expr("k(x) = sin(x²", cx))
                    .error("Pos. 11: manca «)» per chiudere sin(")
                    .fix("Correggi in sin(x²)", |_, _, _| {})
                    .on_dismiss(|_, _, _| {}),
            )
            .row(row(5, 6).content(expr("r : y = 4,2", cx)).note("retta orizzontale"))
            .row(
                ObjectRow::new("obj-undef")
                    .command("P: interseca_vicino(g, r, 0.5)")
                    .value("P = —")
                    .undefined("Non definito: con a = 3 il massimo di g è 3, la retta r non la incontra (serve a ≥ 4,2)."),
            )
            .group(
                ObjectGroup::new("pts", "Punti notevoli · 5")
                    .icon(IconName::Lock)
                    .collapsed(self.collapsed)
                    .on_toggle(move |_, _, cx| t_group.update(cx, |t, cx| { t.collapsed = !t.collapsed; cx.notify(); }))
                    .rows([
                        point_row(20, 4, "M₁ = (−1, 2)", "massimo · f″(−1) = −6 < 0", None, cx),
                        point_row(21, 4, "M₂ = (1, −2)", "minimo · f″(1) = 6 > 0", None, cx),
                        point_row(22, 0, "Z₁ = (−√3, 0)", "", Some("≈ −1,732"), cx),
                        point_row(23, 0, "Z₂ = (0, 0)", "zero in x = 0", None, cx),
                        point_row(24, 0, "Z₃ = (√3, 0)", "", Some("≈ 1,732"), cx),
                    ]),
            )
            .on_add(move |_, _, cx| t_sel.update(cx, |t, cx| { t.selected = 0; cx.notify(); }));
        let panel = div()
            .w(px(320.))
            .h(px(960.))
            .flex_none()
            .rounded(s.r_xl)
            .bg(p.bg)
            .border_1()
            .border_color(p.line)
            .overflow_hidden()
            .child(list);
        div().size_full().p_6().bg(p.desk).child(panel)
    }
}

fn point_row(i: usize, series: usize, text: &'static str, note: &'static str, value: Option<&'static str>, cx: &App) -> ObjectRow {
    let r = ObjectRow::new(("obj", i as u64))
        .series(series)
        .read_only()
        .content(expr_small(text, cx))
        .action(IconButton::new(("pin", i as u64), IconName::Pin, "Mostra il fumetto sul grafico").side(Some(px(24.))));
    let r = if note.is_empty() { r } else { r.note(note) };
    match value {
        Some(v) => r.value(v),
        None => r,
    }
}

fn expr_small(text: &'static str, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    div().type_style(k.theme.type_scale.small, Some(px(13.))).text_color(k.palette().fg).child(text)
}
