//! `kosmos::prelude` (A-03, CONTRATTI §C3): una vista con primitive, un componente e un modulo compila e si disegna
//! col solo prelude; il file non nomina ciò che è fuori per scelta.
use gpui_kit::{TestAppContext, VisualTestContext};
use kosmos::prelude::*;

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Prelude").child(
            Stack::new().gap(Spacing::S3).child(
                Row::new()
                    .gap(Spacing::S2)
                    .items(Items::Center)
                    .child(Button::new("ok", "Conferma").primary())
                    .child(Spacer::new())
                    .child(Inset::new().child(Text::new(TextVariant::H3, "Testo"))),
            ),
        )
    }
}

#[gpui_kit::test]
fn la_vista_col_solo_prelude_si_disegna(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
}

#[test]
fn il_prelude_non_nomina_cio_che_e_fuori_per_scelta() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/prelude.rs")).unwrap();
    let codice: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    let ident: Vec<&str> = codice.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
    for fuori in ["div", "h_flex", "v_flex", "px", "rems", "Styled", "rgb", "hsla", "Hsla", "Animation"] {
        assert!(!ident.contains(&fuori), "prelude.rs nomina `{fuori}`: è fuori per scelta (CONTRATTI §C3)");
    }
}

/// RQ-03: `InputEvent` e `WindowExt` (`window.close_dialog(cx)`) arrivano dal solo prelude.
#[test]
fn input_event_e_window_ext_dal_solo_prelude() {
    fn reagisce(ev: &InputEvent) -> bool {
        matches!(ev, InputEvent::PressEnter { .. })
    }
    fn chiude(window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
    }
    let _: fn(&mut Window, &mut App) = chiude;
    assert!(!reagisce(&InputEvent::Blur));
}
