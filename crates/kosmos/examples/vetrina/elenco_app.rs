//! `MasterDetail` con righe dell'app (RQ-02): cartelle, colonne proprie, selezione multipla, menu del tasto destro e
//! barra di gruppo. Il trascinamento (non qui) sta nel contenuto della riga: Kosmos non lo intercetta.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;

const HOSTS: [(&str, &str, u32, Tone); 5] =
    [("alfa", "alfa.lab", 82, Tone::Warn), ("beta", "beta.lab", 12, Tone::Ok), ("gamma", "gamma.lab", 47, Tone::Ok), ("delta", "delta.lab", 0, Tone::Unknown), ("eps", "eps.lab", 95, Tone::Err)];

fn riga(it: &ListItem, st: MasterRowState, cx: &App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let (sp, p) = (k.theme.space, *k.palette());
    let Some((_, host, load, tone)) = HOSTS.iter().find(|h| h.0 == it.id.as_ref()) else {
        return Text::overline(it.title.clone()).into_any_element();
    };
    let carico = if *load == 0 { None } else { Some(*load as f32 / 100.) };
    div()
        .flex()
        .items_center()
        .gap(sp.s3)
        .px(sp.s3)
        .py(sp.s1_5)
        .child(div().flex_1().min_w_0().text_color(if st.active { p.accent } else { p.fg }).child(StatusDot::new(*host, *tone)))
        .child(div().w(k.theme.shape.control_h * 3.).child(ProgressBar::new(carico).id(ElementId::NamedChild(std::sync::Arc::new(ElementId::Name("elenco-app-load".into())), it.id.clone()))))
        .into_any_element()
}

pub fn build(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let mut items = vec![ListItem::group("g-lab", "Laboratorio")];
    items.extend(HOSTS.iter().map(|h| ListItem::new(h.0, h.1)));
    let detail = |it: &ListItem, _: &mut Window, _: &mut App| div().child(format!("Dettaglio di {}", it.title)).into_any_element();
    cx.new(|cx| {
        MasterDetail::new("elenco-app", items, Some("Cerca un host"), detail, window, cx)
            .multi_select()
            .over(VeilLevel::Surface)
            .row(|it, st, _, cx| riga(it, st, cx))
            .menu(|it, sel| {
                let n = sel.len();
                let mut e = vec![MenuEntry::from(MenuItemSpec::new(if n > 1 { "Apri i selezionati" } else { "Apri" }))];
                if it.group {
                    e.clear();
                    e.push(MenuItemSpec::new("Rinomina cartella").into());
                }
                e.push(MenuItemSpec::new("Elimina").danger().into());
                e
            })
            .footer(|sel, _, _| {
                (sel.len() > 1).then(|| {
                    Cluster::new().child(Button::new("elenco-app-bulk", format!("{} {}", sel.len(), "selezionati")).ghost()).into_any_element()
                })
            })
    })
}
