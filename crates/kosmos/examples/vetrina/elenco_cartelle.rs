//! `MasterDetail` ad albero (RQ-10): cartelle annidate, selezione multipla, trascinamento e Alt+frecce. L'app applica
//! `MasterDetailMove` al suo vettore e rimette `set_items`; con `KOSMOS_FORCE_STATE=drop` si vede il bersaglio.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

fn items() -> Vec<ListItem> {
    let host = |id: &str, host: &str, load: &str, tone| ListItem::new(id.to_string(), id.to_string()).subtitle(host.to_string()).trailing(load.to_string(), tone);
    vec![
        ListItem::folder("lab", "Laboratorio"),
        host("alfa", "alfa.lab", "82%", Tone::Warn).parent("lab"),
        host("beta", "beta.lab", "12%", Tone::Ok).parent("lab"),
        ListItem::folder("rack", "Rack 2").parent("lab"),
        host("gamma", "gamma.lab", "47%", Tone::Ok).parent("rack"),
        host("delta", "delta.lab", "—", Tone::Unknown).parent("rack"),
        ListItem::folder("casa", "Casa"),
        host("eps", "eps.casa", "95%", Tone::Err).parent("casa"),
        host("zeta", "zeta.casa", "30%", Tone::Ok).parent("casa"),
        host("eta", "eta.lab", "64%", Tone::Warn),
        host("theta", "theta.lab", "9%", Tone::Ok),
        host("iota", "iota.lab", "71%", Tone::Warn),
    ]
}

pub fn build(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let detail = |it: &ListItem, _: &mut Window, _: &mut App| div().child(format!("Dettaglio di {}", it.title)).into_any_element();
    let md = cx.new(|cx| MasterDetail::new("elenco-cartelle", items(), Some("Cerca un host"), detail, window, cx).multi_select().reorder().collapsed(["rack"]).over(VeilLevel::Surface));
    md.update(cx, |t, cx| t.select("alfa", cx));
    let model = Rc::new(RefCell::new(items()));
    cx.subscribe(&md, move |md, mv: &MasterDetailMove, cx| {
        mv.apply(&mut model.borrow_mut());
        let v = model.borrow().clone();
        md.update(cx, |t, cx| t.set_items(v, cx));
    })
    .detach();
    md
}
