//! Pagina «Overlay» della vetrina: ogni overlay si apre da un bottone.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Command, Dialog, DialogAction, Fullscreen, Side, Sheet, Toast};
use kosmos::*;

pub struct OverlayPage {
    pub anchored: Entity<super::ancorati::AnchoredDemo>,
}

pub fn commands() -> Vec<Command> {
    vec![
        Command::new("open", "Apri quaderno", "Vai").icon(IconName::BookOpen).shortcut("Ctrl O"),
        Command::new("calendar", "Calendario", "Vai").icon(IconName::Calendar),
        Command::new("settings", "Impostazioni", "Vai").icon(IconName::Settings).keywords(["preferenze", "opzioni"]),
        Command::new("new", "Nuova sessione di studio", "Crea").icon(IconName::Plus).shortcut("Ctrl N"),
        Command::new("source", "Aggiungi fonte", "Crea").icon(IconName::Inbox).keywords(["importa", "pdf"]),
        Command::new("theme", "Cambia tema", "Aspetto").keywords(["chiaro", "scuro"]),
    ]
}

fn run(id: &SharedString, window: &mut Window, cx: &mut App) {
    overlays::toast(Toast::new(format!("Eseguito: {id}")).tone(Tone::Ok), window, cx);
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_wrap().items_center().gap_3().pt_3().child(body))
}

impl Render for OverlayPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tone = |id: &'static str, label: &'static str, t: Tone| Button::new(id, label).on_click(move |_, w, cx| toast(label, t, w, cx));
        let toasts = div().flex().flex_wrap().gap_3().children([
            tone("t-n", "Neutro", Tone::Neutral),
            tone("t-o", "Ok", Tone::Ok),
            tone("t-w", "Attenzione", Tone::Warn),
            tone("t-e", "Errore (resta)", Tone::Err),
        ]);
        let dialogs = div().flex().flex_wrap().gap_3().children([
            Button::new("d-open", "Dialog").on_click(|_, w, cx| dialog(w, cx)),
            Button::new("d-conf", "Conferma distruttiva").danger().on_click(|_, w, cx| confirm(w, cx)),
            Button::new("d-cons", "Conferma con conseguenze").danger().on_click(|_, w, cx| confirm_consequences(w, cx)),
            Button::new("d-long", "Corpo lungo, convalida, uscita").on_click(|_, w, cx| {
                overlays::open_dialog(w, cx, |_, _| {
                    Dialog::new("Anteprima dell'importazione")
                        .detail("Il corpo scorre, titolo e azioni restano fermi. «Importa» non chiude: la convalida dice no.")
                        .body(div().flex().flex_col().gap_1().children((1..=40).map(|i| div().child(format!("Fonte {i}")))))
                        .on_dismiss(|_| eprintln!("dialog chiuso senza bottone"))
                        .actions([DialogAction::new("Annulla"), DialogAction::new("Importa").primary().check(|w, cx| {
                            overlays::toast(Toast::new("Manca un nome").tone(Tone::Warn), w, cx);
                            false
                        })])
                })
            }),
        ]);
        let sheets = div().flex().flex_wrap().gap_3().children([
            Button::new("s-r", "Sheet a destra").on_click(|_, w, cx| sheet(w, cx, Side::Right)),
            Button::new("s-l", "Sheet a sinistra").on_click(|_, w, cx| sheet(w, cx, Side::Left)),
        ]);
        let fullscreen = div().flex().flex_wrap().gap_3().children([
            Button::new("f-open", "Strato a tutto schermo").on_click(|_, w, cx| fullscreen(w, cx, false)),
            Button::new("f-guard", "Con conferma alla chiusura").on_click(|_, w, cx| fullscreen(w, cx, true)),
        ]);
        let palette = Button::new("p-open", "Palette dei comandi").primary().icon(IconName::Search).on_click(|_, w, cx| overlays::open_palette(w, cx, commands(), run));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(group("Toast in pila", toasts))
            .child(group("Dialog", dialogs))
            .child(group("Sheet laterale", sheets))
            .child(group("Strato a tutto schermo (Esc chiude)", fullscreen))
            .child(self.anchored.clone())
            .child(group("Palette (anche Ctrl K)", div().flex().items_center().gap_3().child(palette).child(Kbd::new("Ctrl K"))))
    }
}

fn toast(label: &'static str, t: Tone, w: &mut Window, cx: &mut App) {
    overlays::toast(
        Toast::new(label).detail("Salvato nel quaderno di Analisi 1").tone(t).action("Annulla", |w, cx| {
            overlays::toast(Toast::new("Annullato"), w, cx);
        }),
        w,
        cx,
    )
}

