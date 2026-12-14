//! Overlay ancorati a un elemento (K-09): HoverCard, Popover con form, ribaltamento vicino al bordo.
//! `KOSMOS_OVERLAY_OPEN=1|popover|hover` apre subito i popover (catture).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct AnchoredDemo {
    input: Entity<InputState>,
}

impl AnchoredDemo {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { input: cx.new(|cx| InputState::new(window, cx).placeholder("Nome del quaderno")) }
    }
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_wrap().items_center().gap_3().pt_3().child(body))
}

fn info_card(cx: &App) -> impl IntoElement + use<> {
    let p = *Kosmos::get(cx).palette();
    div().w(px(260.)).flex().flex_col().gap_1()
        .child(div().text_color(p.fg).child("Tolleranza"))
        .child(div().text_color(p.fg2).child("Errore massimo accettato nel confronto numerico. Unità: adimensionale. Dominio: da 1e-12 a 1."))
        .child(div().text_color(p.fg3).child("Esempio: 1e-6"))
}

impl Render for AnchoredDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = super::overlay::popovers_open();
        let p = *Kosmos::get(cx).palette();
        let i_icon = |id: &'static str| div().id(id).cursor_pointer().p_1().child(icon(IconName::Info).size(px(16.)).color(p.fg2));

        let hover = div().flex().items_center().gap_2()
            .child("Tolleranza")
            .child(HoverCard::new("hc", i_icon("hc-i"), |_, cx| info_card(cx)).placement(Placement::Bottom))
            .child(div().text_color(p.fg3).child("passa il puntatore su ⓘ: si apre dopo 700 ms, si chiude 300 ms dopo l'uscita"));
        // Una scheda aperta non si può forzare dall'esterno: l'anteprima mostra la stessa superficie in linea.
        let preview = div().child(OverlayCard::new().child(info_card(cx)));

        let input = self.input.clone();
        let form = Popover::new("pop-form")
            .trigger(Button::new("pop-form-t", "Rinomina").icon(IconName::Settings))
            .placement(Placement::Right)
            .open_initially(open)
            .content_closable(move |close, _, _| {
                let close = close.clone();
                div().w(px(260.)).flex().flex_col().gap_3()
                    .child(SectionHeader::new("Rinomina il quaderno"))
                    .child(LabeledField::new("Nome", Field::new(&input).full_width()).hint("Compare nella rail e nel PDF."))
                    .child(div().flex().justify_end().gap_2()
                        .child(Button::new("pf-no", "Annulla").ghost().on_click({ let c = close.clone(); move |_, w, cx| c.close(w, cx) }))
                        .child(Button::new("pf-ok", "Applica").primary().on_click(move |_, w, cx| close.close(w, cx))))
            });
        let sides = div().flex().items_center().gap_3().children([
            ("Sopra", Placement::Top, Align::Center),
            ("Sotto", Placement::Bottom, Align::Start),
            ("A sinistra", Placement::Left, Align::Start),
            ("A destra", Placement::Right, Align::Start),
        ].map(|(label, placement, align)| {
            Popover::new(label)
                .trigger(Button::new(format!("side-{label}"), label))
                .placement(placement)
                .align(align)
                .content(move |_, cx| div().w(px(160.)).text_color(Kosmos::get(cx).palette().fg2).child(format!("{label}: se non c'è spazio si ribalta")))
        }));
        // Fissato in basso a destra: «Sotto» non ha spazio e si ribalta sopra, «A destra» si ribalta a sinistra.
        let edge = div().absolute().right_4().bottom_4().child(Popover::new("edge-b").trigger(Button::new("edge-b-t", "Sotto (bordo)")).placement(Placement::Bottom).align(Align::End).open_initially(open)
                .content(|_, cx| div().w(px(200.)).text_color(Kosmos::get(cx).palette().fg2).child("Niente spazio sotto: si apre sopra.")));
        let edge_r = div().absolute().right_4().top(px(500.)).child(Popover::new("edge-r").trigger(Button::new("edge-r-t", "A destra (bordo)")).placement(Placement::Right).open_initially(open)
                .content(|_, cx| div().w(px(200.)).text_color(Kosmos::get(cx).palette().fg2).child("Niente spazio a destra: si apre a sinistra.")));

        div().flex().flex_col().gap_4()
            .child(group("HoverCard (ⓘ)", div().flex().flex_col().gap_3().child(hover).child(preview)))
            .child(group("Popover con form (clic, Esc o clic fuori chiudono)", form))
            .child(group("Lati", sides))
            .child(edge)
            .child(edge_r)
    }
}
