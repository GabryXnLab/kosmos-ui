//! Testo semplice nell'albero di `kosmos::inspect`: riquadro e stile di ogni testo, e niente di ciò che è segreto.
use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, FontWeight, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Field, InputState, Text, install, presets};

struct Vista(Entity<InputState>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(div().text_size(px(20.)).font_weight(FontWeight::BOLD).text_color(gpui_kit::red()).child(inspect::text("Ciao mondo")))
            .child(Text::h2("Titolo bilanciato"))
            .child(inspect::secret_area(div().child(inspect::text("pin-4321")).child(Text::h1("pin-9876"))))
            .child(Field::new(&self.0).revealable().trailing(div().child(inspect::text("eco-segreto-7"))))
    }
}

#[gpui_kit::test]
fn il_testo_semplice_ha_riquadro_e_stile_e_i_segreti_non_escono(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let mut campo = None;
    let window = cx.add_window(|window, cx| {
        let pwd = cx.new(|cx| InputState::new(window, cx).masked(true).default_value("segreto-5555"));
        campo = Some(pwd.clone());
        let v = cx.new(|_| Vista(pwd));
        gpui_kit::base::Root::new(v, window, cx)
    });
    let campo = campo.expect("campo creato");
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    // Mostrato con l'occhio: il valore resta segreto.
    vcx.update(|w, cx| campo.update(cx, |s, cx| s.focus(w, cx)));
    vcx.update(|w, cx| campo.update(cx, |s, cx| s.set_masked(false, w, cx)));
    vcx.run_until_parked();
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();

    let texts = inspect::texts();
    let nodes = inspect::nodes();
    let json = inspect::to_json(size(px(600.), px(400.)), px(24.));
    inspect::set_active(false);

    let t = texts.iter().find(|t| t.text.as_ref() == "Ciao mondo").unwrap_or_else(|| panic!("manca il testo semplice: {texts:?}"));
    assert_eq!((t.truncated, t.clipped, t.visible), (false, false, true));
    assert!(t.bounds.size.width > px(0.) && t.bounds.size.height > px(0.), "{t:?}");
    assert_eq!((t.style.size, t.style.weight, t.style.italic), (px(20.), 700., false));
    assert!(texts.iter().any(|t| t.text.as_ref() == "Titolo bilanciato"), "titolo bilanciato: {texts:?}");

    let (tagliati, tutti) = json.split_once("\"all_texts\": [").expect("manca all_texts");
    assert!(tutti.contains(r#""text": "Ciao mondo""#) && tutti.contains(r##""weight": 700, "italic": false, "color": "#ff0000ff""##), "{json}");
    assert!(!tagliati.split_once("\"texts\": [").expect("manca texts").1.contains("Ciao mondo"), "`texts` resta dei soli tagliati: {json}");

    assert!(nodes.iter().any(|n| n.probe.role == Role::TextInput), "il campo resta nell'albero");
    for segreto in ["pin-4321", "pin-9876", "eco-segreto-7", "segreto-5555"] {
        assert!(!json.contains(segreto) && !format!("{texts:?}{nodes:?}").contains(segreto), "esce {segreto}: {json}");
    }

    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    assert!(inspect::texts().is_empty(), "spento non registra");
}
