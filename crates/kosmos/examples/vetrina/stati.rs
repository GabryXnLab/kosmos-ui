//! Pagina «Stati» (P-04a): ogni controllo del nucleo d'interazione nei suoi stati, uno per colonna (riposo, hover,
//! pressione, focus, disabilitato, selezionato). Gli stati sono forzati per id (`interact::force_for`), così la pagina
//! si cattura e si rivede senza mouse né tastiera; `KOSMOS_FORCE_STATE` li impone invece a tutta la finestra.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::interact::{ForcedState, force_for};
use kosmos::*;
use kosmos::Text;

pub struct StatiPage;

const COLONNE: [(&str, Option<ForcedState>); 6] = [
    ("riposo", None),
    ("hover", Some(ForcedState::Hover)),
    ("pressione", Some(ForcedState::Press)),
    ("focus", Some(ForcedState::Focus)),
    ("disabilitato", Some(ForcedState::Disabled)),
    ("selezionato", None),
];

/// Nome dei controlli: `Button`, `IconButton`, i sei del lotto P-04b1 e `ListRow`, `Pill`, `NavItem`, `Card` del lotto P-04b2.
const RIGHE: [&str; 15] = ["Primario", "Secondario", "Fantasma", "Pericolo", "Icona", "Interruttore", "Casella", "Segmento", "Chip", "Scheda", "Percorso", "Riga", "Pillola", "Rail", "Carta"];

/// Righe i cui controlli derivano l'id dei figli (`ElementId::NamedInteger(<id>, 0)`): è quello che il nucleo legge
/// per lo stato forzato, e una `Name` non gli è mai uguale.
fn id_forzato(riga: usize, col: usize) -> ElementId {
    match riga {
        7..=10 => ElementId::NamedInteger(id(riga, col), 0),
        _ => id(riga, col).into(),
    }
}

fn id(riga: usize, col: usize) -> SharedString {
    format!("stati-{riga}-{col}").into()
}

impl StatiPage {
    pub fn new() -> Self {
        for r in 0..RIGHE.len() {
            for (c, (_, f)) in COLONNE.iter().enumerate() {
                force_for(id_forzato(r, c), *f);
            }
        }
        Self
    }
}

/// Il controllo della riga `r` nella colonna `c`; `None` dove lo stato non esiste (un `Button` non ha «selezionato»).
fn controllo(r: usize, c: usize) -> Option<AnyElement> {
    let selected = COLONNE[c].0 == "selezionato";
    let b = |v: ButtonVariant| (!selected).then(|| Button::new(id(r, c), "Azione").size(ButtonSize::Sm).variant(v).into_any_element());
    match r {
        0 => b(ButtonVariant::Primary),
        1 => b(ButtonVariant::Secondary),
        2 => b(ButtonVariant::Ghost),
        3 => b(ButtonVariant::Danger),
        4 => Some(IconButton::new(id(r, c), IconName::Settings, "Impostazioni").active(selected).into_any_element()),
        5 => Some(Switch::new(id(r, c), selected, "Interruttore").into_any_element()),
        6 => Some(Checkbox::new(id(r, c), selected, "Casella").into_any_element()),
        // Un solo elemento per cella: «selezionato» è l'indice 0, gli altri stati un indice che non esiste.
        7 => Some(Segmented::new(id(r, c), ["Voce"], if selected { 0 } else { 1 }).into_any_element()),
        8 => Some(ChipGroup::new(id(r, c), ["Filtro"]).selected(selected.then_some("Filtro")).into_any_element()),
        9 => Some(Tabs::new(id(r, c), ["Scheda"], if selected { 0 } else { 1 }).into_any_element()),
        // Forzata è la prima voce (la seconda è la corrente, non attivabile).
        10 => (!selected).then(|| Breadcrumb::new([Crumb::new("a", "Su"), Crumb::new("b", "Qui")]).id(id(r, c)).into_any_element()),
        11 => Some(ListRow::new(id(r, c), "Voce").selected(selected).on_click(|_, _, _| {}).into_any_element()),
        12 => (!selected).then(|| Pill::new("Filtro").id(id(r, c)).on_click(|_, _, _| {}).into_any_element()),
        13 => Some(NavItem::new(id(r, c), IconName::Settings, "Impostazioni").compact(true).active(selected).on_click(|_, _, _| {}).into_any_element()),
        _ => (!selected).then(|| Card::new().id(id(r, c)).padding(px(4.)).on_click(|_, _, _| {}).child(div().w(px(40.)).h(px(16.))).into_any_element()),
    }
}

impl Render for StatiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        // Le sei colonne in due blocchi da tre: affiancati finché entrano, a capo sotto (a 760 px, con il rail, restano
        // ~476 px utili, meno dei ~700 della tavola intera). Controlli `Sm` con etichetta corta, centrati.
        let cella = |d: Div, w: f32, centro: bool| d.flex().flex_none().items_center().when(centro, |d| d.justify_center()).w(px(w)).h(px(48.));
        let blocco = |cols: std::ops::Range<usize>| {
            let testa = div()
                .flex()
                .gap(sp.s1)
                .child(cella(div(), 80., false).child(Text::overline("controllo")))
                .children(COLONNE[cols.clone()].iter().map(|(n, _)| cella(div(), 96., true).child(Text::overline(*n))));
            let righe = RIGHE.iter().enumerate().map(|(r, nome)| {
                div()
                    .flex()
                    .gap(sp.s1)
                    .border_t_1()
                    .border_color(k.palette().line)
                    .child(cella(div(), 80., false).child(Text::caption(*nome)))
                    .children(cols.clone().map(|c| cella(div(), 96., true).child(controllo(r, c).unwrap_or_else(|| Text::caption("—").into_any_element()))))
            });
            div().flex().flex_none().flex_col().child(testa).children(righe)
        };
        let meta = COLONNE.len() / 2;
        div()
            .id("stati")
            .size_full()
            .overflow_y_scroll()
            .p(sp.s4)
            .flex()
            .flex_col()
            .gap(sp.s4)
            .child(Text::new(TextVariant::H2, "Stati dei controlli"))
            .child(Text::caption("Ogni controllo del nucleo d'interazione nei suoi stati, forzati per id: il focus è solo da tastiera e sta fuori dal layout."))
            .child(div().flex().flex_wrap().gap(sp.s4).child(blocco(0..meta)).child(blocco(meta..COLONNE.len())))
    }
}
