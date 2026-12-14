//! Pagina «Lotto K-23 (a)»: `RangeBar` (intervallo, solo punto, valore assente, fuori scala, toni), `SettingGroup` con
//! `SettingLine` (interruttore, scelta, pulsante; una riga impilata) e `SectionNav` (verticale e a chip, con la selezione in vivo).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct NovitaK23aPage {
    nav: Entity<SectionNav>,
    chips: Entity<SectionNav>,
    last: SharedString,
    reminder: bool,
    theme: usize,
    _subs: Vec<Subscription>,
}

fn voci() -> Vec<SectionItem> {
    vec![
        SectionItem::new("generale", "Generale").icon(IconSource::lucide("sliders-horizontal")),
        SectionItem::new("aspetto", "Aspetto").icon(IconSource::lucide("palette")),
        SectionItem::new("modelli", "Modelli AI e chiavi").icon(IconSource::lucide("cpu")).count("3"),
        SectionItem::new("calendario", "Calendario").icon(IconSource::lucide("calendar-sync")),
        SectionItem::new("dati", "Dati").icon(IconSource::lucide("database")),
    ]
}

impl NovitaK23aPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let nav = cx.new(|_| SectionNav::new("k23-nav", voci()));
        let chips = cx.new(|_| SectionNav::new("k23-chips", voci()).compact_below(px(100_000.)));
        let subs = [&nav, &chips]
            .into_iter()
            .map(|n| {
                cx.subscribe(n, |t, _, e: &SectionSelected, cx| {
                    t.last = format!("Selezionata: {}", e.id).into();
                    cx.notify();
                })
            })
            .collect();
        Self { nav, chips, last: "Nessuna selezione".into(), reminder: true, theme: 0, _subs: subs }
    }
}

fn bar(etichetta: &'static str, b: RangeBar) -> impl IntoElement {
    div().flex().flex_col().gap_1().child(Text::caption(etichetta).ink(Ink::Fg2)).child(b)
}

impl Render for NovitaK23aPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let titolo = |t: &'static str| SectionHeader::new(t);
        let barre = Card::new().child(titolo("RangeBar")).child(
            div()
                .pt_3()
                .flex()
                .flex_col()
                .gap_4()
                .child(bar("Valore con incertezza", RangeBar::new(15., 90.).value(36.).uncertainty(7.).ends("15 min", "90 min")))
                .child(bar("Intervallo low..high, tono Warn", RangeBar::new(0., 7.).value(4.).interval(2.5, 5.5).tone(Tone::Warn).ends("0", "7 g")))
                .child(bar("Intervallo oltre i bordi (tagliato)", RangeBar::new(0., 100.).value(92.).uncertainty(20.).ends("0%", "100%")))
                .child(bar("Incertezza assente: solo punto", RangeBar::new(0., 100.).value(57.).tone(Tone::Ok)))
                .child(bar("Valore assente: traccia vuota", RangeBar::new(0., 100.).ends("0%", "100%"))),
        );
        let this = cx.entity();
        let reminder = self.reminder;
        let gruppo = SettingGroup::new("Generale").subtitle("come ti chiama e quando ti avvisa").lines([
            SettingLine::new("Lingua dell'app").description("Cambia i testi dell'interfaccia, non le tue fonti.").control(Segmented::new("k23-lang", ["Italiano", "English"], self.theme).on_select({
                let this = this.clone();
                move |i, _, cx| this.update(cx, |t, cx| {
                    t.theme = i;
                    cx.notify();
                })
            })),
            SettingLine::new("Promemoria dei ripassi").description("Una notifica quando ci sono carte da ripassare.").control(
                Switch::new("k23-sw", reminder, "Promemoria").on_click(cx.listener(|t, _, _, cx| {
                    t.reminder = !t.reminder;
                    cx.notify();
                })),
            ),
            SettingLine::new("Esporta i dati").description("Riga impilata: il controllo va sotto l'etichetta.").stacked(true).control(Button::new("k23-exp", "Esporta")),
            SettingLine::new("Azzera il profilo").description("Senza descrizione lunga, controllo a destra.").control(Button::new("k23-reset", "Azzera").danger()),
        ]);
        Page::new("Lotto K-23 (a)")
            .headless()
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_4().child(barre).child(gruppo))
                    .child(
                        div()
                            .w(px(300.))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(self.nav.clone())
                            .child(Text::caption(self.last.clone()).ink(Ink::Fg2))
                            .child(Card::new().child(titolo("Chip scorrevoli")).child(div().pt_3().w_full().overflow_hidden().child(self.chips.clone()))),
                    ),
            )
    }
}
