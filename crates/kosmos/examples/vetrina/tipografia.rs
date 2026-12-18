//! Pagina «Tipografia»: i quattordici ruoli di `Text` nei tre toni, le cifre tabulari, i paragrafi selezionabili, i titoli
//! bilanciati, il troncamento a più righe, i collegamenti e il markdown coi token (P-11).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;
use gpui_kit::component::text::{InlineElement, InlineRenderContext};

pub struct TipografiaPage;

const PARAGRAFO: &str = "Il primo principio della termodinamica dice che l'energia di un sistema isolato si conserva: il calore fornito diventa lavoro o energia interna. Trascina sul testo per selezionarlo e premi Ctrl C per copiarlo.";
const TITOLO: &str = "Calore, lavoro ed energia interna";
const MARKDOWN: &str = "## Ripasso della settimana\n\nTre argomenti da chiudere prima della **verifica**, con le [note del corso](https://example.com). Formula in linea: $E = mc^2$ sta nella riga (costa $5 e $10 resta testo).\n\n- Primo principio e `ΔU = Q − L`\n- Trasformazioni isoterme e adiabatiche\n- Rendimento di una macchina termica\n\n```\nfn rendimento(l: f64, q: f64) -> f64 {\n    l / q\n}\n```\n\n| Argomento | Esercizi | Stato |\n|---|---|---|\n| Primo principio | 12 | fatto |\n| Adiabatiche | 8 | da fare |\n";

/// Due colonne che a 760 px vanno una sotto l'altra.
fn coppia(a: impl IntoElement, b: impl IntoElement) -> Div {
    div().flex().flex_wrap().gap_6().child(div().flex_1().min_w(px(330.)).child(a)).child(div().flex_1().min_w(px(330.)).child(b))
}

/// Stand-in del motore di formule che l'app porta con `Markdown::inline_math`: il LaTeX in monospazio, con la linea di base del testo.
fn formula_di_prova(latex: &str, ctx: &InlineRenderContext, _: &mut Window, _: &mut App) -> Option<InlineElement> {
    Some(InlineElement::new(Text::code(latex.to_string())).with_baseline(ctx.line_height() * 0.75))
}

/// Riga della tabella dei ruoli: nome, misure lette dal token (corpo / interlinea · peso) e campione, sulla stessa linea di base.
fn riga(nome: &'static str, ruolo: TypeRole, peso: Option<f32>, testo: Text, p: &Palette, ts: TypeScale, ultima: bool) -> impl IntoElement {
    let st = ts.style(ruolo);
    let spec = format!("{nome} · {}/{} · {}", f32::from(st.size), f32::from(st.line_height), peso.unwrap_or(st.weight.0));
    div()
        .flex()
        .items_baseline()
        .gap_4()
        .py_2()
        .when(!ultima, |d| d.border_b_1().border_color(p.line))
        .child(div().w(px(235.)).flex_none().child(Text::code(spec).ink(Ink::Fg3)))
        .child(testo)
}

