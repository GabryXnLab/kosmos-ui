//! `ParamInspector::replace_group` / `remove_group`: i gruppi cambiano senza toccare gli altri e le letture seguono.
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use kosmos::{Param, ParamInspector, ParamSpec, ParamValue, install, presets};

fn ids(v: Vec<(gpui_kit::SharedString, ParamValue)>) -> Vec<String> {
    v.into_iter().map(|(id, _)| id.to_string()).collect()
}

#[gpui_kit::test]
fn replace_group_cambia_solo_quel_gruppo_e_remove_lo_toglie(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| ParamInspector::new());
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(600.)));
    let num = |id: &str, v: f64| Param::new(id.to_string(), id.to_string(), 0., 10., v);

    vcx.update(|w, cx| {
        view.update(cx, |i, cx| {
            i.add_group("Modello", vec![num("a", 1.), num("b", 2.)], w, cx);
            i.add_group("Sistema", vec![num("m", 5.)], w, cx);
        })
    });
    vcx.update(|w, cx| {
        view.update(cx, |i, cx| {
            i.replace_group::<ParamSpec>("Modello", vec![num("c", 3.).into(), ParamSpec::text("nome", "Nome").required()], w, cx);
        })
    });
    vcx.update(|_, cx| {
        let i = view.read(cx);
        assert_eq!(ids(i.values(cx)), ["c", "nome", "m"]);
        assert_eq!(i.value("c", cx), Some(3.));
        assert_eq!(i.get("a", cx), None);
        assert_eq!(i.value("m", cx), Some(5.));
        assert_eq!(i.missing(cx).iter().map(|s| s.to_string()).collect::<Vec<_>>(), ["nome"]);
    });

    vcx.update(|w, cx| view.update(cx, |i, cx| i.replace_group("Nuovo", vec![num("z", 9.)], w, cx)));
    vcx.update(|_, cx| assert_eq!(ids(view.read(cx).values(cx)), ["c", "nome", "m", "z"]));

    vcx.update(|_, cx| {
        assert!(view.update(cx, |i, cx| i.remove_group("Modello", cx)));
        assert!(!view.update(cx, |i, cx| i.remove_group("Modello", cx)));
        assert_eq!(ids(view.read(cx).values(cx)), ["m", "z"]);
    });
}

#[gpui_kit::test]
fn la_modifica_di_una_scelta_toglie_l_errore(cx: &mut TestAppContext) {
    use kosmos::inspect::{self, Role};
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| ParamInspector::new());
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(600.)));
    vcx.update(|w, cx| {
        view.update(cx, |i, cx| {
            i.add_group("G", vec![ParamSpec::bool("v", "Verifica", false), ParamSpec::text("t", "Testo")], w, cx);
            i.set_error("v", Some("no".into()), cx);
        })
    });
    inspect::set_active(true);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let at = inspect::nodes().iter().find(|n| n.probe.role == Role::Switch).map(|n| n.bounds.center());
    inspect::set_active(false);
    vcx.simulate_click(at.expect("l'interruttore"), Default::default());
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        assert_eq!(view.read(cx).get("v", cx), Some(ParamValue::Bool(true)));
        assert!(!view.read(cx).has_errors(cx), "la prima modifica toglie l'errore");
    });
}
