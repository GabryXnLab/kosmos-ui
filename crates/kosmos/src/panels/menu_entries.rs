use std::rc::Rc;

use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::{IconSource, Kosmos, icon};

type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// Una voce di menu descritta come dato: serve a comporre i menu da elenchi (tasto destro e «…» della stessa riga
/// condividono le voci) e a lasciare a [`ordered_entries`] l'ordine delle voci distruttive.
#[derive(Clone)]
pub struct MenuItemSpec {
    label: SharedString,
    icon: Option<IconSource>,
    shortcut: Option<SharedString>,
    danger: bool,
    disabled: Option<SharedString>,
    run: Option<Run>,
}

impl MenuItemSpec {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), icon: None, shortcut: None, danger: false, disabled: None, run: None }
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
        self.shortcut = Some(s.into());
        self
    }

    /// Voce distruttiva: colore d'errore e posto in fondo, dopo un separatore.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Negata: resta visibile, spenta, e al posto della scorciatoia dice perché.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = Some(reason.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.run = Some(Rc::new(f));
        self
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn is_danger(&self) -> bool {
        self.danger
    }

    /// Il motivo per cui la voce è negata (`None` = abilitata).
    pub fn disabled_reason(&self) -> Option<&str> {
        self.disabled.as_deref()
    }

    pub fn has_action(&self) -> bool {
        self.run.is_some()
    }
}

#[derive(Clone)]
pub enum MenuEntry {
    Item(MenuItemSpec),
    Separator,
}

impl From<MenuItemSpec> for MenuEntry {
    fn from(i: MenuItemSpec) -> Self {
        Self::Item(i)
    }
}

/// Le voci distruttive vanno per ultime, dopo un separatore: lo garantisce questa funzione, non chi compone il menu.
/// Separatori finali o doppi spariscono; l'ordine relativo delle altre voci si conserva.
pub fn ordered_entries(entries: Vec<MenuEntry>) -> Vec<MenuEntry> {
    let danger = |e: &MenuEntry| matches!(e, MenuEntry::Item(i) if i.danger);
    let (last, first): (Vec<_>, Vec<_>) = entries.into_iter().partition(danger);
    let mut out: Vec<MenuEntry> = Vec::with_capacity(first.len() + last.len() + 1);
    for e in first {
        if matches!(e, MenuEntry::Separator) && matches!(out.last(), None | Some(MenuEntry::Separator)) {
            continue;
        }
        out.push(e);
    }
    while matches!(out.last(), Some(MenuEntry::Separator)) {
        out.pop();
    }
    if !out.is_empty() && !last.is_empty() {
        out.push(MenuEntry::Separator);
    }
    out.extend(last);
    out
}

/// Costruttore per `menu_button`, `menu_dropdown` e `context_menu` da un elenco di voci (già ordinate qui).
pub fn menu_from_entries(entries: Vec<MenuEntry>) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let entries = Rc::new(ordered_entries(entries));
    move |m, _, cx| {
        let k = Kosmos::get(cx).theme;
        entries.iter().fold(m.min_w(k.shape.rail_w), |m, e| match e {
            MenuEntry::Separator => m.separator(),
            MenuEntry::Item(i) => m.item(item(i.clone())),
        })
    }
}

fn item(i: MenuItemSpec) -> PopupMenuItem {
    let enabled = i.disabled.is_none();
    let run = i.run.clone();
    let it = PopupMenuItem::element(move |_, cx| {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, c) = (*k.palette(), k.theme.controls);
        let base = c.menu_ink.color(&p).unwrap_or(p.fg);
        let tone = if !enabled { p.fg3 } else if i.danger { p.err } else { base };
        let right = i.disabled.clone().or(i.shortcut.clone());
        div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .w_full()
            .text_color(tone)
            .when_some(i.icon.clone(), |d, n| d.child(icon(n).color(if !enabled { p.fg3 } else if i.danger { p.err } else { p.fg2 })))
            .child(div().flex_1().child(i.label.clone()))
            .when_some(right, |d, r| {
                d.child(div().pl(sp.s4).type_style(k.theme.type_scale.small, None).text_color(p.fg3).when(enabled, |d| d.font_family(k.theme.fonts.mono)).child(r))
            })
    })
    .disabled(!enabled);
    match run {
        Some(run) => it.on_click(move |_, w, cx| run(w, cx)),
        None => it,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconName;
    // `gpui_kit::*` esporta un attributo `test` che nasconde quello di std.
    use core::prelude::v1::test;

    fn label(e: &MenuEntry) -> &str {
        match e {
            MenuEntry::Item(i) => &i.label,
            MenuEntry::Separator => "-",
        }
    }

    fn it(l: &'static str) -> MenuEntry {
        MenuItemSpec::new(l).into()
    }

    #[test]
    fn getters_expose_the_spec() {
        let a = MenuItemSpec::new("Elimina").danger().disabled("sola lettura");
        assert_eq!((a.label(), a.is_danger(), a.disabled_reason(), a.has_action()), ("Elimina", true, Some("sola lettura"), false));
        let b = MenuItemSpec::new("Apri").on_click(|_, _| {});
        assert_eq!((b.is_danger(), b.disabled_reason(), b.has_action()), (false, None, true));
    }

    #[test]
    fn icon_takes_name_or_source() {
        let a = MenuItemSpec::new("a").icon(IconName::Trash);
        let b = MenuItemSpec::new("b").icon(IconSource::lucide("trash"));
        assert_eq!(a.icon, Some(IconSource::Name(IconName::Trash)));
        assert_eq!(b.icon, Some(IconSource::lucide("trash")));
    }

    #[test]
    fn destructive_items_go_last_after_one_separator() {
        let v = ordered_entries(vec![
            MenuItemSpec::new("Elimina").danger().into(),
            it("File"),
            MenuEntry::Separator,
            it("Condividi"),
            MenuItemSpec::new("Pulisci").danger().into(),
        ]);
        assert_eq!(v.iter().map(label).collect::<Vec<_>>(), ["File", "-", "Condividi", "-", "Elimina", "Pulisci"]);
    }

    #[test]
    fn no_stray_separators() {
        let only_danger = ordered_entries(vec![MenuItemSpec::new("Elimina").danger().into()]);
        assert_eq!(only_danger.iter().map(label).collect::<Vec<_>>(), ["Elimina"]);
        let none = ordered_entries(vec![MenuEntry::Separator, it("File"), MenuEntry::Separator, MenuEntry::Separator]);
        assert_eq!(none.iter().map(label).collect::<Vec<_>>(), ["File"]);
    }
}
