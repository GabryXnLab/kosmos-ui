//! Pagina «Area di lavoro»: `CanvasWorkspace` completo dentro `open_fullscreen`, come l'area grafica di Athena
//! (`docs/mockup/athena-grafici/area.html`): `ToolBar` in alto, `ObjectList` nel pannello, un canvas finto, la
//! `SymbolKeyboard` nel dock e la barra di stato. `KOSMOS_AREA=1` apre l'area all'avvio, `KOSMOS_AREA_DOCK=1`
//! apre il dock, `KOSMOS_AREA_PANEL=0` chiude il pannello (per le catture).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Fullscreen};
use kosmos::*;
use kosmos::Text;

pub struct AreaLavoroPage;

impl AreaLavoroPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        if std::env::var_os("KOSMOS_AREA").is_some() {
            window.defer(cx, open);
        }
        Self
    }
}

fn open(w: &mut Window, cx: &mut App) {
    let view = cx.new(|_| AreaDemo {
        panel_open: std::env::var("KOSMOS_AREA_PANEL").map_or(true, |v| v != "0"),
        panel_width: PANEL_DEFAULT,
        dock_open: std::env::var_os("KOSMOS_AREA_DOCK").is_some(),
        tool: "move".into(),
        selected: 4,
        tab: 0,
    });
    overlays::open_fullscreen(w, cx, Fullscreen::new(view));
}

impl Render for AreaLavoroPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        Card::new().fill().child(SectionHeader::new("CanvasWorkspace")).child(
            div().flex().flex_col().gap_3().pt_3().items_start().child(
                Text::caption("Barra, pannello ridimensionabile (cassetto sotto 900 px), canvas, dock e barra di stato in uno strato a tutta finestra. Esc o ✕ chiude.").ink(Ink::Fg2),
            ).child(Button::new("area-open", "Apri l'area di lavoro").primary().on_click(|_, w, cx| open(w, cx)))
            .child(div().text_color(p.fg3).child("Trascina la maniglia fra pannello e canvas; restringi la finestra sotto 900 px per il cassetto.")),
        )
    }
}

struct AreaDemo {
    panel_open: bool,
    panel_width: f32,
    dock_open: bool,
    tool: SharedString,
    selected: usize,
    tab: usize,
}

fn tool(id: &'static str, ic: IconName, label: &'static str, key: &'static str) -> ToolButton {
    ToolButton::new(id, ic, label).shortcut(key)
}

fn tabs() -> Vec<KeyTab> {
    let t = |s: &str| Key::text(s, s);
    let digits = KeyTab::new("123", 6, ["7", "8", "9", "4", "5", "6", "1", "2", "3", "0", ",", "="].map(t));
    let funcs = KeyTab::new("f(x)", 6, ["sin", "cos", "tan", "ln", "log", "exp"].map(|n| Key::text(n, &format!("{n}(▢)"))));
    vec![digits, funcs]
}

fn expr(text: &'static str, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    div().type_style(k.theme.type_scale.lead, Some(px(15.5))).text_color(k.palette().fg).child(text)
}

