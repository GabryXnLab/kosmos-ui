//! Pagina «Layout animato» (P-12): Accordion e Collapsible che si aprono in altezza, albero con espansione animata,
//! lista riordinabile (trascinamento o Alt+↑/↓ sulla riga a fuoco). `KOSMOS_REDUCED_MOTION=1`: tutto immediato.
//! `KOSMOS_LAYOUT_OPEN=1` apre tutto. `KOSMOS_MOTION_LOOP=1` apre e chiude, espande e riordina ogni 0,7 s (misura dei fotogrammi, `KOSMOS_FRAME_STATS=1`).

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct LayoutAnimatoPage {
    open: [bool; 3],
    details: bool,
    order: Vec<&'static str>,
    tree: Entity<TreeView>,
    tick: usize,
    board: Vec<(&'static str, Rc<Vec<String>>)>,
}

const COLONNE: [&str; 4] = ["Da fare", "In corso", "In revisione", "Fatto"];

/// Carte della bacheca: 9 di esempio; `KOSMOS_BOARD_N=500` ne mette n ripartite fra le colonne (misura dei fotogrammi).
fn board_cards() -> Vec<(&'static str, Rc<Vec<String>>)> {
    let n = std::env::var("KOSMOS_BOARD_N").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(9);
    let mut cols: Vec<(&'static str, Vec<String>)> = COLONNE.iter().map(|c| (*c, Vec::new())).collect();
    for i in 0..n {
        cols[i * 7 % 4].1.push(format!("Attività {}", i + 1));
    }
    cols.into_iter().map(|(c, v)| (c, Rc::new(v))).collect()
}

const VOCI: [&str; 5] = ["Bozza del capitolo", "Revisione delle figure", "Bibliografia", "Indice analitico", "Invio all'editore"];

fn items() -> Vec<TreeItem> {
    vec![
        TreeItem::new("p", "Progetto").icon(IconName::Folder),
        TreeItem::new("p-a", "Analisi").icon(IconName::Folder).parent("p"),
        TreeItem::new("p-a-1", "Requisiti").icon(IconName::FileText).parent("p-a"),
        TreeItem::new("p-a-2", "Vincoli").icon(IconName::FileText).parent("p-a"),
        TreeItem::new("p-a-3", "Rischi").icon(IconName::FileText).parent("p-a"),
        TreeItem::new("p-b", "Disegno").icon(IconName::Folder).parent("p"),
        TreeItem::new("p-b-1", "Architettura").icon(IconName::FileText).parent("p-b"),
        TreeItem::new("p-b-2", "Interfacce").icon(IconName::FileText).parent("p-b"),
        TreeItem::new("p-c", "Note").icon(IconName::FileText).parent("p"),
        TreeItem::new("q", "Archivio").icon(IconName::Archive),
        TreeItem::new("q-1", "2025").icon(IconName::FileText).parent("q"),
    ]
}

impl LayoutAnimatoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let tree = cx.new(|_| TreeView::new("la-albero").items(items()).expanded(["p".into(), "p-a".into()]).selected(["p-a-2".into()]));
        if std::env::var("KOSMOS_MOTION_LOOP").is_ok_and(|v| v == "1") {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_millis(700)).await;
                    let alive = this.update(cx, |t, cx| t.step(cx));
                    if alive.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // `KOSMOS_BOARD_LOOP=1`: una carta cambia colonna ogni 50 ms (fotogrammi da misurare con 500 carte).
        if std::env::var("KOSMOS_BOARD_LOOP").is_ok_and(|v| v == "1") {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_millis(50)).await;
                    let alive = this.update(cx, |t, cx| {
                        t.tick += 1;
                        let from = t.tick % 4;
                        if !t.board[from].1.is_empty() {
                            let c = Rc::make_mut(&mut t.board[from].1).remove(0);
                            Rc::make_mut(&mut t.board[(from + 1) % 4].1).push(c);
                        }
                        cx.notify();
                    });
                    if alive.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // `KOSMOS_LAYOUT_OPEN=1`: tutto aperto (stato da catturare).
        let all = std::env::var("KOSMOS_LAYOUT_OPEN").is_ok_and(|v| v == "1");
        Self { open: [true, all, all], details: all, order: VOCI.to_vec(), tree, tick: 0, board: board_cards() }
    }

    /// Un passo del giro di misura: fisarmonica, dettagli, albero e riordino a turno.
    fn step(&mut self, cx: &mut Context<Self>) {
        self.tick += 1;
        match self.tick % 4 {
            0 => self.open = [self.open[2], self.open[0], self.open[1]],
            1 => self.details = !self.details,
            2 => {
                let open = self.tick % 8 < 4;
                self.tree.update(cx, |t, cx| if open { t.reveal("p-b-1", cx) } else { t.reveal("p-a-1", cx) });
            }
            _ => {
                let v = self.order.remove(0);
                self.order.push(v);
            }
        }
        cx.notify();
    }
}