impl Render for TipografiaPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, ts) = (*k.palette(), k.theme.type_scale);
        let r = |nome, ruolo, peso, testo, ultima| riga(nome, ruolo, peso, testo, &p, ts, ultima);
        let ruoli = div()
            .flex()
            .flex_col()
            .child(r("hero", TypeRole::Hero, None, Text::hero("Buongiorno, Gabriele"), false))
            .child(r("display", TypeRole::Display, None, Text::display("Termodinamica"), false))
            .child(r("h1", TypeRole::Heading, None, Text::h1("Qual è l'energia cinetica?"), false))
            .child(r("h2", TypeRole::Title, None, Text::h2("Titolo di una card"), false))
            .child(r("h3", TypeRole::Lead, Some(600.), Text::h3("Sottotitolo semibold"), false))
            .child(r("lead", TypeRole::Lead, None, Text::lead("Risposta del tutor, con respiro e leggibilità."), false))
            .child(r("body", TypeRole::Body, None, Text::body("Corpo standard di input e voci di navigazione."), false))
            .child(r("body_strong", TypeRole::Body, Some(600.), Text::body_strong("Corpo enfatizzato"), false))
            .child(r("caption", TypeRole::Small, None, Text::caption("Metadati e note dei campi · 12 min"), false))
            .child(r("nano", TypeRole::Nano, None, Text::nano("Testo minimo · 10 mono, 10,5 athena"), false))
            .child(r("micro", TypeRole::Micro, None, Text::micro("Testo micro · 11 mono, 11 athena"), false))
            .child(r("detail", TypeRole::Caption, None, Text::detail("Didascalia fitta · 11,5 mono, 12 athena"), false))
            .child(r("body_compact", TypeRole::BodyCompact, None, Text::body_compact("Corpo compatto · 12,5 mono, 13,5 athena"), false))
            .child(r("overline", TypeRole::Eyebrow, None, Text::overline("Occhiello di sezione"), false))
            .child(r("numeric", TypeRole::Body, None, Text::numeric("1 234,56  ·  87%"), false))
            .child(r("code", TypeRole::Small, None, Text::code("F = m · a  // mono"), true));
        let toni = div()
            .flex()
            .gap_6()
            .child(Text::body("Tono fg").ink(Ink::Fg))
            .child(Text::body("Tono fg2").ink(Ink::Fg2))
            .child(Text::body("Tono fg3").ink(Ink::Fg3));
        let ereditato = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().role(TypeRole::Lead, cx).text_color(Kosmos::get(cx).palette().accent).child(Text::inherit("Eredita taglia e colore dal genitore")))
            .child(div().role(TypeRole::Lead, cx).text_color(Kosmos::get(cx).palette().fg2).child(Text::inherit("Peso semibold sul genitore").weight(Weight::Semibold)))
            .child(div().text_color(Kosmos::get(cx).palette().ok).child(Text::detail("Ruolo detail con Ink::Inherit: taglia propria, colore del genitore").ink(Ink::Inherit)))
            .child(Text::inherit("Colore proprio con ink").ink(Ink::Fg3));
        let numeri = div()
            .flex()
            .flex_col()
            .child(Text::numeric("1 111,11"))
            .child(Text::numeric("8 888,88"))
            .child(Text::numeric("0 000,00"))
            .child(Text::body("1 111,11 (proporzionale)"))
            .child(Text::body("8 888,88 (proporzionale)"));
        let paragrafi = div().flex().flex_col().gap_3().max_w(px(680.)).child(Text::lead(PARAGRAFO)).child(Text::body(PARAGRAFO)).child(Text::caption("Caption: anche le note si copiano."));
        let titoli = coppia(
            div().flex().flex_col().gap_2().w(px(300.)).child(Text::overline("A capo normale")).child(Text::h1(TITOLO).balance(false)),
            div().flex().flex_col().gap_2().w(px(300.)).child(Text::overline("Bilanciato")).child(Text::h1(TITOLO)),
        );
        let tronca = coppia(
            div().flex().flex_col().gap_2().child(Text::overline("Due righe")).child(Text::body(PARAGRAFO).lines(2)),
            div().flex().flex_col().gap_2().child(Text::overline("Tre righe")).child(Text::body(PARAGRAFO).lines(3)),
        );
        let link = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_6()
            .child(Link::new("tipo-link-guida", "Apri la guida").href("https://example.com"))
            .child(Link::new("tipo-link-nota", "Nota a piè di pagina").small().on_click(|_, _, _| {}))
            .child(Link::new("tipo-link-off", "Non disponibile").disabled(true));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Card::new().child(SectionHeader::new("Ruoli")).child(div().pt_3().child(ruoli)))
            .child(Card::new().child(SectionHeader::new("Toni")).child(div().pt_3().child(toni)))
            .child(Card::new().child(SectionHeader::new("Testo ereditato")).child(div().pt_3().child(ereditato)))
            .child(Card::new().child(SectionHeader::new("Cifre tabulari")).child(div().pt_3().child(numeri)))
            .child(Card::new().child(SectionHeader::new("Paragrafi selezionabili")).child(div().pt_3().child(paragrafi)))
            .child(Card::new().child(SectionHeader::new("Titoli bilanciati")).child(div().pt_3().child(titoli)))
            .child(Card::new().child(SectionHeader::new("Troncamento a più righe")).child(div().pt_3().child(tronca)))
            .child(Card::new().child(SectionHeader::new("Collegamenti")).child(div().pt_3().child(link)))
            .child(Card::new().child(SectionHeader::new("Markdown")).child(div().pt_3().max_w(px(680.)).child(Markdown::new("tipo-markdown", MARKDOWN).inline_math(formula_di_prova))))
    }
}
