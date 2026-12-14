//! P-04c-A: chip e stella di `ToolGrid`, celle e chip del mese di `Calendar` passano dal nucleo (clic, Tab/Invio,
//! ruolo, etichetta, stato nell'ispettore).

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{CalDate, CalEvent, CalRange, CalView, Calendar, IconName, IconSource, ToolCategory, ToolEntry, ToolGrid, install, presets};

struct Vista(Entity<ToolGrid>, Entity<Calendar>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child(div().h(px(420.)).child(self.0.clone())).child(div().flex_1().child(self.1.clone()))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        inspect::clear();
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn griglia_strumenti_e_mese_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let cats = vec![ToolCategory::new("calcolo", "Calcolo", IconSource::from(IconName::Search)), ToolCategory::new("algebra", "Algebra", IconSource::from(IconName::Search))];
        let t = |id: &'static str, name: &'static str, cat: &'static str| ToolEntry::new(id, name, cat, IconSource::from(IconName::Search)).summary("sommario");
        let tools = vec![t("derivata", "Derivate", "calcolo"), t("equazioni", "Equazioni", "algebra")];
        let grid = cx.new(|cx| ToolGrid::new("t", tools, cats, window, cx));
        let cal = cx.new(|cx| Calendar::new(window, cx));
        cal.update(cx, |c, cx| {
            c.set_anchor(CalDate::new(2026, 11, 12), cx);
            c.set_view(CalView::Month, cx);
            c.set_events(vec![CalEvent::new("a", "Analisi 1", CalRange::on_day(CalDate::new(2026, 11, 12), 600, 660)).tint(0)], cx);
        });
        gpui_kit::base::Root::new(cx.new(|_| Vista(grid, cal)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1000.), px(1000.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let by_text = |t: &str, r: Role| nodes.iter().find(|n| n.probe.text.as_deref() == Some(t) && n.probe.role == r).cloned().unwrap_or_else(|| panic!("manca {t}: {nodes:?}"));

    let chip = by_text("Algebra", Role::Toggle);
    assert!(chip.probe.focusable && !chip.probe.selected);
    vcx.simulate_click(chip.bounds.center(), Modifiers::default());
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let chip = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Algebra") && n.probe.role == Role::Toggle).expect("chip");
    assert!(chip.probe.selected, "il chip scelto risulta selezionato");

    let cell = nodes.iter().find(|n| n.probe.text.as_deref() == Some("12 novembre")).expect("cella del mese");
    assert!(cell.probe.role == Role::Button && cell.probe.focusable);
    let ev = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Analisi 1") && n.probe.role == Role::Button).expect("chip evento");
    assert!(ev.probe.focusable);
    inspect::set_active(false);
}
