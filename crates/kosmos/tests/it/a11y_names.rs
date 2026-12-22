//! P-06b: i controlli senza etichetta visibile hanno un nome accessibile, e la tendina della barra degli strumenti
//! misura almeno `min_target`.
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{
    CheckList, CheckRow, Checkbox, ControlledSlider, Field, IconName, InputState, Kosmos, Switch, ToolBar, ToolButton, ToolGroup, install,
    menu_button, presets,
};
use kosmos::inspect::{self, Role};

struct Vista {
    campo: Entity<InputState>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(Field::new(&self.campo).label("Cerca"))
            .child(ControlledSlider::new("vol", 0.5).label("Volume"))
            .child(Switch::new("sw", true, "Notifiche"))
            .child(Checkbox::new("cb", false, "Tutti").hide_label())
            .child(CheckList::new("lista", "Seleziona tutto").row(CheckRow::new("Uno", false)))
            .child(menu_button("mb", (IconName::Ellipsis, "Altre azioni".into()), |m, _, _| m))
            .child(ToolBar::new("tb").groups([ToolGroup::new("Punto").tools([
                ToolButton::new("a", IconName::Circle, "Punto"),
                ToolButton::new("b", IconName::Square, "Punto medio"),
            ])]))
    }
}

// Un solo test: `set_active` è globale al processo.
#[gpui_kit::test]
fn i_controlli_hanno_un_nome_e_la_tendina_un_bersaglio_minimo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| Vista { campo: cx.new(|cx| InputState::new(window, cx)) });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let min = vcx.update(|_, cx| Kosmos::get(cx).theme.controls.min_target);
    let nodes = inspect::nodes();
    let senza_nome: Vec<String> = nodes
        .iter()
        .filter(|n| {
            let nome = if n.probe.role == Role::TextInput || n.probe.role == Role::Slider { n.probe.label.as_deref() } else { n.probe.label.as_deref().or(n.probe.text.as_deref()) };
            (n.probe.interactive || n.probe.role == Role::Slider) && nome.is_none_or(str::is_empty)
        })
        .map(|n| format!("{:?} {:?}", n.probe.role, n.probe.id))
        .collect();
    assert!(senza_nome.is_empty(), "senza nome: {senza_nome:?}");
    let drop = nodes.iter().find(|n| n.probe.id.as_deref().is_some_and(|i| i.contains("drop"))).expect("tendina della barra");
    assert!(drop.bounds.size.width >= min && drop.bounds.size.height >= min, "tendina {:?} sotto {min:?}", drop.bounds.size);
    inspect::set_active(false);
}
