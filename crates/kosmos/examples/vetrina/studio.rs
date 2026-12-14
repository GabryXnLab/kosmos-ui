//! Pagina «Studio»: i componenti generici della schermata di studio (S-12): tre pannelli comprimibili, lista di fonti con casella
//! «tutti», barra azioni di un messaggio, tessere generatrici e uscite.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct StudioPage {
    left_collapsed: bool,
    right_collapsed: bool,
    sources: Vec<(&'static str, bool)>,
    liked: bool,
}

impl StudioPage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let c = std::env::var("KOSMOS_STUDIO_COLLAPSE").unwrap_or_default();
        Self { left_collapsed: c.contains('l'), right_collapsed: c.contains('r'), sources: vec![("Analisi matematica 1.pdf", true), ("Appunti lezione 6", true), ("Slide Funzioni", true), ("Esercitazioni.pdf", false)], liked: false }
    }
}

impl Render for StudioPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let p = *Kosmos::get(cx).palette();
        let v = view.clone();
        let on = self.sources.iter().filter(|s| s.1).count();
        let icons = [IconName::BookOpen, IconName::PenLine, IconName::Presentation, IconName::FileText];
        let list = CheckList::new("fonti", "Seleziona tutto")
            .count(format!("{on} di {} attive", self.sources.len()))
            .rows(self.sources.iter().enumerate().map(|(i, (name, c))| {
                CheckRow::new(*name, *c)
                    .leading(IconTile::new(icons[i]).series(i).size(TileSize::Sm))
                    .subtitle("120 pp · letta")
                    .dimmed(!c)
                    .menu(|m, _, _| m.item(menu_item("Apri la fonte", Some(IconName::ExternalLink), None, |_, _| {})))
            }))
            .on_toggle({
                let v = v.clone();
                move |i, val, _, cx| v.update(cx, |t, cx| {
                    t.sources[i].1 = val;
                    cx.notify();
                })
            })
            .on_toggle_all({
                let v = v.clone();
                move |val, _, cx| v.update(cx, |t, cx| {
                    t.sources.iter_mut().for_each(|s| s.1 = val);
                    cx.notify();
                })
            });
        let (vl, vr, vk) = (view.clone(), view.clone(), view.clone());
        let left = SidePane::left("fonti", "Fonti", list)
            .resizable(200., 420.)
            .collapsed(self.left_collapsed)
            .toggle_tooltip("Comprimi")
            .on_toggle(move |_, cx| vl.update(cx, |t, cx| {
                t.left_collapsed = !t.left_collapsed;
                cx.notify();
            }))
            .mini(IconTile::new(IconName::BookOpen).series(0).size(TileSize::Sm))
            .mini(IconTile::new(IconName::PenLine).series(1).size(TileSize::Sm));
        let right_body = div()
            .flex()
            .flex_col()
            .child(ActionTileGrid::new().tiles([
                ActionTile::new("quiz", IconName::ListChecks, "Quiz").series(0),
                ActionTile::new("ripasso", IconName::Layers, "Ripasso").series(4),
                ActionTile::new("mappa", IconName::Network, "Mappa dei concetti").subtitle("dalle fonti").series(2),
                ActionTile::new("riassunto", IconName::ScrollText, "Riassunto").series(5),
            ]))
            .child(OutputList::new("Uscite").note("da 3 fonti").rows([
                OutputRow::new("o1", IconName::ListChecks, "Quiz: limiti").subtitle("10 domande · ieri").badge(Pill::new("7/10").tone(Tone::Ok)).action(IconButton::new("o1-m", IconName::Ellipsis, "Altre azioni")),
                OutputRow::new("o2", IconName::Notebook, "Quaderno: diagramma a frecce").subtitle("nota con figura · 2 min fa").series(1).action(IconButton::new("o2-m", IconName::Ellipsis, "Altre azioni")),
            ]));
        let right = SidePane::right("studio", "Studio", right_body)
            .resizable(240., 480.)
            .collapsed(self.right_collapsed)
            .toggle_tooltip("Comprimi")
            .on_toggle(move |_, cx| vr.update(cx, |t, cx| {
                t.right_collapsed = !t.right_collapsed;
                cx.notify();
            }))
            .mini(IconTile::new(IconName::ListChecks).series(0).size(TileSize::Sm))
            .mini(IconTile::new(IconName::Layers).series(4).size(TileSize::Sm));
        let center = div().flex().flex_col().p_4().gap_3().text_color(p.fg2).child("Risposta di esempio nel pannello centrale.").child(
            MessageActions::new()
                .action(MessageAction::new("copia", IconName::Copy, "Copia"))
                .action(MessageAction::new("su", IconName::ThumbsUp, "Utile").active(self.liked).on_click(move |_, _, cx| vk.update(cx, |t, cx| {
                    t.liked = !t.liked;
                    cx.notify();
                })))
                .action(MessageAction::new("giu", IconName::ThumbsDown, "Non utile")),
        );
        let mut panes = ThreePane::new().id("studio-3p").on_resize_end(|l, r, _, _| eprintln!("larghezze: {l:?} {r:?}")).left(left).center(center).right(right);
        // Sotto la soglia compatta i laterali sono cassetti: KOSMOS_STUDIO_DRAWER=l|r li mostra aperti nelle catture.
        match std::env::var("KOSMOS_STUDIO_DRAWER").as_deref() {
            Ok("l") => panes = panes.drawer_initially(PaneEdge::Left),
            Ok("r") => panes = panes.drawer_initially(PaneEdge::Right),
            _ => {}
        }
        Page::new("Studio").headless().child(div().h(px(640.)).child(panes))
    }
}
