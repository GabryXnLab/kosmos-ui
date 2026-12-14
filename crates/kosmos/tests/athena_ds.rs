//! Pezzi generici nati dalla cartella `ds/` di Athena: sottotitolo, tono del testo, testo evidenziato, split a pixel.
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::{MarkedText, RegionHighlight, Split, Subhead, TextTone, install, presets};

struct Vista {
    salvati: Vec<f32>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        div()
            .w(px(600.))
            .h(px(400.))
            .flex()
            .flex_col()
            .child(div().w(px(100.)).debug_selector(|| "sub".into()).child(Subhead::new("Un sottotitolo molto lungo che non sta in cento pixel").flex_1()))
            .child(div().debug_selector(|| "dim".into()).text_dim(cx).child("x"))
            .child(div().debug_selector(|| "nota".into()).text_note(cx).child("x"))
            .child(div().debug_selector(|| "marcato".into()).child(MarkedText::new("così è", &[(0, 3), (2, 3)])))
            .child(div().relative().w(px(200.)).h(px(100.)).child(RegionHighlight::new(0.5, 0.0, 1.0, 0.5)))
            .child(div().h(px(200.)).child(
                Split::horizontal("px").second_px(250.).min(100., 150.).max(400.).on_resize_end(move |v, _, cx| this.update(cx, |t, _| t.salvati.push(v)))
                    .first(div().debug_selector(|| "a".into()).size_full())
                    .second(div().debug_selector(|| "b".into()).size_full()),
            ))
    }
}

fn finestra(cx: &mut TestAppContext) -> (Entity<Vista>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista { salvati: vec![] });
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(800.), px(600.)));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui_kit::test]
fn sottotitolo_resta_su_una_riga_nella_larghezza_data(cx: &mut TestAppContext) {
    let (_v, mut vcx) = finestra(cx);
    let s = vcx.debug_bounds("sub").unwrap();
    assert_eq!(s.size.width, px(100.));
    assert!(s.size.height < px(30.), "una sola riga: {:?}", s.size);
}

#[gpui_kit::test]
fn tono_del_testo_viene_dai_token(cx: &mut TestAppContext) {
    let (_v, mut vcx) = finestra(cx);
    assert!(vcx.debug_bounds("dim").is_some() && vcx.debug_bounds("nota").is_some() && vcx.debug_bounds("marcato").is_some());
    let (k, mut d, mut n) = vcx.update(|_, cx| (*kosmos::Kosmos::get(cx), div().text_dim(cx), div().text_note(cx)));
    assert_eq!(d.style().text.color, Some(k.palette().fg2));
    assert_eq!(n.style().text.color, Some(k.palette().fg3));
    assert_eq!(n.style().text.font_size, Some(k.theme.type_scale.small.size.into()));
}

#[gpui_kit::test]
fn split_a_pixel_tiene_la_misura_e_salva_al_rilascio(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let b = vcx.debug_bounds("b").unwrap();
    let a = vcx.debug_bounds("a").unwrap();
    assert_eq!(b.size.width, px(250.), "secondo pannello a misura fissa");
    assert!(a.size.width > px(250.));
    let maniglia = point(a.right() + px(3.), a.center().y);
    vcx.simulate_mouse_down(maniglia, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(point(maniglia.x - px(50.), maniglia.y), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(point(maniglia.x - px(100.), maniglia.y), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(point(maniglia.x - px(100.), maniglia.y), MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    let b2 = vcx.debug_bounds("b").unwrap();
    assert!((f32::from(b2.size.width) - 350.).abs() < 8., "dopo il trascinamento: {:?}", b2.size);
    view.read_with(&vcx, |v, _| assert_eq!(v.salvati.len(), 1, "un solo salvataggio al rilascio: {:?}", v.salvati));
}
