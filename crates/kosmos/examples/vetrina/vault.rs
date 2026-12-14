//! Pagina «Vault» della vetrina (V-35): scheda d'anteprima al passaggio, percorso a briciole che si accorcia in mezzo,
//! campo dei tag con completamento. Il guscio a tre colonne ridimensionabili è nella pagina «Studio».

use gpui_kit::base::{Align, Placement};
use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct VaultPage {
    tags: Entity<TagField>,
    _sub: Subscription,
    last: SharedString,
}

impl VaultPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tags = cx.new(|cx| TagField::new(window, cx));
        tags.update(cx, |t, cx| {
            t.set_known(["fisica/cinematica", "fisica/balistica", "balistica-esterna", "analisi/limiti", "algebra"], cx);
            t.set_tags(["fisica/cinematica"], cx);
        });
        let _sub = cx.subscribe(&tags, |this, _, e: &TagEvent, cx| {
            this.last = format!("{e:?}").into();
            cx.notify();
        });
        Self { tags, _sub, last: "nessun evento".into() }
    }
}

fn anteprima() -> impl IntoElement {
    let trigger = div().id("vault-trigger").px_3().py_1p5().rounded(px(8.)).cursor_pointer().child(Pill::new("Moto parabolico").icon(IconName::FileText));
    HoverCard::new("vault-hover", trigger, |_, _| {
        PreviewCard::new("Moto parabolico")
            .subtitle("Nota · Fisica 1 › Cinematica · modificata ieri")
            .icon(IconName::FileText, 0)
            .trailing(Pill::new("78%").tone(Tone::Ok))
            .thumb(Text::caption("v₀ cos θ · t   (miniatura dell'app)"))
            .excerpt(excerpt("Un proiettile lanciato con velocità v0 e angolo θ si muove di moto uniforme lungo x e uniformemente accelerato lungo y, con traiettoria parabolica fino alla gittata massima.", 120))
            .action(Button::new("vault-open", "Apri").primary().icon(IconName::ExternalLink))
            .action(Button::new("vault-graph", "Nel grafo").ghost().icon(IconName::Network))
    })
    .placement(Placement::Bottom)
    .align(Align::Start)
}

impl Render for VaultPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sezione = |t: &'static str, c: AnyElement| div().flex().flex_col().gap_2().child(Text::overline(t)).child(c);
        let percorso = Breadcrumb::new([Crumb::new("a", "Fisica 1"), Crumb::new("b", "Meccanica"), Crumb::new("c", "Cinematica"), Crumb::new("d", "Moto in due dimensioni"), Crumb::new("e", "Moto parabolico")]);
        Page::new("Vault").headless().child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .child(sezione("PreviewCard in una HoverCard: passa il puntatore e aspetta il ritardo dei token", anteprima().into_any_element()))
                .child(sezione("Breadcrumb a 220 px (accorciato in mezzo, tooltip sul «…») e a larghezza piena", div().flex().flex_col().gap_2().child(div().w(px(220.)).child(percorso.max_width(px(220.)))).child(Breadcrumb::new([Crumb::new("a", "Fisica 1"), Crumb::new("b", "Cinematica")])).into_any_element()))
                .child(sezione("TagField: Invio o virgola chiudono il tag, Backspace a campo vuoto toglie l'ultimo, ↑↓ nel menu, × rimuove", div().w(px(420.)).child(self.tags.clone()).into_any_element()))
                .child(Text::caption(format!("ultimo evento: {}", self.last))),
        )
    }
}
