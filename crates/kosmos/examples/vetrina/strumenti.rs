//! Pagina «Strumenti» della vetrina: ispettore di parametri (ParamInspector) e console comandi (K3).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct StrumentiPage {
    inspector: Entity<ParamInspector>,
    console: Entity<Console>,
    _subs: Vec<Subscription>,
}

impl StrumentiPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group(
                "Oscillatore",
                vec![
                    Param::new("m", "Massa", 0.1, 10., 1.).unit("kg").step(0.1),
                    Param::new("k", "Costante elastica", 1., 10_000., 100.).unit("N/m").log(),
                    Param::new("c", "Smorzamento", 0., 5., 0.2).unit("Ns/m").step(0.01),
                ],
                window,
                cx,
            );
            i.add_group("Integratore", vec![Param::new("dt", "Passo", 1e-6, 1e-1, 1e-3).unit("s").log()], window, cx);
        });
        let console = cx.new(|cx| Console::new(window, cx));
        console.update(cx, |c, cx| c.push(Line::info("Scrivi un comando; «err» provoca un errore."), cx));
        let subs = vec![
            cx.subscribe(&inspector, |this, _, ev: &ParamEvent, cx| {
                let line = match ev {
                    ParamEvent::Changed { id, value } => Line::info(format!("{id} = {}", format_param(*value, None))),
                    ParamEvent::Value { id, value } => Line::info(format!("{id} = {value:?}")),
                };
                this.console.update(cx, |c, cx| c.push(line, cx));
            }),
            cx.subscribe(&console, |_, console, ev: &ConsoleEvent, cx| {
                let ConsoleEvent::Submit(cmd) = ev;
                let reply = if cmd.trim() == "err" {
                    Line::error(format!("Errore: comando non valido «{cmd}»"))
                } else {
                    Line::output(format!("ans = {cmd}"))
                };
                console.update(cx, |c, cx| c.push(reply, cx));
            }),
        ];
        Self { inspector, console, _subs: subs }
    }
}

impl Render for StrumentiPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_6()
            .h(px(560.))
            .child(div().w(px(320.)).flex_none().child(Card::new().fill().child(self.inspector.clone())))
            .child(div().flex_1().min_w_0().child(self.console.clone()))
    }
}
