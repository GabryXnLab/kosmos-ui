//! Pagina «Campi» della vetrina (K-10): campo v2 con ⓘ, esempio, unità, errore inline e ispettore con schede.
//! `KOSMOS_OVERLAY_OPEN=1` mostra in linea la scheda ⓘ (una `HoverCard` non si apre da fuori, come in Overlay).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

const EXAMPLE: &str = "(x-1)/(x+3) >= 0";

pub struct CampiPage {
    empty: Entity<InputState>,
    filled: Entity<InputState>,
    range: Entity<InputState>,
    bad: Entity<InputState>,
    secret: Entity<InputState>,
    search: Entity<InputState>,
    inspector: Entity<ParamInspector>,
}

fn info() -> FieldInfo {
    FieldInfo::new("Un'espressione con un segno di disuguaglianza. Può contenere polinomi, frazioni, radici e valori assoluti.")
        .unit("nessuna (adimensionale)")
        .domain("numeri reali, salvo diverso avviso del motore")
        .example(EXAMPLE)
}

/// Il vincolo è incompleto se finisce con un connettivo.
fn constraint_error(text: &str) -> Option<SharedString> {
    let t = text.trim();
    (t.ends_with(" e") || t.ends_with(" o")).then(|| "Dopo «e» manca la seconda condizione. Scrivi per esempio x > 3 e x < 8.".into())
}

impl CampiPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group("Sistema", vec![
                Param::new("m", "Massa", 0.1, 10., 1.).unit("kg").step(0.1)
                    .info(FieldInfo::new("Massa del corpo appeso alla molla.").unit("kg").domain("da 0,1 a 10").example("1,5")),
                Param::new("k", "Costante elastica", 1., 100., 20.).unit("N/m").step(0.5),
            ], window, cx);
        });
        let filled = cx.new(|cx| InputState::new(window, cx).default_value("x^2 - 4 > 0"));
        // Solo vetrina: il campo nasce col focus, per la cattura dell'anello.
        if std::env::var("KOSMOS_FOCUS_FIELD").is_ok() {
            filled.update(cx, |i, cx| i.focus(window, cx));
        }
        Self {
            search: cx.new(|cx| InputState::new(window, cx).placeholder("Cerca: grafico, gamma, quadrato…")),
            empty: cx.new(|cx| InputState::new(window, cx).placeholder(format!("es. {EXAMPLE}"))),
            filled,
            range: cx.new(|cx| InputState::new(window, cx).default_value("-5 ; 5")),
            bad: cx.new(|cx| InputState::new(window, cx).default_value("x > 3 e").placeholder("es. x > 0")),
            secret: cx.new(|cx| InputState::new(window, cx).masked(true).default_value("chiave-di-prova")),
            inspector,
        }
    }
}

impl Render for CampiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = std::env::var("KOSMOS_OVERLAY_OPEN").is_ok();
        let bad_err = constraint_error(&self.bad.read(cx).value());
        let preview = open.then(|| OverlayCard::new().child(info_card(&"Disequazione".into(), &info(), cx)));
        let half = || Span::new(12).md(6);
        let fields = Grid::new("campi-grid")
            .col(
                half(),
                LabeledField::new("Disequazione", Field::new(&self.empty).icon(IconName::Sigma).example(EXAMPLE).full_width())
                    .info(info())
                    .hint("Scrivi >, <, >= o <=; l'elevamento a potenza è ^."),
            )
            .col(half(), LabeledField::new("Disequazione", Field::new(&self.filled).icon(IconName::Sigma).example(EXAMPLE).full_width()).info(info()).hint("Compilato: «Usa l'esempio» sostituisce il testo."))
            .col(half(), LabeledField::new("Intervallo del grafico", Field::new(&self.range).unit("x").full_width()).info(FieldInfo::new("Estremi dell'asse orizzontale.").domain("minimo < massimo").example("-10 ; 10")).hint("Solo per il disegno."))
            .col(
                half(),
                LabeledField::new("Vincolo aggiuntivo", Field::new(&self.bad).invalid(bad_err.is_some()).full_width())
                    .info(FieldInfo::new("Una condizione in più da rispettare insieme alla disequazione.").example("x > 0 e x < 10"))
                    .error(bad_err)
                    .hint("Non compare: l'errore ha la precedenza."),
            )
            .col(half(), LabeledField::new("Chiave di accesso", Field::new(&self.secret).revealable().full_width()).hint("Mascherato; l'occhio mostra il testo e si rimaschera uscendo dal campo."));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Card::new().fill().child(SectionHeader::new("Campo v2")).child(div().pt_3().child(fields)))
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("Ricerca alta e keycap su fondo raised"))
                    .child(div().pt_3().flex().items_center().gap_3().p_3().bg(Kosmos::get(cx).palette().raised).child(div().flex_1().child(Field::new(&self.search).label("Cerca").icon(IconName::Search).tall().full_width())).child(Kbd::new("/").keycap())),
            )
            .child(div().w(px(420.)).child(Card::new().fill().child(
                SectionHeader::new("Padronanza nel tempo").action(div().flex().flex_wrap().justify_end().gap_2().children(["Analisi 1", "Fisica 1", "Algebra", "Chimica", "Statistica"].map(Pill::new))),
            )))
            .children(preview.map(|c| div().flex().child(div().child(c))))
            .child(Card::new().fill().child(SectionHeader::new("Ispettore: scheda e unità nel campo")).child(div().pt_3().w(px(320.)).child(self.inspector.clone())))
    }
}
