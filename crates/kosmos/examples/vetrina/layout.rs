//! Pagina «Layout»: `Grid` a 12 colonne in quattro contenitori a larghezza fissa (420, 580, 780, 1000 px di larghezza utile: sm, md, lg, xl) nella stessa
//! finestra, `Sidebar` e `Switcher` in un contenitore largo e uno stretto, `Cluster` stretto, `Stack`, `Center`; in fondo le
//! primitive di A-02a (`Row`, `Stack`, `Cluster`, `Inset`, `Spacer` con `Spacing`, `Items`, `Justify`).
//! Gli span seguono il contenitore, non la finestra; ogni cella mostra lo span attivo.

use gpui_kit::{Hsla, Styled, div, px};
use kosmos::prelude::*;

pub struct LayoutPage;

/// Bordo e margine interno dei frame: un contenitore di larghezza utile `w` sta in un frame largo `w + FRAME`.
const FRAME: f32 = 18.;

fn blocco(testo: impl Into<SharedString>) -> impl IntoElement {
    Card::new().child(div().h(px(18.)).flex().items_center().child(testo.into()))
}

fn frame(w: f32, r: Pixels, line: Hsla, child: impl IntoElement) -> Div {
    div().w(px(w)).flex_none().p_2().border_1().border_color(line).rounded(r).child(child)
}

/// Cella con lo span attivo `n/12` al breakpoint del contenitore.
fn cella(etichetta: &'static str, span: Span, bp: Breakpoint) -> Col {
    let n = span.at(bp);
    let mut c = Col::new(blocco(format!("{n}/12 · {etichetta}"))).span(span.at(Breakpoint::Base));
    for (b, f) in [(Breakpoint::Sm, Col::sm as fn(Col, u16) -> Col), (Breakpoint::Md, Col::md), (Breakpoint::Lg, Col::lg), (Breakpoint::Xl, Col::xl)] {
        c = f(c, span.at(b));
    }
    c
}

/// 7+5, 8+4 e 3+3+3+3 che stretti diventano pile (`span(12)` + `lg`) e coppie (`span(6)` + `md`).
fn griglia(id: &'static str, bp: Breakpoint) -> Grid {
    let (a, b, c) = (Span::new(12).lg(7), Span::new(12).lg(5), Span::new(6).md(3));
    Grid::new(id)
        .cell(cella("7+5", a, bp))
        .cell(cella("7+5", b, bp))
        .cell(cella("8+4", Span::new(12).lg(8), bp))
        .cell(cella("8+4", Span::new(12).lg(4), bp))
        .cell(cella("3×4", c, bp))
        .cell(cella("3×4", c, bp))
        .cell(cella("3×4", c, bp))
        .cell(cella("3×4", c, bp))
}

/// Le 12 colonne dietro la griglia, in tinta leggera.
fn guide(k: &Kosmos) -> impl IntoElement {
    let s = k.theme.shape;
    let tinta = k.palette().line.opacity(0.35);
    div().absolute().size_full().grid().grid_cols(12).gap(s.gutter).children((0..12).map(move |_| div().bg(tinta).rounded(s.r_xs)))
}

/// Un contenitore che non entra nella finestra non si mostra tagliato: una nota dice di allargarla.
fn contenitore(w: f32, id: &'static str, spazio: f32, cx: &App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let s = k.theme.shape;
    if w + FRAME > spazio {
        return div()
            .child(SectionHeader::new(format!("{w} px: non entra, allarga la finestra (servono {} px)", w + FRAME)).eyebrow("Contenitore"))
            .into_any_element();
    }
    let bp = breakpoint(px(w), &s);
    let (min, nome) = match bp {
        Breakpoint::Base => (0., "base"),
        Breakpoint::Sm => (f32::from(s.bp_sm), "sm"),
        Breakpoint::Md => (f32::from(s.bp_md), "md"),
        Breakpoint::Lg => (f32::from(s.bp_lg), "lg"),
        Breakpoint::Xl => (f32::from(s.bp_xl), "xl"),
    };
    let inner = div().relative().w_full().child(guide(&k)).child(griglia(id, bp));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(SectionHeader::new(format!("{w} px → {nome} (da {min} px)")).eyebrow("Contenitore"))
        .child(frame(w + FRAME, s.r_md, k.palette().line, inner))
        .into_any_element()
}

fn coppia(titolo: &'static str, larga: impl IntoElement, stretta: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(SectionHeader::new(titolo).eyebrow("Primitiva"))
        .child(div().flex().flex_row().flex_wrap().items_start().gap_4().child(larga).child(stretta))
}

