//! Pagina «Inserimento»: `RadioGroup`, `NumberInput`, `Combobox` e `DatePicker`, ognuno dentro un `LabeledField`, vivi.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct InserimentoPage {
    radio: Option<usize>,
    peso: f64,
    materia: Option<usize>,
    data: Option<CalDate>,
}

impl InserimentoPage {
    pub fn new() -> Self {
        Self { radio: Some(1), peso: 3.5, materia: Some(2), data: Some(CalDate::new(2026, 11, 12)) }
    }
}

const MATERIE: [&str; 6] = ["Analisi 1", "Algebra lineare", "Fisica 1", "Chimica", "Informatica", "Statistica"];

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_col().gap_3().pt_3().child(body))
}

impl Render for InserimentoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let (t1, t2, t3, t4) = (this.clone(), this.clone(), this.clone(), this.clone());
        let radio_col = RadioGroup::new("in-radio", ["Giornaliera", "Settimanale", "Mensile"], self.radio).on_change(move |i, _, cx| t1.update(cx, |t, cx| { t.radio = Some(i); cx.notify(); }));
        let radio_row = RadioGroup::new("in-radio-r", ["Sì", "No", "Forse"], Some(0)).horizontal(true).disabled_at(2);
        let radio_off = RadioGroup::new("in-radio-d", ["Attiva", "Spenta"], Some(1)).disabled(true);
        let peso = NumberInput::new("in-peso", self.peso).range(0., 10.).step(0.5).decimals(1).unit("CFU").on_change(move |v, _, cx| t2.update(cx, |t, cx| { t.peso = v; cx.notify(); }));
        let periodo = NumberInput::new("in-ore", 12.).range(0., 24.).unit("h").invalid(true);
        let fermo = NumberInput::new("in-fermo", 4.).disabled(true);
        let materia = Combobox::new("in-materia", MATERIE, self.materia).on_change(move |i, _, cx| t3.update(cx, |t, cx| { t.materia = Some(i); cx.notify(); }));
        let vuota = Combobox::new("in-vuota", MATERIE, None);
        let data = DatePicker::new("in-data", self.data).today(CalDate::new(2026, 11, 24)).open_initially(std::env::var("KOSMOS_DATE_OPEN").is_ok()).on_change(move |d, _, cx| t4.update(cx, |t, cx| { t.data = Some(d); cx.notify(); }));
        let senza = DatePicker::new("in-senza", None).today(CalDate::new(2026, 11, 24));
        div().flex().flex_col().gap_4()
            .child(group("RadioGroup: frecce spostano la scelta, le opzioni spente si saltano", div().flex().flex_col().gap_4()
                .child(LabeledField::new("Frequenza", radio_col))
                .child(LabeledField::new("Conferma (in riga, «Forse» spenta)", radio_row))
                .child(LabeledField::new("Notifiche", radio_off).disabled(Some("Si imposta dall'account".into())))))
            .child(group("NumberInput: ↑/↓ e bottoni cambiano di un passo, si può digitare; estremi spenti", div().flex().flex_col().gap_4()
                .child(LabeledField::new("Peso", peso).hint("Da 0 a 10, passo 0,5"))
                .child(LabeledField::new("Ore di studio", periodo).error(Some("Massimo 8 ore al giorno".into())))
                .child(LabeledField::new("Anno", fermo).disabled(Some("Fisso per questo corso".into())))))
            .child(group("Combobox: si apre, si digita per filtrare, frecce e Invio scelgono", div().flex().flex_col().gap_4()
                .child(LabeledField::new("Materia", materia))
                .child(LabeledField::new("Altra materia", vuota))))
            .child(group("DatePicker: Invio apre, frecce di giorno, PagSu/PagGiù di mese, Invio sceglie", div().flex().flex_col().gap_4()
                .child(LabeledField::new("Scadenza", data))
                .child(LabeledField::new("Altra scadenza", senza))))
    }
}
