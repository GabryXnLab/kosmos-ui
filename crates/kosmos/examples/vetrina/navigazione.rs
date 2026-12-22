//! Pagina «Navigazione»: `Breadcrumb` a larghezze diverse (accorciato in mezzo), `PageHeader::back` e una `NavHistory`
//! viva con pagine finte. Il guscio con indietro/avanti e tasti sta in `cargo run --features examples --example navigazione`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;

pub struct NavigazionePage {
    history: NavHistory<&'static str>,
    page: usize,
    step: usize,
    stage: usize,
    vuota: Entity<DataView>,
}

struct SenzaRighe;

impl TableSource for SenzaRighe {
    fn rows(&self) -> usize {
        0
    }

    fn cell(&self, _: usize, _: usize) -> Cell {
        Cell::Empty
    }
}

impl NavigazionePage {
    /// Registra `Back`/`Forward` (Alt+←/→ dai tasti legati in `main`, tasti 4/5 dal mouse della vetrina) sulla cronologia di questa pagina.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = cx.weak_entity();
        let go = |this: WeakEntity<Self>, back: bool| {
            move |_: &mut Window, cx: &mut App| {
                this.update(cx, |t, cx| {
                    if back { t.history.back(); } else { t.history.forward(); }
                    cx.notify();
                })
                .ok();
            }
        };
        on_navigate(cx, go(this.clone(), true), go(this, false));
        let mut history = NavHistory::new("Oggi");
        for r in ["Materie", "Analisi 1", "Limiti"] {
            history.push(r);
        }
        let vuota = cx.new(|cx| {
            DataView::new("nv-vuota", vec![Column::text("Fonte")], SenzaRighe, window, cx)
                .empty_action(|_, _| Button::new("nv-add", "Aggiungi una fonte").into_any_element())
        });
        Self { history, page: 3, step: 1, stage: 2, vuota }
    }
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_col().gap_3().pt_3().child(body))
}

const ROTTE: [(&str, &str); 5] =
    [("m", "Materie"), ("a", "Analisi 1"), ("c", "Calcolo differenziale"), ("l", "Limiti notevoli"), ("e", "Esercizio 12")];

fn path() -> Vec<Crumb> {
    vec![
        Crumb::new("m", "Materie"),
        Crumb::new("a", "Analisi 1").icon(IconName::BookOpen),
        Crumb::new("c", "Calcolo differenziale"),
        Crumb::new("l", "Limiti notevoli"),
        Crumb::new("e", "Esercizio 12"),
    ]
}

impl Render for NavigazionePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let widths = [760., 520., 340., 170.].map(|w| {
            div().flex().items_center().gap_3()
                .child(div().w(px(48.)).child(Text::caption(format!("{w} px")).ink(Ink::Fg3)))
                .child(div().w(px(w)).child(Breadcrumb::new(path()).id(format!("nv-crumb-{w}")).max_width(px(w)).on_click({
                    let this = this.clone();
                    move |id, _, cx| {
                        if let Some((_, label)) = ROTTE.iter().find(|(k, _)| *k == id.as_ref()) {
                            this.update(cx, |t, cx| { t.history.push(label); cx.notify(); });
                        }
                    }
                })))
        });
        let (back, fwd) = (self.history.can_back(), self.history.can_forward());
        let (t1, t2, t3) = (this.clone(), this.clone(), this.clone());
        let bar = div().flex().items_center().gap_2()
            .child(IconButton::new("nv-back", IconName::ArrowLeft, "Indietro").shortcut("Alt ←").disabled(!back)
                .on_click(move |_, _, cx| t1.update(cx, |t, cx| { t.history.back(); cx.notify(); })))
            .child(IconButton::new("nv-fwd", IconName::ArrowRight, "Avanti").shortcut("Alt →").disabled(!fwd)
                .on_click(move |_, _, cx| t2.update(cx, |t, cx| { t.history.forward(); cx.notify(); })))
            .child(Breadcrumb::new([Crumb::new("h", "Cronologia"), Crumb::new("p", *self.history.current())]))
            .child(Button::new("nv-push", "Vai a una pagina nuova").on_click(move |_, _, cx| t3.update(cx, |t, cx| {
                let n = t.history.len();
                t.history.push(["Fonti", "Ripasso", "Profilo", "Strumenti"][n % 4]);
                cx.notify();
            })));
        let (t4, t5, t6) = (this.clone(), this.clone(), this.clone());
        let pages = Pagination::new("nv-pag", self.page, 12).on_change(move |p, _, cx| t5.update(cx, |t, cx| { t.page = p; cx.notify(); }));
        let steps = Stepper::new("nv-steps", ["Account", "Dati", "Conferma", "Fine"], self.step)
            .on_select(move |i, _, cx| t6.update(cx, |t, cx| { t.step = i; cx.notify(); }));
        let t7 = this.clone();
        let tappe = Stages::new("nv-stages", [
            Stage::new("L0", "Base").chosen(self.stage == 0).summary("Accesso e rete").reached(Some(true))
                .component(StageComponent::new("ssh", Tone::Ok, "installato")).component(StageComponent::new("agente", Tone::Ok, "installato")),
            Stage::new("L1", "Misura").chosen(self.stage == 1).summary("Legge risorse e servizi").reached(Some(true)).current(true).desired(true)
                .component(StageComponent::new("sensori", Tone::Ok, "installato")).component(StageComponent::new("log", Tone::Info, "assente")),
            Stage::new("L2", "Controllo").chosen(self.stage == 2).summary("Esegue azioni sull'host").reached(Some(false))
                .component(StageComponent::new("servizio", Tone::Unknown, "non letto")),
            Stage::new("L3", "Rete").chosen(self.stage == 3).summary("Livello non misurato").note("Serve un agente più recente."),
            Stage::new("L4", "Gestione").chosen(self.stage == 4).summary("Configura l'host da remoto").reached(Some(false)),
        ]).on_select(move |i, _, cx| t7.update(cx, |t, cx| { t.stage = i; cx.notify(); }));
        let tappe = div().w(px(420.)).max_w_full().child(tappe);
        div().flex().flex_col().gap_4()
            .child(group("Breadcrumb: accorciato in mezzo quando manca spazio", div().flex().flex_col().gap_3().children(widths)))
            .child(group("Indietro e avanti sulla cronologia (pagine finte)", bar))
            .child(group("Pagination: frecce, Home e Fine cambiano pagina; salti con «…»", pages))
            .child(group("Stepper: i passi fatti si riaprono, le frecce chiedono il vicino", steps))
            .child(group("Stages: tappe su una guida verticale, componenti misurati con parola di stato", tappe))
            .child(group("DataView senza righe: solo lo stato vuoto con la sua azione", div().h(px(190.)).child(self.vuota.clone())))
            .child(group("PageHeader con indietro", PageHeader::new("Analisi 1").eyebrow("Materia").subtitle("Il dettaglio torna all'elenco")
                .back("Materie", move |_, cx| t4.update(cx, |t, cx| { t.history.back(); cx.notify(); }))))
    }
}
