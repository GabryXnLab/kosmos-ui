//! Pagina «Viste» della vetrina: i moduli MasterDetail, SettingsForm, SettingsSchema e DataView, ognuno in meno di 60 righe di schermata.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

// --- Schermata 1: materie (MasterDetail) ---
fn materie(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let items = vec![
        ListItem::new("an1", "Analisi 1").subtitle("Limiti, derivate, integrali").trailing("82%", Tone::Ok).icon(IconName::BookOpen),
        ListItem::new("fi1", "Fisica 1").subtitle("Meccanica e termodinamica").trailing("41%", Tone::Warn).icon(IconName::BookOpen),
        ListItem::new("geo", "Geometria").subtitle("Algebra lineare").trailing("—", Tone::Unknown).icon(IconName::BookOpen),
    ];
    let detail = |it: &ListItem, _: &mut Window, _: &mut App| {
        div().flex().flex_col().gap_2().child(SectionHeader::new(it.title.clone()).eyebrow("Materia")).child(format!("Codice {}", it.id)).into_any_element()
    };
    cx.new(|cx| MasterDetail::new("materie", items, Some("Cerca una materia"), detail, window, cx))
}

// --- Schermata 2: impostazioni (SettingsForm) ---
fn impostazioni(window: &mut Window, cx: &mut App) -> Entity<SettingsForm> {
    let nome = cx.new(|cx| InputState::new(window, cx).default_value("Gabriele"));
    let alias = cx.new(|cx| InputState::new(window, cx));
    let ore = cx.new(|_| SliderState::new().min(0.).max(8.).step(0.5).default_value(2.));
    let sections = vec![
        SettingsSection::new("Profilo", vec![
            SettingRow::new("nome", "Nome", SettingControl::Text(nome)).description("Come ti chiama il tutor."),
            SettingRow::new("ore", "Ore di studio al giorno", SettingControl::Slider(ore)),
        ])
        .description("Solo ciò che scegli di condividere."),
        SettingsSection::new("Aspetto", vec![
            SettingRow::new("notifiche", "Promemoria", SettingControl::Switch(true)).description("Prima di ogni ripasso."),
            SettingRow::new("densita", "Densità", SettingControl::Choice(vec!["Comoda".into(), "Compatta".into()], 0)),
            SettingRow::new("reset", "Ripristina", SettingControl::Action("Ripristina".into())),
        ]),
        SettingsSection::new("Avanzate", vec![
            SettingRow::new("soglia", "Soglia di allarme", SettingControl::Number(NumberSpec::new(80., 0., 100., 5.).unit("%"))).description("Da 0 a 100, a passi di 5."),
            SettingRow::new("alias", "Alias", SettingControl::List(vec!["lab".into(), "casa".into()], alias)).description("Invio o «Aggiungi»."),
            SettingRow::new("verifica", "Verifica delle chiavi", SettingControl::task("Verifica")).description("Azione lunga: in corso, poi l'esito."),
            SettingRow::new("nota", "Riga dell'app", SettingControl::custom(|_, _| Pill::new("Disegnata dall'app").tone(Tone::Accent).icon(IconName::Sparkles).into_any_element())),
        ]),
    ];
    let form = cx.new(|cx| SettingsForm::new(sections, window, cx));
    let ex = cx.background_executor().clone();
    cx.subscribe(&form, move |form, ev: &SettingChanged, cx| {
        if ev.id == "verifica" {
            let ex = ex.clone();
            form.update(cx, |f, cx| f.run_task("verifica", async move {
                ex.timer(std::time::Duration::from_secs(2)).await;
                Ok("Chiavi valide".into())
            }, cx));
        }
    })
    .detach();
    form
}

