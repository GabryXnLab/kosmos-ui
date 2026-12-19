//! Pagina «Focus» (P-05): i gruppi «una fermata, frecce dentro» (Rail, Dock, Segmented, Tabs, ChipGroup, righe) e i
//! controlli singoli. Con `KOSMOS_FORCE_STATE=focus` l'anello si vede su ognuno; da tastiera Tab entra in un gruppo
//! sul selezionato, le frecce, Home e Fine lo percorrono, Tab esce.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::interact::FocusGroup;
use kosmos::Text;
use kosmos::*;

pub struct FocusPage;

fn group(title: &'static str, note: &'static str, body: impl IntoElement) -> Card {
    Card::new()
        .fill()
        .child(SectionHeader::new(title))
        .child(div().flex().flex_col().gap_3().pt_3().child(Text::caption(note).ink(Ink::Fg3)).child(body))
}

/// Una colonna sotto i 960 px di contenitore, due sopra.
fn cella(body: Card) -> Col {
    Col::new(body).span(12).xl(6)
}

impl Render for FocusPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rail = Rail::new().children([("fr1", "Panoramica", true), ("fr2", "Attività", false), ("fr3", "Accensione programmata del dispositivo", false)].map(|(id, l, on)| NavItem::new(id, IconName::LayoutDashboard, l).active(on)))
            .footer(NavItem::new("fr-piede", IconName::Settings, "Impostazioni"));
        let dock = Dock::new(vec![
            DockItem::new("fd1", IconName::LayoutDashboard, "Oggi", true),
            DockItem::new("fd2", IconName::Calendar, "Agenda", false),
            DockItem::new("fd3", IconName::Settings, "Altro", false),
        ]);
        let righe = FocusGroup::new("f-righe").vertical().flex().flex_col().gap_1().children([
            ListRow::new("fl1", "Prima riga").detail("selezionata").selected(true).on_click(|_, _, _| {}),
            ListRow::new("fl2", "Seconda riga").disabled("non disponibile"),
            ListRow::new("fl3", "Terza riga").detail("si salta la seconda").on_click(|_, _, _| {}),
        ]);
        let singoli = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(Button::new("fs-b", "Azione"))
            .child(Button::new("fs-s", "Secondaria").variant(ButtonVariant::Secondary))
            .child(IconButton::new("fs-i", IconName::Settings, "Impostazioni"))
            .child(Switch::new("fs-sw", true, "Interruttore"))
            .child(Checkbox::new("fs-c", true, "Casella"))
            .child(menu_button("fs-m", "Menu", |m, _, _| m.item(menu_item("Voce", None, None, |_, _| {}))));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Text::caption("Tab entra in un gruppo sul selezionato e lo lascia con un'altra pressione; ← → ↑ ↓ Home Fine lo percorrono a giro, saltando i disabilitati.").ink(Ink::Fg3))
            .child(
                Grid::new("focus-grid")
                    .cell(cella(group("Rail", "↑ ↓", rail)))
                    .cell(cella(group("Controlli singoli", "una fermata ciascuno", singoli)))
                    .cell(cella(group("Dock", "← →", dock)))
                    .cell(cella(group("Segmented", "← →", Segmented::new("f-seg", ["Giorno", "Settimana", "Mese"], 1))))
                    .cell(cella(group("Tabs", "← →", Tabs::new("f-tabs", ["Panoramica", "Attività", "Note"], 0))))
                    .cell(cella(group("ChipGroup", "← → ↑ ↓", ChipGroup::new("f-chip", ["Fisica 1", "Analisi 1", "Algebra"]).selected(["Analisi 1"]))))
                    .cell(cella(group("Righe", "↑ ↓", righe))),
            )
    }
}
