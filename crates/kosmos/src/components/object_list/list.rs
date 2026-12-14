//! `ObjectList`: la colonna di righe, gruppi con intestazione e la riga «aggiungi».

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::row::ObjectRow;
use crate::components::interact::{Control, FocusGroup};
use crate::components::{IconName, OnClick, icon, mix};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels, ScrollArea, TypeStyled, VeilLevel};

/// Gruppo con intestazione (es. «Punti notevoli»), richiudibile; di norma contiene righe `read_only`.
pub struct ObjectGroup {
    id: ElementId,
    title: SharedString,
    icon: Option<IconName>,
    collapsed: bool,
    rows: Vec<ObjectRow>,
    on_toggle: Option<OnClick>,
}

impl ObjectGroup {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), icon: None, collapsed: false, rows: Vec::new(), on_toggle: None }
    }

    pub fn icon(mut self, i: IconName) -> Self {
        self.icon = Some(i);
        self
    }

    pub fn collapsed(mut self, c: bool) -> Self {
        self.collapsed = c;
        self
    }

    pub fn row(mut self, r: ObjectRow) -> Self {
        self.rows.push(r);
        self
    }

    pub fn rows(mut self, rs: impl IntoIterator<Item = ObjectRow>) -> Self {
        self.rows.extend(rs);
        self
    }

    /// Clic sull'intestazione: l'app inverte `collapsed`.
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

enum Item {
    Row(Box<ObjectRow>),
    Group(ObjectGroup),
}

/// Elenco scorrevole di righe e gruppi, con in fondo la riga «aggiungi» se c'è `on_add`.
#[derive(IntoElement)]
pub struct ObjectList {
    id: ElementId,
    items: Vec<Item>,
    add_label: Option<SharedString>,
    on_add: Option<OnClick>,
}

impl ObjectList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), items: Vec::new(), add_label: None, on_add: None }
    }

    pub fn row(mut self, r: ObjectRow) -> Self {
        self.items.push(Item::Row(Box::new(r)));
        self
    }

    pub fn rows(mut self, rs: impl IntoIterator<Item = ObjectRow>) -> Self {
        self.items.extend(rs.into_iter().map(|r| Item::Row(Box::new(r))));
        self
    }

    pub fn group(mut self, g: ObjectGroup) -> Self {
        self.items.push(Item::Group(g));
        self
    }

    /// Riga «aggiungi» in fondo; il testo di default è `Labels::object_list.add`.
    pub fn on_add(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Box::new(f));
        self
    }

    pub fn add_label(mut self, t: impl Into<SharedString>) -> Self {
        self.add_label = Some(t.into());
        self
    }
}

impl RenderOnce for ObjectList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, ty) = (*k.palette(), k.theme.shape, k.theme.type_scale);
        let add_text = self.add_label.unwrap_or_else(|| Labels::get(cx).object_list.add.clone());
        let list = FocusGroup::new(self.id.clone())
            .probe(|| Probe::new(Role::List))
            .vertical()
            .flex()
            .flex_col()
            .gap(sp.s1_5)
            .p(sp.s2)
            .w_full()
            .children(self.items.into_iter().map(|it| match it {
                Item::Row(r) => (*r).into_any_element(),
                Item::Group(g) => {
                    let (title, collapsed, icon_name) = (g.title.clone(), g.collapsed, g.icon);
                    let kids = [
                        icon_name.map(|i| icon(i).size(s.icon_xs).color(p.fg3).into_any_element()),
                        Some(g.title.to_uppercase().into_any_element()),
                        Some(div().ml_auto().child(icon(if collapsed { IconName::ChevronRight } else { IconName::ChevronDown }).size(s.icon_xs).color(p.fg3)).into_any_element()),
                    ]
                    .into_iter()
                    .flatten();
                    let head_id = ElementId::NamedChild(g.id.clone().into(), "head".into());
                    let head = match g.on_toggle {
                        Some(f) => Control::new(head_id, title, Role::Button).selected(!collapsed).activate(Some(f)).build(s.r_sm, window, cx, move |_, d| head_frame(d, &k, p).children(kids)).into_any_element(),
                        None => head_frame(div().id(head_id), &k, p).children(kids).into_any_element(),
                    };
                    div().flex().flex_col().gap(sp.s1).child(head).when(!g.collapsed, |d| d.children(g.rows)).into_any_element()
                }
            }))
            .when_some(self.on_add, |d, f| {
                let id = ElementId::NamedChild(self.id.clone().into(), "add".into());
                let label = add_text.clone();
                d.child(Control::new(id, add_text, Role::Button).activate(Some(f)).build(s.r_md, window, cx, move |lv, d| {
                    d.flex()
                        .flex_none()
                        .items_center()
                        .justify_start()
                        .gap(sp.s2)
                        .w_full()
                        .h(s.row_h - sp.s1)
                        .px(sp.s3)
                        .rounded(s.r_md)
                        .border_1()
                        .border_dashed()
                        .border_color(p.line_strong)
                        .bg(mix(transparent_black(), p.hover, lv.hover))
                        .type_style(ty.small, None)
                        .text_color(mix(p.fg2, p.fg, lv.hover))
                        .child(icon(IconName::Plus).color(p.fg2))
                        .child(label)
                }))
            });
        ScrollArea::new(ElementId::NamedChild(self.id.clone().into(), "scroll".into())).over(VeilLevel::Surface).child(list)
    }
}

fn head_frame<E: Styled + FluentBuilder>(d: E, k: &Kosmos, p: crate::tokens::Palette) -> E {
    let (sp, s) = (k.theme.space, k.theme.shape);
    d.flex()
        .items_center()
        .gap(sp.s2)
        .h(s.control_h_sm)
        .pl(sp.s2_5)
        .pr(sp.s1_5)
        .text_color(p.fg3)
        .type_style(k.theme.type_scale.eyebrow, None)
        .font_weight(FontWeight::SEMIBOLD)
}
