//! Pagina «Assistente»: dock destro con larghezza trascinabile (`SideDock`) e pannello di conversazione (`ChatPanel`).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct AssistentePage {
    ask: Entity<TextareaState>,
    scroll: ScrollHandle,
    open: bool,
    width: f32,
    saved: SharedString,
}

impl AssistentePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { ask: cx.new(|cx| Composer::state("Chiedi all'assistente…", window, cx)), scroll: ScrollHandle::new(), open: true, width: SIDE_DOCK_W, saved: "—".into() }
    }
}

impl Render for AssistentePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let view = cx.entity();
        let (v1, v2) = (view.clone(), view.clone());
        let chat = ChatPanel::new("as-chat", "Assistente")
            .session("Chat")
            .action(IconButton::new("as-new", IconName::Plus, "Nuova chat"))
            .action(IconButton::new("as-close", IconName::X, "Chiudi").on_click(move |_, _, cx| v1.update(cx, |t, cx| {
                t.open = false;
                cx.notify();
            })))
            .context("Forze · albero")
            .scroll_handle(&self.scroll)
            .messages([
                ChatMessage::user("as-m1").into_any_element(),
                ChatMessage::assistant("as-m2").child("L'attrito dinamico si oppone al moto: F = μ N.").into_any_element(),
            ])
            .notice("Durante una verifica, chiedere all'assistente vale come aiuto.")
            .composer(Composer::new(&self.ask).above(Pill::new("Spiegamelo").id("as-sugg")));
        let toggle = Button::new("as-toggle", if self.open { "Chiudi il dock" } else { "Apri il dock" }).on_click(move |_, _, cx| v2.update(cx, |t, cx| {
            t.open = !t.open;
            cx.notify();
        }));
        let dock = SideDock::new("as-dock").open(self.open).width(self.width).on_resize({
            let v = view.clone();
            move |w, _, cx| v.update(cx, |t, cx| {
                t.width = w;
                t.saved = format!("{w:.0} px").into();
                cx.notify();
            })
        }).content(chat);
        Page::new("Assistente").headless().child(
            div().flex().flex_col().gap_3()
                .child(Text::caption(format!("Trascina il bordo sinistro del dock (280-640 px). Larghezza salvata dall'app: {}", self.saved)))
                .child(toggle)
                .child(div().flex().h(s.rail_w * 3.).overflow_hidden().rounded(s.r_lg).border_1().border_color(p.line).child(div().flex_1().p_4().text_color(p.fg3).child("Contenuto dell'app")).child(dock)),
        )
    }
}
