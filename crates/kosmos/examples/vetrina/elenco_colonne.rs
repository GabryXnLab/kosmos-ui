//! `MasterDetail` a colonne (RQ-18): intestazione allineata, cartelle, stato con etichetta, azioni di riga e divisore
//! trascinabile. Le colonne a priorità bassa spariscono quando l'elenco si stringe.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

fn items() -> Vec<ListItem> {
    let row = |id: &str, name: &str, state: (&str, Tone), load: Option<f64>, os: &str, access: &str| {
        ListItem::new(id.to_string(), name.to_string()).icon(IconName::Server).cells(vec![
            ListCell::text(name.to_string()),
            ListCell::status(state.0.to_string(), state.1),
            ListCell::number_unit(load, "%"),
            ListCell::text(os.to_string()),
            ListCell::text(access.to_string()),
        ])
    };
    let mut beta = row("beta", "beta-con-un-nome-molto-lungo.lab", ("Non raggiungibile", Tone::Err), None, "Linux", "Password").parent("lab");
    beta.cells[1] = ListCell::status("Non raggiungibile", Tone::Err).detail("Nessuna risposta da 12 minuti");
    vec![
        ListItem::folder("lab", "Laboratorio").icon_tone(Tone::Info),
        row("alfa", "alfa.lab", ("In linea", Tone::Ok), Some(82.), "Linux", "Chiave").parent("lab"),
        beta,
        ListItem::folder("rack", "Rack 2").parent("lab"),
        row("gamma", "gamma.lab", ("In linea", Tone::Ok), Some(47.), "BSD", "Chiave").parent("rack"),
        row("delta", "delta.lab", ("Misura non riuscita", Tone::Unknown), None, "—", "Chiave").parent("rack"),
        row("eta", "eta.casa", ("Lento", Tone::Warn), Some(64.), "Windows", "Password"),
    ]
}

pub fn build(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let detail = |it: &ListItem, _: &mut Window, _: &mut App| div().child(format!("Dettaglio di {}", it.title)).into_any_element();
    let cols = vec![
        Column::text("Nome").grow().min(px(100.)),
        Column::status("Stato").width(Extent::Units(38)).priority(5),
        Column::number("Carico", 0).width(px(80.)).priority(4),
        Column::text("Sistema").width(px(90.)).priority(2),
        Column::text("Accesso").width(px(90.)).priority(3),
    ];
    let md = cx.new(|cx| {
        MasterDetail::new("elenco-colonne", items(), None, detail, window, cx)
            .columns(cols)
            .ratio(0.7)
            .min(320., 200.)
            .multi_select()
            .over(VeilLevel::Surface)
            .row_actions(|it, _, _, _| {
                let id = it.id.to_string();
                Cluster::new()
                    .child(IconButton::new(format!("md-term-{id}"), IconName::Terminal, "Apri il terminale"))
                    .child(IconButton::new(format!("md-dir-{id}"), IconName::Folder, "Apri la cartella"))
                    .into_any_element()
            })
    });
    md.update(cx, |t, cx| t.select("alfa", cx));
    md
}
