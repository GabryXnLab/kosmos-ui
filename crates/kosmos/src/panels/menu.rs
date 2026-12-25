pub use gpui_kit::component::menu::PopupMenu;
use std::rc::Rc;

use gpui_kit::base::{Align, FocusTrapElement as _, Placement};

use crate::components::interact::{Control, Levels};
use crate::components::OnClick;
use crate::inspect::Role;
use super::popover::Toggle;
pub use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::{IconName, Kosmos, Popover, icon};

/// Costruttore delle voci di un menu: `|menu, _, _| menu.item(menu_item(…)).item(menu_separator())`.
pub type MenuBuilder = dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static;

/// Contenuto del bottone che apre un menu: solo icona oppure etichetta con freccia.
pub enum MenuLabel {
    Icon(IconName),
    /// Solo icona, con il nome accessibile (lo legge l'ispettore e un lettore di schermo): da preferire a `Icon`.
    IconNamed(IconName, SharedString),
    Text(SharedString),
}

impl From<(IconName, SharedString)> for MenuLabel {
    fn from((i, name): (IconName, SharedString)) -> Self {
        Self::IconNamed(i, name)
    }
}

impl From<IconName> for MenuLabel {
    fn from(i: IconName) -> Self {
        Self::Icon(i)
    }
}

impl From<&'static str> for MenuLabel {
    fn from(s: &'static str) -> Self {
        Self::Text(s.into())
    }
}

impl From<String> for MenuLabel {
    fn from(s: String) -> Self {
        Self::Text(s.into())
    }
}

/// Innesco di un menu: un `Control` del nucleo (focus, ruolo, Invio e Spazio), senza stile proprio da parte dell'app.
#[derive(IntoElement)]
pub struct MenuTrigger {
    id: ElementId,
    label: Option<MenuLabel>,
    /// Innesco già composto dall'app (`bare`): resta com'è dentro il controllo.
    bare: Option<Stateful<Div>>,
    /// Nome accessibile di un innesco `bare`.
    name: SharedString,
    open: bool,
    toggle: Option<Toggle>,
}

impl MenuTrigger {
    pub fn new(id: impl Into<ElementId>, label: impl Into<MenuLabel>) -> Self {
        Self { id: id.into(), label: Some(label.into()), bare: None, name: SharedString::default(), open: false, toggle: None }
    }

    /// Un innesco già composto dall'app (un suo pulsante): resta com'è, Kosmos non ne disegna l'aspetto.
    pub fn bare(mut base: Stateful<Div>) -> Self {
        let id = base.interactivity().element_id.clone().unwrap_or_else(|| "menu-dropdown".into());
        Self { id: (id, "btn").into(), label: None, bare: Some(base), name: SharedString::default(), open: false, toggle: None }
    }

    pub(super) fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub(super) fn toggle(mut self, t: Toggle) -> Self {
        self.toggle = Some(t);
        self
    }

    /// Nome accessibile di un innesco `bare`.
    pub fn named(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for MenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let open = self.open;
        let name = match &self.label {
            Some(MenuLabel::Text(t)) | Some(MenuLabel::IconNamed(_, t)) => t.clone(),
            _ => self.name,
        };
        // Il mouse apre già il popover (alla pressione): qui solo il clic da tastiera (Invio, Spazio).
        let toggle = self.toggle;
        let activate: OnClick = Box::new(move |e, w, cx| {
            if let (true, Some(t)) = (e.is_keyboard(), &toggle) {
                t(w, cx)
            }
        });
        let control = Control::new(self.id, name, Role::Button).own_press().selected(open).activate(Some(activate));
        let hover_bg = |lv: Levels| if open || lv.press > 0.5 { p.press } else { p.hover.opacity(lv.hover) };
        let Some(label) = self.label else {
            let bare = self.bare;
            return control.build(s.control_radius(), window, cx, move |lv, d| d.flex().bg(hover_bg(lv)).children(bare)).into_any_element();
        };
        control
            .build(s.control_radius(), window, cx, move |lv, d| {
                let d = d
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap(sp.s1_5)
                    .h(s.control_h)
                    .rounded(s.control_radius())
                    .type_style(k.theme.type_scale.body, None)
                    .font_weight(FontWeight::MEDIUM)
                    .bg(hover_bg(lv));
                match label {
                    MenuLabel::Icon(name) | MenuLabel::IconNamed(name, _) => d.w(s.control_h).child(icon(name).color(if open { p.fg } else { p.fg2 })),
                    MenuLabel::Text(t) => d.px(sp.s3).text_color(p.fg).child(t).child(icon(IconName::ChevronDown).size(s.icon * 0.8).color(p.fg3)),
                }
            })
            .into_any_element()
    }
}

/// Bottone che apre un menu sotto di sé; si chiude con clic fuori, Esc o scegliendo una voce.
pub fn menu_button(
    id: impl Into<ElementId>,
    label: impl Into<MenuLabel>,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
    menu_button_open(id, label, false, build)
}

/// Come `menu_button`, con lo stato iniziale a scelta (`true`: parte aperto, per catture e collaudi).
pub fn menu_button_open(
    id: impl Into<ElementId>,
    label: impl Into<MenuLabel>,
    open: bool,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
    let id = id.into();
    menu_popover(id.clone(), MenuTrigger::new(id, label), Placement::Bottom, Align::Start, Rc::new(build)).open_initially(open)
}