impl AreaDemo {
    fn bar(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let p = *Kosmos::get(cx).palette();
        let groups = vec![
            ToolGroup::new("Sposta").tool(tool("move", IconName::MousePointer2, "Sposta e seleziona", "V")),
            ToolGroup::new("Punto").tools([tool("point", IconName::CircleDot, "Punto", "P"), tool("on-curve", IconName::Crosshair, "Punto su curva", "C")]),
            ToolGroup::new("Analisi").tools([tool("zero", IconName::Target, "Zero / estremo", "Z"), tool("deriv", IconName::TrendingUp, "Derivata", "D")]),
            ToolGroup::new("Tangente").tool(tool("tangent", IconName::Spline, "Tangente", "T")),
            ToolGroup::new("Misura").tool(tool("ruler", IconName::Ruler, "Distanza", "R")),
        ];
        let t2 = this.clone();
        let toolbar = ToolBar::new("area-tools").groups(groups).active(Some(self.tool.clone())).max_width(px((width - 200.).max(120.))).on_select(move |id, _, cx| {
            let id = id.clone();
            t2.update(cx, |a, cx| { a.tool = id; cx.notify(); });
        });
        let t3 = this.clone();
        let t4 = this.clone();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Area grafica"))
                    .child(div().flex_1())
                    .child(Button::new("area-save", "Salva").primary())
                    .child(IconButton::new("area-x", IconName::X, "Chiudi").on_click(|_, w, cx| overlays::request_close_fullscreen(w, cx))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(IconButton::new("area-panel", IconName::PanelLeft, "Pannello").active(self.panel_open).on_click(move |_, _, cx| t3.update(cx, |a, cx| { a.panel_open = !a.panel_open; cx.notify(); })))
                    .child(div().w(px(1.)).h(px(20.)).bg(p.line))
                    .child(toolbar)
                    .child(div().flex_1())
                    .child(IconButton::new("area-kb", IconName::Keyboard, "Tastiera").active(self.dock_open).on_click(move |_, _, cx| t4.update(cx, |a, cx| { a.dock_open = !a.dock_open; cx.notify(); }))),
            )
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let row = |i: usize, series: usize| {
            let t = this.clone();
            ObjectRow::new(("area-obj", i as u64)).series(series).selected(self.selected == i).on_select(move |_, _, cx| t.update(cx, |a, cx| { a.selected = i; cx.notify(); }))
        };
        ObjectList::new("area-objects")
            .row(row(0, 0).content(expr("f(x) = x³ − a·x", cx)).note("derivabile su ℝ"))
            .row(row(1, 1).content(expr("g(x) = a / (x² + 1)", cx)).note("massimo g(0) = a"))
            .row(row(3, 0).dependent(true).command("punto_su(f, 2)").content(expr("A = (2, 2)", cx)).exact("esatto"))
            .row(row(4, 2).dependent(true).command("tangente(f, A)").content(expr("t : y = 9x − 16", cx)).exact("esatta").value("f′(2) = 9"))
            .row(ObjectRow::new("area-err").series(0).content(expr("k(x) = sin(x²", cx)).error("Pos. 11: manca «)» per chiudere sin(").fix("Correggi in sin(x²)", |_, _, _| {}).on_dismiss(|_, _, _| {}))
            .on_add(|_, _, _| {})
    }

    fn canvas(&self, cx: &App) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let axis = |horizontal: bool| {
            let d = div().absolute().bg(p.line_strong);
            if horizontal { d.left_0().right_0().top(relative(0.6)).h(px(1.)) } else { d.top_0().bottom_0().left(relative(0.5)).w(px(1.)) }
        };
        let dot = |x: f32, y: f32, c: Hsla| div().absolute().left(relative(x)).top(relative(y)).size(px(12.)).rounded_full().bg(c).border_2().border_color(p.bg);
        div().relative().size_full().child(axis(true)).child(axis(false)).child(dot(0.5, 0.6, p.accent)).child(dot(0.72, 0.35, p.series[0])).child(dot(0.3, 0.45, p.series[1]))
    }
}

impl Render for AreaDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let width = f32::from(window.viewport_size().width);
        let p = *Kosmos::get(cx).palette();
        let (t_close, t_open, t_size, t_sel, t_key) = (this.clone(), this.clone(), this.clone(), this.clone(), this.clone());
        let keyboard = SymbolKeyboard::new("area-keys", tabs(), self.tab)
            .on_select(move |i, _, cx| t_sel.update(cx, |a, cx| { a.tab = i; cx.notify(); }))
            .on_key(move |a, _, cx| {
                if matches!(a, KeyAction::Close) {
                    t_key.update(cx, |a, cx| { a.dock_open = false; cx.notify(); });
                }
            });
        CanvasWorkspace::new("area")
            .bar(self.bar(width, cx))
            .panel_title(div().flex().items_center().gap_2().child("Algebra").child(Pill::new("5")))
            .panel_actions(IconButton::new("area-add", IconName::Plus, "Aggiungi"))
            .panel(self.list(cx))
            .panel_open(self.panel_open)
            .panel_width(self.panel_width)
            .on_panel_close(move |_, cx| t_close.update(cx, |a, cx| { a.panel_open = false; cx.notify(); }))
            .panel_pill("Oggetti 5")
            .on_panel_open(move |_, cx| t_open.update(cx, |a, cx| { a.panel_open = true; cx.notify(); }))
            .on_panel_resize(move |w, _, cx| t_size.update(cx, |a, cx| { a.panel_width = w; cx.notify(); }))
            .canvas(self.canvas(cx))
            .dock(keyboard)
            .dock_open(self.dock_open)
            .status(div().flex().items_center().gap_2().child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Sposta")).child("t selezionata · trascina A per spostare la tangente"))
            .status_end("x = −1,732   y = 0,000   1:1")
    }
}