fn dialog(w: &mut Window, cx: &mut App) {
    overlays::open_dialog(w, cx, |_, _| {
        Dialog::new("Esporta il quaderno")
            .detail("Il PDF include formule, grafici e appunti della materia.")
            .actions([DialogAction::new("Chiudi"), DialogAction::new("Esporta").primary()])
    })
}

fn confirm(w: &mut Window, cx: &mut App) {
    overlays::confirm(w, cx, "Eliminare la materia?", "Fonti e appunti si cancellano. Non si può annullare.", "Elimina", true, |w, cx| {
        overlays::toast(Toast::new("Materia eliminata").tone(Tone::Warn), w, cx);
    })
}

fn confirm_consequences(w: &mut Window, cx: &mut App) {
    overlays::open_confirm(
        w,
        cx,
        overlays::Confirm::new("Eliminare la materia?")
            .detail("Questa azione non si può annullare.")
            .consequences(["12 fonti caricate vengono rimosse", "Gli appunti e il modello di conoscenza della materia si cancellano", "Il piano di ripasso perde 34 carte"])
            .confirm_label("Elimina la materia")
            .danger(),
        |w, cx| overlays::toast(Toast::new("Materia eliminata").tone(Tone::Warn), w, cx),
    )
}

/// `KOSMOS_OVERLAY_OPEN=menu` apre il menu «Azioni» della pagina Pannelli.
/// `KOSMOS_OVERLAY_OPEN=<toast|palette|dialog|sheet|fullscreen|confirm|consequences>` apre quell'overlay all'avvio (catture).
/// `popover` e `hover` (e `1`) riguardano i popover in linea di `ancorati.rs`, vedi `popovers_open`.
pub fn open_from_env(window: &mut Window, cx: &mut App) {
    let Ok(which) = std::env::var("KOSMOS_OVERLAY_OPEN") else { return };
    window.defer(cx, move |w, cx| match which.as_str() {
        "toast" => toast("Ok", Tone::Ok, w, cx),
        "palette" => overlays::open_palette(w, cx, commands(), run),
        "dialog" => dialog(w, cx),
        "sheet" => sheet(w, cx, Side::Right),
        "fullscreen" => fullscreen(w, cx, false),
        "confirm" => confirm(w, cx),
        "consequences" => confirm_consequences(w, cx),
        _ => {}
    });
}

/// I popover si aprono in linea con `1`, `popover` o `hover`; con gli altri valori restano chiusi.
pub fn popovers_open() -> bool {
    matches!(std::env::var("KOSMOS_OVERLAY_OPEN").as_deref(), Ok("1" | "popover" | "hover"))
}

fn sheet(w: &mut Window, cx: &mut App, side: Side) {
    overlays::open_sheet(w, cx, side, |_, cx| {
        let p = *Kosmos::get(cx).palette();
        Sheet::new("Dettagli della fonte").body(div().flex().flex_col().gap_3().children((1..=24).map(move |i| {
            div().text_color(p.fg2).child(format!("Riga {i}: contenuto scorrevole del pannello laterale."))
        })))
    });
}

/// Contenuto di esempio dello strato: titolo, pulsanti di chiusura e un dialogo di conferma che compare sopra.
struct FullscreenDemo {
    guard: bool,
}

impl Render for FullscreenDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let guard = self.guard;
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .text_color(p.fg)
            .child(if guard { "Esc chiede conferma prima di chiudere" } else { "Esc chiude lo strato" })
            .child(
                div().flex().gap_3().children([
                    Button::new("f-close", "Chiudi").primary().on_click(|_, w, cx| overlays::request_close_fullscreen(w, cx)),
                    Button::new("f-dlg", "Apri un dialogo").on_click(|_, w, cx| {
                        overlays::open_dialog(w, cx, |_, _| Dialog::new("Sopra lo strato").detail("Il dialogo compare sopra il contenuto a tutto schermo."))
                    }),
                ]),
            )
    }
}

fn fullscreen(w: &mut Window, cx: &mut App, guard: bool) {
    let view = cx.new(|_| FullscreenDemo { guard });
    let content = Fullscreen::new(view);
    let content = if guard {
        content.on_close_request(|w, cx| {
            overlays::open_confirm(w, cx, overlays::Confirm::new("Chiudere lo strato?").confirm_label("Chiudi"), overlays::close_fullscreen);
            false
        })
    } else {
        content
    };
    overlays::open_fullscreen(w, cx, content);
}