/// Primitive di layout (A-02a): ogni esempio dice il metodo e il passo che applica.
fn primitive(r: Pixels, line: Hsla) -> impl IntoElement {
    let pill = |t: &'static str| Pill::new(t);
    let alto = |t: &'static str, n: f32| div().h(px(n)).child(Pill::new(t));
    let riga_items = |a: Items, t: &'static str| frame(300., r, line, Row::new().gap(Spacing::S2).items(a).child(alto(t, 44.)).child(pill("B")).child(pill("C")));
    let passo = |s: Spacing, t: &'static str| Row::new().gap(Spacing::S3).items(Items::Center).child(Pill::new(t).mono(true)).child(Row::new().gap(s).children([pill("▪"), pill("▪")]));
    Stack::new()
        .gap(Spacing::S2)
        .child(SectionHeader::new("Row, Stack, Cluster, Inset, Spacer: passi di Spacing, Items e Justify").eyebrow("Primitive"))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            riga_items(Items::Start, "Items::Start"),
            riga_items(Items::Center, "Items::Center"),
            riga_items(Items::End, "Items::End"),
        ]))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            frame(300., r, line, Row::new().justify(Justify::Between).children([pill("Justify::Between"), pill("B"), pill("C")])),
            frame(300., r, line, Row::new().gap(Spacing::S2).child(pill("Sx")).child(Spacer::new()).child(pill("Spacer → Dx"))),
            frame(300., r, line, Stack::new().gap(Spacing::S1).children([passo(Spacing::S0, "S0"), passo(Spacing::S2, "S2"), passo(Spacing::S4, "S4")])),
        ]))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            frame(300., r, line, Row::new().gap(Spacing::S2).children([
                Card::new().padding(Pixels::ZERO).child(Inset::new().pad(Spacing::S1).child(pill("pad S1"))),
                Card::new().padding(Pixels::ZERO).child(Inset::new().pad_x(Spacing::S6).pad_y(Spacing::S2).child(pill("pad_x S6"))),
            ])),
            frame(300., r, line, Cluster::new().gap(Spacing::S2).children(["Cluster", "gap S2", "va", "a capo", "senza tagli"].map(Pill::new))),
        ]))
}

/// Primitive di layout (A-02b): misure, copertina, strato, scorrimento.
fn primitive_b(r: Pixels, line: Hsla) -> impl IntoElement {
    let pill = |t: &'static str| Pill::new(t);
    let area = |t: &'static str| div().size_full().flex().items_center().justify_center().border_1().border_color(line).rounded(r).child(Pill::new(t));
    let voci = || (1..=10).map(|n| Inset::new().fixed().child(Pill::new(format!("voce {n}"))));
    Stack::new()
        .gap(Spacing::S2)
        .child(SectionHeader::new("Frame, Cover, Layer, Scroll, Reel: misure (Extent), strato e scorrimento").eyebrow("Primitive"))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            Frame::new().w(Extent::Units(40)).h(Spacing::S12).child(area("w 160, h S12")).into_any_element(),
            Frame::new().w(Extent::Units(40)).ratio(2.).child(area("ratio 2")).into_any_element(),
            div().border_1().border_color(line).rounded(r).child(Frame::new().w(Extent::Units(30)).h(Extent::Units(8)).clip().child(Frame::new().w(Extent::Units(60)).fixed().child(pill("clip: il resto è tagliato via")))).into_any_element(),
        ]))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            frame(300., r, line, Frame::new().h(Extent::Units(28)).child(Cover::new().child(pill("Cover: al centro")))),
            frame(300., r, line, Layer::new().h(Extent::Units(28)).child(Row::new().child(pill("Layer")))
                .child(Layer::pin(Pin::TopRight).child(pill("TopRight")))
                .child(Layer::pin(Pin::BottomLeft).child(pill("BottomLeft")))
                .child(Layer::pin(Pin::BottomRight).child(pill("BottomRight")))),
        ]))
        .child(Cluster::new().gap(Spacing::S4).items(Items::Start).children([
            frame(300., r, line, Scroll::new("va-scroll").gap(Spacing::S1).max_h(Extent::Units(26)).children(voci())),
            frame(300., r, line, Reel::new("va-reel").fill_w().gap(Spacing::S2).children(voci())),
        ]))
}

impl Render for LayoutPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (r, line) = (k.theme.shape.r_md, k.palette().line);
        // Finestra meno i margini della pagina e della galleria (rail esclusa).
        let spazio = f32::from(window.viewport_size().width - k.theme.shape.page_pad * 2.) - 48.;
        let sidebar = |id: &'static str| Sidebar::new(id, px(240.)).aside(blocco("aside")).main(blocco("principale"));
        let switcher = |id: &'static str| Switcher::new(id, px(560.)).children([blocco("uno"), blocco("due"), blocco("tre")]);
        let cluster = Cluster::new().children(["Analisi 1", "Fisica 1", "Algebra lineare", "Chimica", "Probabilità"].map(Pill::new));
        Page::new("Layout").eyebrow("Grid, Sidebar, Switcher").subtitle("Gli span seguono la larghezza del contenitore, non della finestra").child(
            Stack::new()
                .child(contenitore(420., "l420", spazio, cx))
                .child(contenitore(580., "l580", spazio, cx))
                .child(contenitore(780., "l780", spazio, cx))
                .child(contenitore(1000., "l1000", spazio, cx))
                .child(coppia("Sidebar (aside 240 px): affiancata a 620 px, sopra a 340 px", frame(620., r, line, sidebar("sb-l")), frame(340., r, line, sidebar("sb-s"))))
                .child(coppia("Switcher (riga da 560 px): riga a 620 px, colonna a 340 px", frame(620., r, line, switcher("sw-l")), frame(340., r, line, switcher("sw-s"))))
                .child(coppia("Cluster (va a capo) e Center (max 560 px)", frame(340., r, line, cluster), div().w_full().max_w(px(720.)).child(frame(720., r, line, Center::new(blocco("centrato")).max_w(px(560.))).max_w_full())))
                .child(primitive(r, line))
                .child(primitive_b(r, line)),
        )
    }
}
