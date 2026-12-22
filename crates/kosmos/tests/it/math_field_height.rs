//! Un campo formula alto (limite con frazione, Σ con caselle vuote) non si lascia stringere dal contenitore: l'altezza
//! del campo resta quella della formula anche in una colonna più bassa, altrimenti le sagome escono dal bordo.

use std::rc::Rc;

use gpui_kit::{AppContext, Context, Entity, IntoElement, ParentElement, InteractiveElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::math_edit::{AutoCommand, Doc, Insert, MathField, MathFieldState, MathSyntax, Node, Row, ShapeKind, Wrap};
use kosmos::{install, presets};

struct Plain;

impl MathSyntax for Plain {
    fn to_text(&self, row: &Row) -> String {
        Doc::from_row(row.clone()).debug_string().replace('▮', "")
    }
    fn from_text(&self, text: &str) -> Row {
        Row(text.chars().map(Node::Char).collect())
    }
    fn auto_commands(&self) -> &[AutoCommand] {
        &[]
    }
    fn allows(&self, _: &ShapeKind) -> bool {
        true
    }
}

struct Colonna {
    field: Entity<MathFieldState>,
    height: f32,
}

impl Render for Colonna {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).h(px(self.height)).flex().flex_col().child(div().debug_selector(|| "campo".into()).flex().items_center().gap_2().child(div().w(px(100.)).flex_none().child("etichetta")).child(MathField::new(&self.field)))
    }
}

fn big(glyph: char) -> Insert {
    Insert::Shape { kind: ShapeKind::Big { glyph, binder: true, differential: false }, wrap: Wrap::None }
}

fn altezza(height: f32, build: fn(&mut MathFieldState, &mut Context<MathFieldState>), cx: &mut TestAppContext) -> f32 {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (_, vcx): (Entity<Colonna>, &mut VisualTestContext) = cx.add_window_view(|window, cx| {
        let field = cx.new(|cx| MathFieldState::new(Rc::new(Plain), window, cx));
        field.update(cx, build);
        Colonna { field, height }
    });
    vcx.simulate_resize(size(px(400.), px(height)));
    vcx.run_until_parked();
    f32::from(vcx.debug_bounds("campo").expect("campo").size.height)
}

fn somma(s: &mut MathFieldState, cx: &mut Context<MathFieldState>) {
    s.insert(big('Σ'), cx);
}

fn limite(s: &mut MathFieldState, cx: &mut Context<MathFieldState>) {
    s.insert(Insert::Shape { kind: ShapeKind::Under { label: "lim".into() }, wrap: Wrap::None }, cx);
    s.type_text("x", cx);
    s.next_slot(cx);
    s.type_text("1/x", cx);
}

#[gpui_kit::test]
fn sigma_with_empty_slots_is_not_squeezed(cx: &mut TestAppContext) {
    let (libero, stretto) = (altezza(400., somma, cx), altezza(40., somma, cx));
    assert!(libero > 60., "la somma è più alta di un campo normale: {libero}");
    assert_eq!(stretto, libero, "il contenitore basso non stringe il campo");
}

#[gpui_kit::test]
fn limit_with_fraction_is_not_squeezed(cx: &mut TestAppContext) {
    let (libero, stretto) = (altezza(400., limite, cx), altezza(40., limite, cx));
    assert_eq!(stretto, libero, "il contenitore basso non stringe il campo");
}