/// Il menu dentro un `Popover` (uscita animata, §C6): `PopupMenu` resta il contenuto, il suo `DismissEvent` chiude il
/// popover. Il menu si ricostruisce alla riapertura, non durante l'uscita, perché le voci restino quelle viste.
fn menu_popover(id: ElementId, trigger: MenuTrigger, placement: Placement, align: Align, build: Rc<MenuBuilder>) -> Popover {
    #[derive(Default)]
    struct Slot {
        menu: Option<Entity<PopupMenu>>,
        stale: bool,
    }
    let slot_id = (id.clone(), "slot");
    Popover::new((id, "menu"))
        .bare()
        .placement(placement)
        .align(align)
        .trigger_with(move |open, toggle| {
            // Invio e Spazio sull'innesco focalizzato arrivano come clic da tastiera; il mouse apre già il popover.
            trigger.open(open).toggle(toggle).into_any_element()
        })
        .content_closable(move |close, window, cx| {
            let slot = window.use_keyed_state(slot_id.clone(), cx, |_, _| Slot::default());
            let (menu, stale) = { let s = slot.read(cx); (s.menu.clone(), s.stale) };
            let menu = match menu.filter(|_| !(stale && close.is_open(cx))) {
                Some(menu) => menu,
                None => {
                    let b = build.clone();
                    let menu = PopupMenu::build(window, cx, move |m, w, cx| b(m, w, cx));
                    menu.focus_handle(cx).focus(window, cx);
                    let (close, slot_w) = (close.clone(), slot.downgrade());
                    window
                        .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
                            close.close(window, cx);
                            _ = slot_w.update(cx, |s, _| s.stale = true);
                        })
                        .detach();
                    slot.update(cx, |s, _| *s = Slot { menu: Some(menu.clone()), stale: false });
                    menu
                }
            };
            trapped(&slot_id, menu, cx)
        })
}

/// Il menu ha un solo focus (le voci si percorrono con ↑ e ↓): la trappola è sul suo focus, così Tab e Maiusc+Tab lo
/// lasciano dov'è invece di uscire dal menu aperto (§C4).
pub(super) fn trapped(id: &(ElementId, &'static str), menu: Entity<PopupMenu>, cx: &App) -> impl IntoElement + use<> {
    div().focus_trap((ElementId::from(id.clone()), "trap"), &menu.focus_handle(cx)).child(menu)
}

/// Menu contestuale (clic destro) su qualunque elemento con id; si apre al punto del clic, con uscita animata.
#[track_caller]
pub fn context_menu<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static>(
    mut element: E,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
    let caller = std::panic::Location::caller();
    let id = element
        .interactivity()
        .element_id
        .clone()
        .map(|id| super::context_menu::host_id(&id))
        .unwrap_or(ElementId::CodeLocation(*caller));
    super::context_menu::ContextMenuHost::new(id, element, Rc::new(build))
}

/// Come `menu_button` ma con un innesco dell'app (`MenuTrigger::bare`) e l'ancoraggio scelto (Riftgate: `TopRight`);
/// `name` è il nome accessibile dell'innesco.
pub fn menu_dropdown(
    mut trigger: Stateful<Div>,
    name: impl Into<SharedString>,
    anchor: Anchor,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
    let (placement, align) = match anchor {
        Anchor::BottomLeft => (Placement::Top, Align::Start),
        Anchor::BottomCenter => (Placement::Top, Align::Center),
        Anchor::BottomRight => (Placement::Top, Align::End),
        Anchor::TopCenter => (Placement::Bottom, Align::Center),
        Anchor::TopRight => (Placement::Bottom, Align::End),
        _ => (Placement::Bottom, Align::Start),
    };
    let id = trigger.interactivity().element_id.clone().unwrap_or_else(|| "menu-dropdown".into());
    menu_popover(id, MenuTrigger::bare(trigger).named(name), placement, align, Rc::new(build))
}

pub fn menu_separator() -> PopupMenuItem {
    PopupMenuItem::separator()
}

/// Voce di menu con icona e scorciatoia (testo, es. «Ctrl C») opzionali.
pub fn menu_item(
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    shortcut: Option<&'static str>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    row(label.into(), icon_name, shortcut, false, on_click)
}

/// Voce distruttiva (elimina, rimuovi): colore d'errore.
pub fn menu_item_danger(
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    row(label.into(), icon_name, None, true, on_click)
}

fn row(
    label: SharedString,
    icon_name: Option<IconName>,
    shortcut: Option<&'static str>,
    danger: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    PopupMenuItem::element(move |_, cx| {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let tone = if danger { p.err } else { p.fg };
        div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .w_full()
            .text_color(tone)
            .when_some(icon_name, |d, n| d.child(icon(n).color(if danger { p.err } else { p.fg2 })))
            .child(div().flex_1().child(crate::inspect::text(label.clone())))
            .when_some(shortcut, |d, sc| {
                d.child(div().pl(sp.s4).font_family(k.theme.fonts.mono).type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::inspect::text(sc)))
            })
    })
    .on_click(move |_, w, cx| on_click(w, cx))
}
