//! «Usa l'esempio» sui campi formula, anche nelle righe `ParamSpec::math` del banco: scrive l'esempio nel campo e applica il valore.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::math_edit::{MathField, MathFieldState, PlainSyntax};
use kosmos::{ParamInspector, ParamSpec, ParamValue, install, presets};

struct Pagina {
    field: Entity<MathFieldState>,
    inspector: Entity<ParamInspector>,
    applied: Rc<Cell<u32>>,
}

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let applied = self.applied.clone();
        div()
            .w(px(600.))
            .h(px(400.))
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "campo".into()).child(MathField::new(&self.field).full_width().unit("m").example("x^2").on_use_example(move |_, _| applied.set(applied.get() + 1))))
            .child(div().debug_selector(|| "banco".into()).child(self.inspector.clone()))
    }
}

fn pagina(cx: &mut TestAppContext) -> (Entity<Pagina>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| i.add_group("", vec![ParamSpec::math("f", "Funzione").example("x^2").unit("m")], window, cx));
        Pagina { field: cx.new(|cx| MathFieldState::new(Rc::new(PlainSyntax), window, cx)), inspector, applied: Rc::new(Cell::new(0)) }
    });
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    (view, vcx)
}

/// Un clic sul bordo destro del campo, dove sta «Usa l'esempio»; `from_bottom`: distanza dal basso del riquadro.
fn click_chip(selector: &'static str, from_bottom: f32, vcx: &mut VisualTestContext) {
    let b = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(point(b.right() - px(45.), b.bottom() - px(from_bottom)), Default::default());
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn use_example_writes_the_example_in_a_math_field(cx: &mut TestAppContext) {
    let (view, vcx) = pagina(cx);
    let (field, applied) = view.read_with(vcx, |p, _| (p.field.clone(), p.applied.clone()));
    click_chip("campo", 22., vcx);
    assert_eq!(field.read_with(vcx, |f, _| f.text()), "x^2");
    assert_eq!(applied.get(), 1, "il chiamante applica il valore");
    click_chip("campo", 22., vcx);
    assert_eq!(applied.get(), 1, "con l'esempio già scritto il pulsante non c'è");
}

#[gpui_kit::test]
fn math_row_of_the_bench_offers_the_example_and_applies_it(cx: &mut TestAppContext) {
    let (view, vcx) = pagina(cx);
    let inspector = view.read_with(vcx, |p, _| p.inspector.clone());
    assert_eq!(inspector.read_with(vcx, |i, cx| i.get("f", cx)), Some(ParamValue::Text("".into())));
    click_chip("banco", 26., vcx);
    assert_eq!(inspector.read_with(vcx, |i, cx| i.get("f", cx)), Some(ParamValue::Text("x^2".into())));
}