fn group(title: &'static str, note: &'static str, body: impl IntoElement) -> Card {
    Card::new()
        .fill()
        .child(SectionHeader::new(title))
        .child(div().flex().flex_col().gap_3().pt_3().child(Text::caption(note).ink(Ink::Fg3)).child(body))
}

impl Render for LayoutAnimatoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let titles = ["Che cosa cambia", "Come si prova", "Limiti noti"];
        let bodies = [
            "Le sezioni si aprono in altezza con Motion::base; un secondo clic a metà corsa torna indietro da dove si trova.",
            "Invio o Spazio sull'intestazione a fuoco; con KOSMOS_REDUCED_MOTION=1 l'apertura è immediata.",
            "Il contenuto chiuso e fermo non si impagina: niente fermate di Tab nascoste.",
        ];
        let mut acc = Accordion::new("la-acc").on_toggle({
            let me = me.clone();
            move |key, open, _, cx| {
                let i: usize = key.parse().unwrap_or(0);
                me.update(cx, |t, cx| {
                    t.open[i] = open;
                    cx.notify();
                });
            }
        });
        for i in 0..3 {
            acc = acc.item(AccordionItem::new(i.to_string(), titles[i], self.open[i]).content(bodies[i]));
        }
        let details = Collapsible::new("la-det", self.details)
            .child(Button::new("la-det-b", if self.details { "Nascondi i dettagli" } else { "Mostra i dettagli" }).variant(ButtonVariant::Secondary).on_click({
                let me = me.clone();
                move |_, _, cx| me.update(cx, |t, cx| {
                    t.details = !t.details;
                    cx.notify();
                })
            }))
            .content(
                div().pt_3().flex().flex_col().gap_2()
                    .child(Text::body("Ultima modifica: oggi alle 10:42"))
                    .child(Text::body("Autore: redazione"))
                    .child(Text::body("Stato: in revisione").ink(Ink::Fg2)),
            );
        let order = self.order.clone();
        let list = ReorderList::new("la-ord")
            .rows(order.iter().enumerate().map(|(i, v)| {
                ReorderRow::new(*v, *v, div().flex().items_center().justify_between().child(Text::body(*v)).child(Text::caption(format!("#{}", i + 1)).ink(Ink::Fg3)))
            }))
            .on_reorder(move |&(a, b), _, cx| me.update(cx, |t, cx| {
                let v = t.order.remove(a);
                t.order.insert(b, v);
                cx.notify();
            }));
        let me = cx.entity();
        let board = Board::new("la-board").over(VeilLevel::Surface)
            .columns(self.board.iter().map(|(titolo, carte)| {
                let (titolo, carte) = (*titolo, Rc::clone(carte));
                BoardColumn::new(titolo, titolo).lazy_cards(carte.len(), move |i| {
                    let c = carte[i].clone();
                    BoardCard::new(c.clone(), c.clone(), div().flex().flex_col().child(Text::body(c)).child(Text::caption("Priorità normale").ink(Ink::Fg3)))
                })
            }))
            // Come se esistesse un'azione solo verso la colonna vicina: le altre rifiutano il drop.
            .accepts(|_, from, col| col.abs_diff(from.col) <= 1)
            .on_move(move |m, _, cx| me.update(cx, |t, cx| {
                let c = Rc::make_mut(&mut t.board[m.from.col].1).remove(m.from.idx);
                Rc::make_mut(&mut t.board[m.to.col].1).insert(m.to.idx, c);
                cx.notify();
            }));
        // `KOSMOS_BOARD_ONLY=1`: solo la bacheca, per misurarne i fotogrammi senza il resto della pagina.
        if std::env::var("KOSMOS_BOARD_ONLY").is_ok_and(|v| v == "1") {
            return div().h(px(380.)).child(board).into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Text::caption("Layout animato: altezze, espansione e riordino seguono i token di movimento e si fermano subito con il movimento ridotto.").ink(Ink::Fg3))
            .child(
                Grid::new("la-grid")
                    .cell(Col::new(group("Accordion", "intestazione con la freccia che ruota, corpo che si apre in altezza", acc)).span(12).xl(6))
                    .cell(Col::new(group("Collapsible", "regione controllata dall'app", details)).span(12).xl(6))
                    .cell(Col::new(group("Albero", "← → o clic sulla freccia: le righe entrano ed escono scorrendo", div().h(px(300.)).rounded(Kosmos::get(cx).theme.shape.r_md).overflow_hidden().child(self.tree.clone()))).span(12).xl(6))
                    .cell(Col::new(group("ReorderList", "trascina una riga, o Alt+↑/↓ sulla riga a fuoco", list)).span(12).xl(6))
                    .cell(Col::new(group("Board", "trascina una carta in un'altra colonna, o Alt+←/→/↑/↓ sulla carta a fuoco", div().h(px(380.)).child(board))).span(12)),
            )
            .into_any_element()
    }
}
