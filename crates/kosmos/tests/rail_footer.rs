//! RQ-RAIL: `Rail::footer` (zona che scorre + piede fisso) e `NavItem` con etichetta lunga che non esce dalla voce.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{IconName, NavItem, Rail, install, presets};

const LUNGA: &str = "Accensione programmata del dispositivo remoto";

struct Pagina;

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let voci = (0..26usize).map(|i| {
            let label = match i {
                0 => "Corta".to_string(),
                1 => LUNGA.to_string(),
                _ => format!("Voce {i}"),
            };
            NavItem::new(("rf", i), IconName::Plus, label)
        });
        div().size_full().flex().child(Rail::new().children(voci).footer(NavItem::new("piede", IconName::Plus, "Piede")))
    }
}

#[gpui_kit::test]
fn piede_in_fondo_e_voce_lunga_dentro(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Pagina);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1280.), px(900.)));
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodi = inspect::nodes();
    let bounds = |t: &str| nodi.iter().find(|n| n.probe.text.as_deref() == Some(t)).unwrap_or_else(|| panic!("manca «{t}»")).bounds;
    let (corta, lunga, piede) = (bounds("Corta"), bounds(LUNGA), bounds("Piede"));
    assert_eq!(corta.origin.x, lunga.origin.x, "x della voce");
    assert_eq!(corta.size.width, lunga.size.width, "l'etichetta lunga allarga la voce");
    assert!(piede.bottom() <= px(900.), "il piede esce dalla finestra: {:?}", piede);
    assert!(piede.top() > lunga.bottom(), "il piede deve stare sotto la zona");
    // la zona scorre: l'ultima voce non entra in 900 px e non finisce sotto il piede
    let ultima = bounds("Voce 25");
    assert!(ultima.bottom() > piede.top(), "26 voci entrano tutte: la zona non è stata messa alla prova");
    inspect::set_active(false);
}
