//! Pagina «Tocco»: i contenitori che si trascinano col dito o col mouse, ognuno con il suo controllo equivalente.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct ToccoPage {
    page: usize,
    sheet: bool,
    refreshing: bool,
    last: SharedString,
}

impl ToccoPage {
    pub fn new() -> Self {
        Self { page: 0, sheet: false, refreshing: false, last: "nessuna azione".into() }
    }
}

fn riquadro(title: &'static str, note: &'static str, body: impl IntoElement) -> Card {
    Card::new().child(SectionHeader::new(title)).child(Text::caption(note).ink(Ink::Fg3)).child(div().h(px(280.)).pt_3().child(body))
}

impl Render for ToccoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vista = cx.entity();
        let azione = |nome: &'static str| {
            let vista = vista.clone();
            move |_: &mut Window, cx: &mut App| {
                vista.update(cx, |v, cx| {
                    v.last = nome.into();
                    cx.notify();
                })
            }
        };
        let pagine = PageView::new("tocco-pagine", 3, self.page, |i, _, _| div().size_full().flex().items_center().justify_center().child(Text::h2(format!("Pagina {}", i + 1)))).on_change({
            let vista = vista.clone();
            move |i, _, cx| {
                vista.update(cx, |v, cx| {
                    v.page = i;
                    cx.notify();
                })
            }
        });
        let righe = div()
            .flex()
            .flex_col()
            .gap_2()
            .children((0..3_u32).map(|i| {
                SwipeRow::new(("tocco-riga", i), ListRow::new(("tocco-voce", i), format!("Voce {}", i + 1)).detail("trascina di lato"))
                    .leading([SwipeAction::new("Fissa", IconName::Pin).on_click(azione("fissata"))])
                    .trailing([SwipeAction::new("Archivia", IconName::Archive).on_click(azione("archiviata")), SwipeAction::new("Elimina", IconName::X).danger().on_click(azione("eliminata"))])
            }))
            .child(Text::caption(self.last.clone()).ink(Ink::Fg3));
        let aggiorna = PullToRefresh::new("tocco-aggiorna", self.refreshing)
            .title("Elenco")
            .on_refresh({
                let vista = vista.clone();
                move |_, cx| {
                    vista.update(cx, |v, cx| {
                        v.refreshing = true;
                        cx.notify();
                        // Un aggiornamento finto, lungo quanto un toast.
                        let wait = Kosmos::get(cx).theme.motion.toast;
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(wait).await;
                            this.update(cx, |v, cx| {
                                v.refreshing = false;
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    })
                }
            })
            .children((0..12_u32).map(|i| ListRow::new(("tocco-elenco", i), format!("Riga {}", i + 1))));
        let apri = Button::new("tocco-apri", "Apri il foglio").on_click(cx.listener(|v, _, _, cx| {
            v.sheet = true;
            cx.notify();
        }));
        let foglio = BottomSheet::new("tocco-foglio", "Foglio dal basso")
            .stops([0.5, 1.])
            .open(self.sheet)
            .on_open_change(move |open, _, cx| {
                vista.update(cx, |v, cx| {
                    v.sheet = open;
                    cx.notify();
                })
            })
            .body(div().flex().flex_col().gap_2().children((0..20_u32).map(|i| ListRow::new(("tocco-foglio-riga", i), format!("Riga {}", i + 1)))));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Grid::new("tocco-grid")
                    .cell(Col::new(riquadro("Pagine", "una per gesto, o dai segni in basso", pagine)).span(12).xl(6))
                    .cell(Col::new(riquadro("Righe con azioni", "da un lato e dall'altro, o dal bottone in fondo", righe)).span(12).xl(6))
                    .cell(Col::new(riquadro("Tirare per aggiornare", "in cima all'elenco, o dal bottone", aggiorna)).span(12).xl(6))
                    .cell(Col::new(riquadro("Foglio dal basso", "due arresti; si chiude tirandolo giù", apri)).span(12).xl(6)),
            )
            .child(foglio)
    }
}
