//! Pagina «Pannelli» della vetrina: menu, popover, pannello flottante e staccato, split, schede.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

struct Note(SharedString);

impl Render for Note {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        div().size_full().p_3().text_color(p.fg2).child(self.0.clone())
    }
}

pub struct PannelliPage {
    last: SharedString,
    tab: usize,
    docs: Vec<&'static str>,
    doc_tab: usize,
    panel: Entity<FloatingPanel>,
}

impl PannelliPage {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let body = cx.new(|_| Note("Trascinami dalla barra del titolo; «stacca» mi apre in una finestra.".into()));
        let panel = cx.new(|_| FloatingPanel::new("Pannello flottante", body, point(px(520.), px(180.)), size(px(320.), px(180.))));
        Self { last: "—".into(), tab: 0, docs: vec!["appunti.md", "esercizi.md", "formule.md"], doc_tab: 0, panel }
    }
}

fn upd(view: &Entity<PannelliPage>, f: impl Fn(&mut PannelliPage, usize, &mut Context<PannelliPage>) + 'static) -> impl Fn(usize, &mut Window, &mut App) + 'static {
    let v = view.clone();
    move |i, _, cx| v.update(cx, |t, cx| f(t, i, cx))
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_wrap().items_center().gap_3().pt_3().child(body))
}

impl Render for PannelliPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let view = cx.entity();
        let pick = |name: &'static str| {
            let v = view.clone();
            move |_: &mut Window, cx: &mut App| v.update(cx, |t, cx| {
                t.last = name.into();
                cx.notify();
            })
        };
        let (m1, m2, m3) = (pick("Rinomina"), pick("Elimina"), pick("Copia"));
        let build = move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
            menu.item(menu_item("Rinomina", Some(IconName::Pencil), Some("F2"), m1.clone()))
                .item(menu_item("Copia", Some(IconName::Copy), Some("Ctrl C"), m3.clone()))
                .item(menu_separator())
                .item(menu_item_danger("Elimina", Some(IconName::Trash), m2.clone()))
        };
        let build_ctx = build.clone();
        let build_txt = build.clone();
        let entries = || vec![
            MenuItemSpec::new("Elimina").icon(IconName::Trash).danger().into(),
            MenuItemSpec::new("Apri").icon(IconName::FolderOpen).shortcut("Enter").into(),
            MenuItemSpec::new("Incolla").icon(IconName::Clipboard).disabled("Niente da incollare").into(),
        ];

        let menus = div().flex().items_center().gap_3()
            .child(menu_button("m-icon", (IconName::Ellipsis, SharedString::from("Altre azioni")), build))
            .child(menu_button_open("m-text", "Azioni", std::env::var("KOSMOS_OVERLAY_OPEN").as_deref() == Ok("menu"), build_txt))
            .child(
                context_menu(
                    div().id("ctx").px_4().py_3().rounded(Kosmos::get(cx).theme.shape.r_md).border_1().border_color(p.line_strong).text_color(p.fg2).child("Clic destro qui"),
                    build_ctx,
                ),
            )
            .child(menu_dropdown(div().id("m-spec").px_3().py_2().rounded(Kosmos::get(cx).theme.shape.r_md).border_1().border_color(p.line_strong).text_color(p.fg2).cursor_pointer().child("Da elenco (anchor TopRight)"), "Da elenco", Anchor::TopRight, menu_from_entries(entries())))
            .child(Pill::new(format!("ultima voce: {}", self.last)));

        let pop = Popover::new("pop").trigger(Button::new("pop-t", "Apri popover")).content(|_, cx| {
            let p = *Kosmos::get(cx).palette();
            div().w(px(220.)).flex().flex_col().gap_1().child(SectionHeader::new("Dettagli")).child(div().text_color(p.fg2).child("Si chiude con clic fuori o Esc."))
        });

        let panel_open = self.panel.read(cx).is_open();
        let panel_btn = {
            let panel = self.panel.clone();
            Button::new("panel-t", "Riapri pannello flottante").disabled(panel_open).on_click(move |_, _, cx| panel.update(cx, |p, cx| p.set_open(true, cx)))
        };

        let tabs = Tabs::new("tabs", ["Panoramica", "Attività", "Impostazioni"], self.tab)
            .on_select(upd(&view, |t, i, cx| {
                t.tab = i;
                cx.notify();
            }));
        let docs = Tabs::new("docs", self.docs.clone(), self.doc_tab)
            .on_select(upd(&view, |t, i, cx| {
                t.doc_tab = i;
                cx.notify();
            }))
            .closable(upd(&view, |t, i, cx| {
                if t.docs.len() > 1 {
                    t.docs.remove(i);
                    t.doc_tab = t.doc_tab.min(t.docs.len() - 1);
                }
                cx.notify();
            }));

        let pane = |t: &'static str| div().size_full().p_3().bg(p.surface).text_color(p.fg2).child(t);
        let inner = Split::vertical("split-v").ratio(0.5).min(40., 40.).first(pane("Alto")).second(pane("Basso"));
        let split = div().h(px(220.)).w_full().rounded(Kosmos::get(cx).theme.shape.r_md).border_1().border_color(p.line).overflow_hidden()
            .child(Split::horizontal("split-h").ratio(0.35).min(120., 160.).first(pane("Sinistra")).second(inner));

        let px_split = div().h(px(160.)).w_full().rounded(Kosmos::get(cx).theme.shape.r_md).border_1().border_color(p.line).overflow_hidden().child(
            Split::horizontal("split-px").second_px(260.).min(160., 180.).max(420.).on_resize_end(|w, _, _| eprintln!("[split] larghezza salvata: {w}"))
                .first(pane("Contenuto")).second(pane("Pannello laterale a 260 px (trascina: salva al rilascio)")),
        );

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(group("Menu e menu contestuale", menus))
            .child(group("Popover", pop))
            .child(group("Pannello flottante e staccato", panel_btn))
            .child(Card::new().fill().child(SectionHeader::new("Schede")).child(div().pt_3().flex().flex_col().gap_4().child(tabs).child(docs)))
            .child(Card::new().fill().child(SectionHeader::new("Split ridimensionabili")).child(div().pt_3().child(split)))
            .child(Card::new().fill().child(SectionHeader::new("Split a pixel (second_px, max, on_resize_end)")).child(div().pt_3().child(px_split)))
            .child(self.panel.clone())
    }
}
