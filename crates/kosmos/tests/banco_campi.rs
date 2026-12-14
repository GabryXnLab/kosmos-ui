//! Campi in alto del `Workbench`: si riducono a una striscia al lancio, si riaprono con un errore.

use gpui_kit::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Console, InspectorPlacement, PageState, Param, ParamInspector, ParamSpec, Workbench, install, presets};

struct Banco {
    wb: Entity<Workbench>,
    inspector: Entity<ParamInspector>,
}

impl Render for Banco {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(1200.)).h(px(800.)).child(self.wb.clone())
    }
}

fn banco(cx: &mut TestAppContext) -> (Entity<Banco>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group("", vec![ParamSpec::text("f", "Funzione").default("x^2"), ParamSpec::text("var", "Variabile"), Param::new("n", "Ordine", 1., 5., 1.).into()], window, cx)
        });
        let console = cx.new(|cx| Console::new(window, cx));
        let wb = cx.new(|cx| Workbench::new("Derivate", inspector.clone(), console, cx).inspector_placement(InspectorPlacement::Top));
        Banco { wb, inspector }
    });
    vcx.simulate_resize(size(px(1200.), px(800.)));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui_kit::test]
fn i_campi_si_riducono_al_lancio_e_si_riaprono_con_un_errore(cx: &mut TestAppContext) {
    let (view, vcx) = banco(cx);
    let (wb, inspector) = view.read_with(vcx, |b, _| (b.wb.clone(), b.inspector.clone()));
    assert!(!wb.read_with(vcx, |w, _| w.fields_folded()), "aperti prima del lancio");
    let summary = inspector.read_with(vcx, |i, cx| i.summary(cx));
    assert_eq!(summary, vec![("Funzione".into(), "x^2".into()), ("Ordine".into(), "1".into())], "i campi vuoti non compaiono");

    wb.update(vcx, |w, cx| w.set_state(PageState::Loading, cx));
    vcx.run_until_parked();
    assert!(wb.read_with(vcx, |w, _| w.fields_folded()), "Loading li riduce");

    inspector.update(vcx, |i, cx| i.set_error("f", Some("Non si legge.".into()), cx));
    wb.update(vcx, |_, cx| cx.notify());
    vcx.run_until_parked();
    assert!(!wb.read_with(vcx, |w, _| w.fields_folded()), "un campo in errore li riapre");

    wb.update(vcx, |w, cx| w.set_state(PageState::Loading, cx));
    inspector.update(vcx, |i, cx| i.set_error("f", None, cx));
    wb.update(vcx, |w, cx| w.set_state(PageState::error("Calcolo fallito"), cx));
    vcx.run_until_parked();
    assert!(!wb.read_with(vcx, |w, _| w.fields_folded()), "lo stato d'errore li riapre");
}
