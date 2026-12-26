//! Un tema diverso per il solo sottoalbero (l'anteprima di un tema non ancora scelto).
//!
//! `Kosmos::get` non cambia: per la durata di disposizione e disegno del figlio il global è quello dell'ambito, poi
//! torna com'era.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Kosmos, Theme};

/// I componenti Kosmos dentro il figlio si disegnano con il tema, l'accento o l'aspetto dati; contrasto, scala del
/// testo e profilo restano quelli in uso.
///
/// Non raggiunge ciò che è fuori dalla disposizione del figlio: overlay differiti (popover, tooltip), viste in cache,
/// i widget di gpui-component (hanno il loro tema) e i valori che l'app legge da `Kosmos::get` mentre compone, prima
/// di passare il figlio. Un'app che osserva il global `Kosmos` sarebbe avvisata a ogni fotogramma.
pub struct ThemeScope {
    theme: Option<Theme>,
    accent: Option<Hsla>,
    dark: Option<bool>,
    child: AnyElement,
}

impl ThemeScope {
    pub fn new(child: impl IntoElement) -> Self {
        Self { theme: None, accent: None, dark: None, child: child.into_any_element() }
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn accent(mut self, accent: Hsla) -> Self {
        self.accent = Some(accent);
        self
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    fn scoped(&self, mut k: Kosmos) -> Kosmos {
        k.dark = self.dark.unwrap_or(k.dark);
        if self.theme.is_some() || self.accent.is_some() {
            k.base = self.theme.unwrap_or(k.base);
            k.accent = self.accent.or(k.accent);
            k.theme = k.derived();
        }
        k
    }
}

fn within<R>(k: Kosmos, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
    let outer = std::mem::replace(cx.global_mut::<Kosmos>(), k);
    let out = f(window, cx);
    *cx.global_mut::<Kosmos>() = outer;
    out
}

impl Element for ThemeScope {
    type RequestLayoutState = Kosmos;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, Kosmos) {
        let k = self.scoped(*Kosmos::get(cx));
        (within(k, window, cx, |w, cx| self.child.request_layout(w, cx)), k)
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, k: &mut Kosmos, window: &mut Window, cx: &mut App) {
        within(*k, window, cx, |w, cx| {
            self.child.prepaint(w, cx);
        });
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, k: &mut Kosmos, _: &mut (), window: &mut Window, cx: &mut App) {
        within(*k, window, cx, |w, cx| self.child.paint(w, cx));
    }
}