// --- Schermata 2b: impostazioni da schema (SettingsSchema): i dati del catalogo sono dell'app ---
fn schema(window: &mut Window, cx: &mut App) -> Entity<SettingsSchema> {
    let livello = |v: &SettingValue| match v {
        SettingValue::Index(2) => Risk::new(RiskLevel::Medium).text("Rete libera: può scaricare ed eseguire codice."),
        SettingValue::Index(1) => Risk::new(RiskLevel::Low),
        _ => Risk::new(RiskLevel::None),
    };
    let specs = vec![
        SettingSpec::new("auto", "Esecuzione automatica", SettingControl::Switch(true), SettingValue::Bool(false))
            .description("Gli agenti eseguono i comandi senza chiedere.")
            .scopes([SettingScope::All, SettingScope::Project])
            .origin(ValueOrigin::Scope(SettingScope::Project))
            .risk(|v| if *v == SettingValue::Bool(true) { Risk::new(RiskLevel::High).text("Nessuna conferma prima dei comandi.") } else { Risk::new(RiskLevel::None) })
            .gesture(Gesture::Fingerprint)
            .history(vec![HistoryEntry::new("h2", "12:04", "attivo").by("progetto atlas"), HistoryEntry::new("h1", "09:30", "spento").by("predefinito")]),
        SettingSpec::new("rete", "Accesso alla rete", SettingControl::Choice(vec!["Nessuno".into(), "Elenco".into(), "Libero".into()], 1), SettingValue::Index(1))
            .scopes([SettingScope::All, SettingScope::Host, SettingScope::Project])
            .risk(livello)
            .gesture(Gesture::Passkey),
        SettingSpec::new("paralleli", "Agenti in parallelo", SettingControl::Number(NumberSpec::new(3., 1., 8., 1.)), SettingValue::Number(2.))
            .scopes([SettingScope::Host, SettingScope::Live])
            .origin(ValueOrigin::Scope(SettingScope::Live))
            .risk(|v| if matches!(v, SettingValue::Number(n) if *n > 4.) { Risk::new(RiskLevel::Medium) } else { Risk::new(RiskLevel::Low) })
            .cost("≈ 0,40 €/h"),
    ];
    let schema = cx.new(|cx| SettingsSchema::new(vec![SchemaSection::new("Agenti", specs).description("Valori da catalogo: origine, ambiti, rischio e costo.")], window, cx));
    let ex = cx.background_executor().clone();
    cx.subscribe(&schema, move |schema, ev: &SchemaEvent, cx| match ev.clone() {
        SchemaEvent::Change { key, value } => schema.update(cx, |s, cx| s.set_value(&key, value, ValueOrigin::Scope(SettingScope::Live), cx)),
        // Al posto dell'impronta vera: concessa dopo 2 s.
        SchemaEvent::ConfirmRequested { key, .. } => {
            let (ex, schema) = (ex.clone(), schema.downgrade());
            cx.spawn(async move |cx| {
                ex.timer(std::time::Duration::from_secs(2)).await;
                schema.update(cx, |s, cx| s.confirm(&key, true, cx)).ok();
            })
            .detach();
        }
        SchemaEvent::Rollback { key, id } => schema.update(cx, |s, cx| s.set_value(&key, SettingValue::Bool(id == "h2"), ValueOrigin::Default, cx)),
    })
    .detach();
    schema
}

// --- Schermata 3: fonti (DataView) ---
const FONTI: [(&str, &str, &str); 4] = [("Dispense Analisi", "PDF", "letto"), ("Appunti Fisica", "Scansione", "da verificare"), ("Libro Geometria", "PDF", "letto"), ("Slide Fisica", "PDF", "errore")];

struct Fonti;

impl TableSource for Fonti {
    fn rows(&self) -> usize {
        FONTI.len()
    }

    fn cell(&self, r: usize, c: usize) -> Cell {
        let (nome, tipo, stato) = FONTI[r];
        match c {
            0 => Cell::text(nome),
            1 => Cell::text(tipo),
            _ => Cell::Status(if stato == "letto" { Tone::Ok } else { Tone::Warn }, stato.into()),
        }
    }
}

fn fonti(window: &mut Window, cx: &mut App) -> Entity<DataView> {
    let cols = vec![Column::text("Fonte"), Column::text("Tipo"), Column::status("Stato")];
    let chips = vec![FilterChip::new("pdf", "PDF"), FilterChip::new("scan", "Scansione")];
    cx.new(|cx| {
        DataView::new("fonti", cols, Fonti, window, cx)
            .chips(chips)
            .filter(|r, q, chips| {
                (q.is_empty() || FONTI[r].0.to_lowercase().contains(&q.to_lowercase())) && (chips.is_empty() || chips.contains(&usize::from(FONTI[r].1 != "PDF")))
            })
            .detail(|r, _, _| div().child(SectionHeader::new(FONTI[r].0)).into_any_element())
    })
}

pub struct VistePage {
    views: [AnyView; 4],
}

impl VistePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { views: [materie(window, cx).into(), impostazioni(window, cx).into(), fonti(window, cx).into(), schema(window, cx).into()] }
    }
}

impl Render for VistePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // SettingsForm disegna già le sue card: avvolgerlo in un'altra Card le renderebbe bianco su bianco in chiaro.
        let titled = |t: &'static str, v: &AnyView, h: f32, card: bool| {
            let body = div().h(px(h)).child(v.clone());
            div().flex().flex_col().gap_3().child(SectionHeader::new(t)).child(if card { Card::new().child(body).into_any_element() } else { body.into_any_element() })
        };
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(titled("MasterDetail", &self.views[0], 300., true))
            .child(titled("SettingsForm", &self.views[1], 940., false))
            .child(titled("SettingsSchema", &self.views[3], 560., false))
            .child(titled("DataView", &self.views[2], 300., true))
    }
}
