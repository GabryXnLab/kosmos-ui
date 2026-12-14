//! Pagina «Barra strumenti»: `ToolBar` con famiglie a tendina, strumento attivo, overflow e scorciatoie, a quattro
//! larghezze (la barra vera di un'area grafica sta in Athena).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;

pub struct BarraStrumentiPage {
    active: SharedString,
    remembered: std::collections::HashMap<&'static str, SharedString>,
}

impl BarraStrumentiPage {
    pub fn new() -> Self {
        let active = std::env::var("KOSMOS_TOOL").unwrap_or_else(|_| "move".into());
        Self { active: active.into(), remembered: Default::default() }
    }
}

fn t(id: &'static str, ic: IconName, label: &'static str, key: &'static str, hint: &'static str) -> ToolButton {
    ToolButton::new(id, ic, label).shortcut(key).hint(hint)
}

fn families(remembered: &std::collections::HashMap<&'static str, SharedString>) -> Vec<ToolGroup> {
    let mem = |g: ToolGroup, key: &'static str| match remembered.get(key) {
        Some(id) => g.remembered(id.clone()),
        None => g,
    };
    vec![
        ToolGroup::new("Sposta").tool(t("move", IconName::MousePointer2, "Sposta e seleziona", "V", "Trascina e seleziona gli oggetti")),
        mem(ToolGroup::new("Punto").tools([
            t("point", IconName::CircleDot, "Punto", "P", "Un punto dove clicchi"),
            t("on-curve", IconName::Crosshair, "Punto su curva", "C", "Un punto che scorre sulla curva"),
        ]), "p"),
        mem(ToolGroup::new("Analisi").tools([
            t("zero", IconName::Target, "Zero / estremo", "Z", "Trova radice, massimo o minimo vicino al clic"),
            t("notable", IconName::Sparkles, "Punti notevoli", "N", "Dominio, zeri, estremi, flessi e asintoti"),
            t("deriv", IconName::TrendingUp, "Derivata f′(x)", "D", "Traccia la funzione derivata simbolica"),
            t("area", IconName::ChartArea, "Area ∫", "A", "Scegli la curva e i due estremi sull'asse x"),
        ]), "a"),
        mem(ToolGroup::new("Tangente").tools([
            t("tangent", IconName::Spline, "Tangente", "T", "Tangente in un punto della curva"),
            t("normal", IconName::MoveUpRight, "Normale", "M", "Perpendicolare alla curva"),
        ]), "t"),
        mem(ToolGroup::new("Misura").tools([
            t("ruler", IconName::Ruler, "Distanza", "R", "Misura fra due punti"),
            t("angle", IconName::Triangle, "Angolo", "G", "Misura l'angolo fra tre punti"),
        ]), "m"),
    ]
}

impl Render for BarraStrumentiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let rows = [(960., "ampia: tutte le etichette"), (520., "media: solo l'etichetta dello strumento attivo"), (330., "stretta: i gruppi che non stanno vanno in «Altri strumenti»"), (220., "strettissima")].map(|(w, note)| {
            let this = this.clone();
            let bar = ToolBar::new(format!("tb{w}")).groups(families(&self.remembered)).active(Some(self.active.clone())).max_width(px(w)).on_select(move |id, _, cx| {
                let id = id.clone();
                this.update(cx, |p, cx| {
                    p.active = id.clone();
                    for (key, ids) in [("p", ["point", "on-curve"].as_slice()), ("a", &["zero", "notable", "deriv", "area"]), ("t", &["tangent", "normal"]), ("m", &["ruler", "angle"])] {
                        if ids.contains(&id.as_ref()) {
                            p.remembered.insert(key, id.clone());
                        }
                    }
                    cx.notify();
                });
            });
            div().flex().flex_col().gap_2().child(Text::caption(format!("{w} px · {note}")).ink(Ink::Fg3)).child(div().w(px(w)).child(bar))
        });
        let hint = format!("Strumento attivo: {} (uno solo per barra; la freccia di una famiglia apre gli altri e la famiglia ricorda l'ultimo scelto).", self.active);
        Card::new().fill().child(SectionHeader::new("ToolBar")).child(div().flex().flex_col().gap_5().pt_3().child(Text::caption(hint).ink(Ink::Fg2)).children(rows))
    }
}
